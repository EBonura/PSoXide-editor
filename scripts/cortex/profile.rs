//! Offline report for the fixed gallery traversal. No guest instrumentation.
use std::{collections::BTreeMap, fs};
mod costs;
mod timeline;
mod traffic;
const START: usize = 450;
// Only count complete display intervals within a measurement window.
// The total includes intervals straddling adjacent quarters.
#[derive(Default)]
struct Pacing {
    previous: Option<(usize, usize)>,
    longest: (usize, usize, usize, usize),
    gaps: Vec<usize>,
}
impl Pacing {
    fn flip(&mut self, tick: usize, poll: usize) {
        if let Some((previous, first_poll)) = self.previous.replace((tick, poll)) {
            let gap = tick - previous;
            self.gaps.push(gap);
            if gap > self.longest.0 {
                self.longest = (gap, previous, first_poll, poll);
            }
        }
    }

    fn print(&mut self, label: &str) {
        self.gaps.sort_unstable();
        let n = self.gaps.len();
        assert!(n > 0, "no complete display intervals in {label}");
        let percentile = |p: usize| self.gaps[(n * p).div_ceil(100) - 1];
        let on_time = self.gaps.partition_point(|&gap| gap <= 2);
        println!(
            "{label:>10} {n:>9} {on_time:>8} {:>7.2}% {:>5} {:>5} {:>5}",
            on_time as f64 * 100. / n as f64,
            percentile(50),
            percentile(95),
            percentile(100)
        );
    }
}
#[derive(Default, Clone, Copy)]
struct Span {
    ticks: usize,
    flips: usize,
    cycles: u64,
    stalls: u64,
}
impl Span {
    fn print(&self, label: &str) {
        assert!(
            self.cycles > 0 && self.flips > 0,
            "no rendered frames in {label}"
        );
        println!(
            "{label:>10} {:>6} {:>6} {:>8.2} {:>8.2} {:>8.2}%",
            self.ticks,
            self.flips,
            self.flips as f64 * 60. / self.ticks as f64,
            self.flips as f64 * 33868800. / self.cycles as f64,
            self.stalls as f64 * 100. / self.cycles as f64
        );
    }
}
// Relay starts with a fresh card. Check the live directory entry because
// replacing a save leaves the old payload in an unallocated block.
fn verify_relay() {
    let card = fs::read("relay.mcd").expect("missing relay card");
    assert_eq!(card.len(), 128 * 1024);
    let mut files = (1..16).filter(|i| card[i * 128] == 0x51);
    let block = files.next().expect("no active save block");
    assert!(files.next().is_none(), "old save still allocated");
    let file = &card[block * 8192..];
    assert_eq!(&file[256..260], b"PMC1");
    let save = &file[272..528];
    assert_eq!(&save[..6], b"PXSV\x03\x00");
    let checksum = save[..248].iter().fold(0xcbf29ce484222325u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    assert_eq!(save[248..], checksum.to_le_bytes());
    let id = b"weigh_house_crown".iter().fold(0x811c9dc5u32, |h, &b| {
        (h ^ u32::from(b)).wrapping_mul(0x1000193)
    });
    assert_eq!(save[8..12], id.to_le_bytes());
    assert_eq!(save[18..20], 1u16.to_le_bytes());
    let xyz = [20, 24, 28].map(|i| i32::from_le_bytes(save[i..i + 4].try_into().unwrap()));
    assert_eq!(xyz, [1339, 400, -812]);
    println!("Crown relay card checksum, checkpoint and landing {xyz:?} passed");
}

// Use input polls for the two Exchange phases so startup and render
// timing cannot move the benchmark markers relative to the controls.
fn exchange_starts(tape: &str) -> [usize; 2] {
    let first = |button: u16| {
        tape.lines()
            .skip(2)
            .find_map(|line| {
                let mut row = line.split(',');
                let poll = row.next()?.parse::<usize>().ok()?;
                let mask = row.next()?.parse::<u16>().ok()?;
                (mask & button != 0).then_some(poll)
            })
            .expect("Exchange needs lock-on and attack inputs")
    };
    let starts = [first(1 << 2), first(1 << 9)]; // R3, R2
    assert!(starts[0] < starts[1], "expected lock-on before attack");
    starts
}

#[test]
fn exchange_uses_first_press_even_with_another_button_held() {
    let tape = "header\ncolumns\n177,0\n180,5\n181,4\n205,516\n220,512\n";
    assert_eq!(exchange_starts(tape), [180, 205]);
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--traffic") {
        return traffic::report();
    }
    if std::env::args().nth(1).as_deref() == Some("--cycles") {
        return costs::report();
    }
    let route_name = std::env::args().nth(1);
    let stop = match route_name.as_deref() {
        Some("crosscut") => 3250,
        Some("exchange") => 2510,
        Some("threshold") => 2610,
        Some("cleft") => 3050,
        Some("west") => 3615,
        Some("assay") => 2960,
        Some("crown" | "plunge") => 2340,
        Some("relay") => 2980,
        Some("jump") | None => 2050,
        _ => panic!(
            "expected jump, crosscut, exchange, threshold, cleft, west, assay, crown, plunge or relay"
        ),
    };
    let width = (stop - START) / 4;
    // The loading screen can flip buffers and consume the entire input tape.
    // This route moves continuously across these eight sampled positions.
    let mut pictures = std::collections::BTreeSet::new();
    for tick in (1050..=2100).step_by(150) {
        let frame =
            fs::read(format!("frames/tick-{tick:06}.ppm")).expect("missing route screenshot");
        pictures.insert(frame);
    }
    assert!(
        pictures.len() >= 4,
        "route stayed nearly static, inspect loading or traversal before comparing FPS"
    );
    if stop > 2050 {
        pictures.clear();
        // The last section distinguishes these routes. Catch a frozen
        // fight or climb even if the shared approach completed normally.
        // Crown reaches the arch earlier and finishes shortly after release.
        let late_start = if matches!(route_name.as_deref(), Some("crown" | "plunge" | "relay")) {
            2100
        } else {
            2250
        };
        for tick in (late_start..=stop + 60).step_by(60) {
            pictures.insert(
                fs::read(format!("frames/tick-{tick:06}.ppm"))
                    .expect("missing late route screenshot"),
            );
        }
        assert!(pictures.len() >= 4, "late route stayed nearly static");
    }
    drop(pictures);
    let route = fs::read_to_string("route.csv").unwrap();
    let mut rows = route.lines();
    let fields: Vec<_> = rows.next().unwrap().split(',').collect();
    let col = |s| fields.iter().position(|&k| k == s).unwrap();
    let [poll, change, delta, stall] = [
        "port1_polls",
        "display_start_changed",
        "bus_cycle_delta",
        "icache_refill_stall_cycles_delta",
    ]
    .map(col);
    let exchange = (route_name.as_deref() == Some("exchange"))
        .then(|| exchange_starts(&fs::read_to_string("tape.csv").unwrap()));
    let mut spans = [Span::default(); 7];
    let mut pacing: [Pacing; 7] = Default::default();
    let mut reveal = Pacing::default();
    let mut rest = Pacing::default();
    let mut dismissal = Pacing::default();
    let mut windows = BTreeMap::<usize, (usize, usize)>::new();
    let mut timeline = timeline::Timeline::default();
    let mut boundaries = [usize::MAX; 4];
    let (mut start, mut end) = (None, 0);
    // Inspect the actual capture cadence, including sparse emulator runs.
    // Black is intentional in many rooms, so report a review frame only.
    let mut darkest = None;
    let mut inspected = 0;
    for (tick, line) in rows.enumerate() {
        let v: Vec<_> = line.split(',').collect();
        assert_eq!(v[0].parse::<usize>().unwrap(), tick);
        let p = v[poll].parse::<usize>().unwrap();
        if !(START..stop).contains(&p) {
            continue;
        }
        start.get_or_insert(tick);
        if let Ok(raw) = fs::read(format!("frames/tick-{tick:06}.ppm")) {
            if let Some(rgb) = raw.strip_prefix(b"P6\n320 240\n255\n") {
                if rgb.len() == 320 * 240 * 3 {
                    let black = rgb.chunks_exact(3).filter(|c| *c == [0, 0, 0]).count();
                    inspected += 1;
                    if darkest.is_none_or(|(count, _, _)| black > count) {
                        darkest = Some((black, tick, p));
                    }
                }
            }
        }
        // Include any leftover polls in the fourth interval.
        let slot = ((p - START) / width).min(3);
        boundaries[slot] = boundaries[slot].min(tick);
        end = tick + 1;
        let flip = v[change].parse::<usize>().unwrap();
        if route_name.as_deref() == Some("cleft") && flip != 0 && (1500..1650).contains(&p) {
            reveal.flip(tick, p);
        }
        if route_name.as_deref() == Some("relay") && flip != 0 {
            if p < 2340 {
                rest.previous = Some((tick, p));
            } else if p < 2590 {
                rest.flip(tick, p);
                dismissal.previous = Some((tick, p));
            } else {
                dismissal.flip(tick, p);
            }
        }
        timeline.record(tick, p, flip, v[delta].parse().unwrap());
        let window = windows.entry(tick / 100 * 100).or_insert((p, 0));
        window.1 += flip;
        let extra = exchange.map_or(0, |starts| starts.partition_point(|&at| p >= at));
        for i in [slot, 4].into_iter().chain(5..5 + extra) {
            let s = &mut spans[i];
            s.ticks += 1;
            s.flips += flip;
            if flip != 0 {
                pacing[i].flip(tick, p);
            }
            s.cycles += v[delta].parse::<u64>().unwrap();
            s.stalls += v[stall].parse::<u64>().unwrap();
        }
    }
    let log = fs::read_to_string("emulator.log").unwrap();
    let expected = format!("port1-polls={stop}");
    assert!(
        log.split_whitespace().any(|s| s == expected),
        "incomplete input replay"
    );
    println!("     polls  ticks  flips   FPS@60   FPS@bus   I-stall");
    for (i, s) in spans[..4].iter().enumerate() {
        let first = START + i * width;
        s.print(&format!(
            "{}..{}",
            first,
            if i == 3 { stop } else { first + width }
        ));
    }
    spans[4].print("total");
    if let Some([lock, attack]) = exchange {
        spans[5].print(&format!("R3 {lock}+"));
        spans[6].print(&format!("R2 {attack}+"));
    }
    if let Some((black, tick, poll)) = darkest {
        println!(
            "Peak pure black across {inspected} captures {:.1}% at poll {poll} in frames/tick-{tick:06}.ppm",
            black as f64 / 768.0
        );
    }
    println!("\nDisplay intervals in VBlanks, target at most two");
    println!("     polls intervals   <=2 VB  on time   p50   p95   max");
    for (i, p) in pacing[..4].iter_mut().enumerate() {
        let first = START + i * width;
        p.print(&format!(
            "{}..{}",
            first,
            if i == 3 { stop } else { first + width }
        ));
    }
    pacing[4].print("total");
    if let Some([lock, attack]) = exchange {
        pacing[5].print(&format!("R3 {lock}+"));
        pacing[6].print(&format!("R2 {attack}+"));
    }
    if route_name.as_deref() == Some("cleft") {
        reveal.print("reveal");
    }
    if route_name.as_deref() == Some("relay") {
        verify_relay();
        let (gap, _, first, last) = rest.longest;
        println!("Rest interval maximum {gap} VBlanks at polls {first}..{last}");
        assert!((1..=8).contains(&gap), "checkpoint stall or no flips");
        let (gap, _, first, last) = dismissal.longest;
        println!("After dismissal maximum {gap} VBlanks at polls {first}..{last}");
        assert!((1..=6).contains(&gap), "fade stall or no flips");
    }
    let (gap, tick, first, last) = pacing[4].longest;
    println!(
        "Longest display interval: {gap} VBlanks between ticks {tick} and {}, pad polls {first} to {last}",
        tick + gap
    );
    let map = fs::read_to_string("disc.map").unwrap();
    let symbols = link_symbols(&map);
    let mut counts = BTreeMap::new();
    let mut total = [0u64; 5];
    let start = start.unwrap().next_multiple_of(100);
    let end = end / 100 * 100;
    let (&slow, &(first_poll, flips)) = windows
        .range(start..end)
        .min_by_key(|(_, (_, flips))| *flips)
        .expect("no complete sample windows");
    let mut slow_counts = BTreeMap::<&str, u64>::new();
    for row in fs::read_to_string("pc.csv").unwrap().lines().skip(1) {
        let mut v = row.split(',');
        let tick = v.next().unwrap().parse::<usize>().unwrap();
        if !(start..end).contains(&tick) {
            continue;
        }
        let pc = hex(v.next().unwrap().trim_start_matches("0x")).unwrap();
        let n = v.next().unwrap().parse::<u64>().unwrap();
        let name = lookup(&symbols, pc);
        timeline.sample(tick, name, n);
        let c = counts.entry(name).or_insert([0u64; 5]);
        if tick == slow {
            *slow_counts.entry(name).or_default() += n;
        }
        total[4] += n;
        c[4] += n;
        let i = boundaries.partition_point(|&b| b <= tick) - 1;
        // A sample window straddling a boundary belongs only to the full run.
        if i == 3 || tick + 100 <= boundaries[i + 1] {
            total[i] += n;
            c[i] += n;
        }
    }
    timeline.write(start, end);
    if route_name.as_deref() == Some("cleft") {
        // A nonzero count here caught the lift skins being uploaded as
        // the seal opened. Samples span the full measured gameplay run.
        let uploads = counts.get("psx_vram::upload_bytes").map_or(0, |n| n[4]);
        println!("Gameplay samples in psx_vram::upload_bytes (ticks {start}..{end}): {uploads}");
    }
    assert!(total.iter().all(|&n| n > 0), "empty sample window");
    let mut top: Vec<_> = counts.into_iter().collect();
    top.sort_by_key(|e| std::cmp::Reverse(e.1[4]));
    // Preserve small costs that fall below the console's top 16. Compare
    // equal input windows using raw samples, since FPS affects percentages.
    let mut table = String::from("samples\tq1\tq2\tq3\tq4\tfunction\n");
    for (symbol, [a, b, c, d, all]) in &top {
        use std::fmt::Write;
        writeln!(table, "{all}\t{a}\t{b}\t{c}\t{d}\t{symbol}").unwrap();
    }
    fs::write("samples.tsv", table).unwrap();
    println!(
        "\nInstruction samples in complete tick windows {start}..{end} ({} total)",
        total[4]
    );
    for i in 0..4 {
        print!("{:5}+  ", START + i * width);
    }
    println!(" total   function");
    for (name, n) in top.into_iter().take(16) {
        for i in 0..5 {
            print!("{:6.2}% ", n[i] as f64 * 100. / total[i] as f64);
        }
        println!("{name}");
    }
    let samples: u64 = slow_counts.values().sum();
    assert!(samples > 0, "missing samples for slowest window");
    let mut slow_top: Vec<_> = slow_counts.into_iter().collect();
    slow_top.sort_by_key(|e| std::cmp::Reverse(e.1));
    println!(
        "\nFewest flips over 100 ticks, {slow}..{}, starting at poll {first_poll}, {flips} flips",
        slow + 100
    );
    for (name, hits) in slow_top.into_iter().take(12) {
        println!("{:6.2}% {name}", hits as f64 * 100. / samples as f64);
    }
}
fn hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 16).ok()
}

type Symbols<'a> = BTreeMap<u32, (u32, &'a str)>;
fn link_symbols(map: &str) -> Symbols<'_> {
    let mut symbols = BTreeMap::new();
    for line in map.lines() {
        // lld indents symbol lines past input sections. Ignore zero-length labels.
        if !line.as_bytes().get(32..49).is_some_and(|s| s == [b' '; 17]) {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(addr) = parts.next().and_then(hex) else {
            continue;
        };
        let Some(size) = parts.nth(1).and_then(hex) else {
            continue;
        };
        if size > 0 {
            symbols.insert(addr, (size, line[49..].trim()));
        }
    }
    assert!(!symbols.is_empty(), "empty link map");
    symbols
}

fn lookup<'a>(symbols: &Symbols<'a>, pc: u32) -> &'a str {
    match symbols.range(..=pc).next_back() {
        Some((&base, &(size, name))) if pc - base < size => name,
        _ => "[outside mapped functions]",
    }
}
