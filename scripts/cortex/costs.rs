//! Exact cycle attribution for an interval of an unmodified release replay.
use super::{hex, link_symbols, lookup, timeline};
use std::{collections::BTreeMap, fmt::Write, fs};

const STALLS: &str = "issue_cycles,ram_load_stall_cycles,stack_ram_load_stall_cycles,ram_store_stall_cycles,mmio_stall_cycles,icache_refill_stall_cycles,uncached_fetch_stall_cycles,gte_busy_stall_cycles,muldiv_interlock_stall_cycles,other_stall_cycles";
type Counts = [u64; 11];

fn counts(row: &str) -> Counts {
    let mut fields = row.split(',');
    let v = std::array::from_fn(|_| fields.next().unwrap().parse::<u64>().unwrap());
    assert!(fields.next().is_none());
    // Stack loads are also in the RAM column. Split them for additive totals.
    assert!(v[1] >= v[2]);
    assert_eq!(v[..10].iter().sum::<u64>() - v[2], v[10]);
    v
}

fn add(total: &mut Counts, part: Counts) {
    for (v, n) in total.iter_mut().zip(part) {
        *v += n;
    }
}

fn reconcile(total: Counts, complete: Counts, open: Counts) {
    let mut expected = complete;
    add(&mut expected, open);
    assert_eq!(total, expected, "per-PC costs disagree with route ticks");
}

pub(super) fn report() {
    let mut args = std::env::args().skip(2);
    let from = args.next().unwrap().parse::<usize>().unwrap();
    let stop = args.next().unwrap().parse::<usize>().unwrap();
    let map = fs::read_to_string("disc.map").unwrap();
    let symbols = link_symbols(&map);
    let cycles = fs::read_to_string("cycles.csv").unwrap();
    let mut ticks = cycles.lines();
    assert_eq!(
        ticks.next().unwrap(),
        format!("route_tick,tape_frame,cpu_tick,bus_cycles,{STALLS},profiled_cpu_cycles")
    );
    let route = fs::read_to_string("route.csv").unwrap();
    let mut trace = route.lines().skip(1);
    let (mut complete, mut flips, mut end, mut first_poll) = ([0; 11], 0u64, 0usize, 0usize);
    for (tick, line) in ticks.enumerate() {
        let (clock, data) = line.split_at(line.match_indices(',').nth(3).unwrap().0);
        let row = trace.next().unwrap();
        assert!(row.starts_with(&format!("{clock},")));
        let fields: Vec<_> = row.split(',').collect();
        assert_eq!(tick, fields[0].parse().unwrap());
        if tick == from {
            first_poll = fields[11].parse().unwrap();
        }
        if tick <= from {
            continue;
        }
        let cost = counts(&data[1..]);
        assert_eq!(
            cost[10],
            fields[5].parse::<u64>().unwrap(),
            "CPU profile disagrees with bus clock at tick {tick}"
        );
        add(&mut complete, cost);
        flips += fields[10].parse::<u64>().unwrap();
        end = tick;
    }
    assert!(
        // A window entirely inside a long frame can contain no flips.
        trace.next().is_none() && complete[10] > 0,
        "empty or incomplete cycle window"
    );
    let log = fs::read_to_string("emu.log").unwrap();
    let polls: usize = log
        .split_whitespace()
        .find_map(|s| s.strip_prefix("port1-polls="))
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        polls >= stop && first_poll < stop,
        "replay stopped at poll {polls}"
    );
    let raw = fs::read_to_string("stalls.csv").unwrap();
    let mut lines = raw.lines();
    assert_eq!(
        lines.next().unwrap(),
        format!("pc,instructions,{STALLS},total_cycles")
    );
    let mut functions = BTreeMap::new();
    let mut total = [0; 11];
    let mut open = None;
    for row in lines {
        assert!(open.is_none(), "open_tick must be last");
        let mut cells = row.splitn(3, ',');
        let pc = cells.next().unwrap();
        let instructions = cells.next().unwrap().parse::<u64>().unwrap();
        let cost = counts(cells.next().unwrap());
        if pc == "open_tick" {
            open = Some(cost);
            continue;
        }
        let pc = hex(pc.strip_prefix("0x").unwrap()).unwrap();
        let name = lookup(&symbols, pc);
        let entry = functions.entry(name).or_insert(([0; 11], 0u64, 0u64));
        add(&mut entry.0, cost);
        entry.1 += instructions;
        // Count executions of the mapped first instruction. A window can
        // start inside a function and loops can jump back to its entry.
        if symbols.contains_key(&pc) {
            entry.2 += instructions;
        }
        add(&mut total, cost);
    }
    let open = open.expect("missing partial tick");
    reconcile(total, complete, open);
    let mut ranked: Vec<_> = functions.into_iter().collect();
    ranked.sort_by_key(|(_, (v, _, _))| std::cmp::Reverse(v[10]));
    println!(
        "Ticks {} through {end}, polls {first_poll} to {polls}, {flips} flips",
        from + 1
    );
    println!(
        "{} complete cycles plus {} in the final partial tick",
        complete[10], open[10]
    );
    let mut tsv = format!(
        "function\tinstructions\t{}\ttotal_cycles\n",
        STALLS.replace(',', "\t")
    );
    let mut hits = String::from("function\tentry_hits\ttotal_cycles\n");
    let mut data = String::new();
    for (i, (name, (v, n, entries))) in ranked.into_iter().enumerate() {
        writeln!(hits, "{name}\t{entries}\t{}", v[10]).unwrap();
        write!(tsv, "{name}\t{n}").unwrap();
        for x in v {
            write!(tsv, "\t{x}").unwrap();
        }
        tsv.push('\n');
        write!(
            data,
            "[{}, {}, {v:?}, {entries}],",
            timeline::js_symbol(name),
            timeline::group(name)
        )
        .unwrap();
        if i < 14 {
            println!(
                "{:5.2}%  {:8} load  {:8} stack  {:8} I$   {name}",
                100. * v[10] as f64 / total[10] as f64,
                v[1],
                v[2],
                v[5]
            );
        }
    }
    fs::write("costs.tsv", tsv).unwrap();
    fs::write("entries.tsv", hits).unwrap();
    fs::write(
        "costs.html",
        include_str!("costs.html")
            .replace(
                "__WINDOW__",
                &format!(
                    "[{from},{end},{first_poll},{polls},{flips},{},{}]",
                    complete[10], open[10]
                ),
            )
            .replace("__FUNCTIONS__", &data),
    )
    .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stack_is_part_of_loads() {
        let tick = counts("6,4,3,0,0,0,0,0,0,0,10");
        let partial = counts("1,0,0,0,0,0,0,0,0,0,1");
        reconcile(counts("7,4,3,0,0,0,0,0,0,0,11"), tick, partial);
    }
    #[test]
    #[should_panic(expected = "per-PC costs disagree")]
    fn reject_shift_between_categories_even_with_same_total() {
        reconcile(
            counts("7,4,3,0,0,0,0,0,0,0,11"),
            counts("6,4,3,0,0,0,0,0,0,0,10"),
            counts("0,1,0,0,0,0,0,0,0,0,1"),
        );
    }
    #[test]
    fn padding_is_not_attributed_to_previous_function() {
        let map = BTreeMap::from([(16, (8, "draw"))]);
        assert_eq!(lookup(&map, 20), "draw");
        assert_eq!(lookup(&map, 24), "[outside mapped functions]");
    }
}
