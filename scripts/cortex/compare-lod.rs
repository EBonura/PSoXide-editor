//! Compare completed gallery draws on a common input tape and exact pose log.
//! Unlike compare-draws.sh, this measures intentional changes in packet counts.
use std::{collections::BTreeMap, env, fs, path::Path};

#[allow(dead_code)]
#[path = "../../editor/crates/psxed-mcp/src/draws.rs"]
mod draws;

fn parse(log: &str, start: u32, end: u32) -> draws::Draws {
    draws::parse(log, start, end).unwrap()
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(
        args.len(),
        4,
        "expected reference-run candidate-run first-tick end-exclusive"
    );
    let start = args[2].parse().unwrap();
    let end = args[3].parse().unwrap();
    let read = |i: usize, name: &str| fs::read_to_string(Path::new(&args[i]).join(name)).unwrap();
    for file in ["tape.csv", "poses.csv"] {
        let a = read(0, file);
        assert!(
            !a.is_empty() && a == read(1, file),
            "missing or mismatched {file}"
        );
    }
    let [before, after] = [0, 1].map(|i| parse(&read(i, "guest.log"), start, end));
    let mut totals = BTreeMap::<u32, [[u64; 8]; 2]>::new();
    let mut paired = 0;
    for (tick, rooms) in &before {
        let Some(other) = after.get(tick) else {
            continue;
        };
        assert!(
            rooms.keys().eq(other.keys()),
            "changed visible rooms at {tick:?}"
        );
        paired += 1;
        for (&room, base) in rooms {
            let sums = totals.entry(room).or_default();
            for (dst, src) in sums.iter_mut().zip([base, &other[&room]]) {
                for (sum, &value) in dst.iter_mut().zip(src) {
                    *sum += u64::from(value)
                }
            }
        }
    }
    assert!(!totals.is_empty(), "no paired room draws");
    println!(
        "Ticks {start}..{end} · {paired} paired frames of {} and {}",
        before.len(),
        after.len()
    );
    println!("Mean per paired frame including hidden rooms");
    println!("room build cells quads vertices culled packets robust merged replaced");
    for (room, pair) in totals {
        for (name, row) in ["before", "after"].into_iter().zip(pair) {
            print!("{room} {name:6}");
            for value in row {
                print!(" {:.1}", value as f64 / paired as f64)
            }
            println!();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_only_the_committed_retry_inside_the_window() {
        let log="camera-pose,40,\ngrid-room,0,2,1,2,3,1,1,0,0,0,\ngrid-room,1,1,2,3,4,1,2,0,1,2,\ngrid-draw,1,2,3,4,1,2,1,2,0,0,\ncamera-pose,41,\ngrid-draw,0,0,0,0,0,0,0,0,0,0,";
        let frames = parse(log, 40, 41);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[&(40, 0)].len(), 1);
        assert_eq!(frames[&(40, 0)][&1], [2, 3, 4, 1, 2, 0, 1, 2]);
    }
    #[test]
    #[should_panic(expected = "overflow")]
    fn rejects_incomplete_draw() {
        parse("camera-pose,40,\ngrid-draw,0,0,0,0,0,0,0,0,0,1,", 40, 41);
    }
}
