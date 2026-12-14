// Run on camera-pose-log output from the gallery side replays.
use std::{env, fs};
#[allow(dead_code)]
#[path = "../../editor/crates/psxed-mcp/src/draws.rs"]
mod draws;
#[path = "../../editor/crates/psxed-mcp/src/grapple.rs"]
mod grapple;

// Both grapple tapes run straight down the central aisle. Use actual player
// positions so a different render cadence can move the door's first draw.
fn check_north_seal(log: &str) {
    let frames = draws::parse(log, 950, 1700).expect("bridge draw records");
    let mut closed = 0;
    let mut reveal = None;
    let mut open = 0;
    for row in log
        .lines()
        .filter_map(|l| l.split_once("camera-pose,").map(|(_, r)| r))
    {
        let mut fields = row.split(',');
        let tick = fields.next().unwrap().parse::<u32>().unwrap();
        let z = fields.nth(2).unwrap().parse::<i32>().unwrap();
        for (_, rooms) in frames.range((tick, 0)..=(tick, usize::MAX)) {
            if z >= 600 {
                assert!(
                    !rooms.contains_key(&2),
                    "Weigh House drawn behind closed seal at {tick}"
                );
                closed += 1;
            } else if z > 320 && rooms.get(&2).is_some_and(|r| r[4] > 0) {
                let quads = rooms[&2][1];
                reveal.get_or_insert((tick, z, quads));
                if (350..=410).contains(&z) {
                    open = open.max(quads);
                }
            }
        }
    }
    assert!(closed > 0, "no closed approach frames");
    let (tick, z, first) = reveal.expect("Weigh House must draw before the player crosses Z 320");
    // These two tapes approach straight on. Compare committed draws so a
    // packet retry cannot stand in for a visible gap below the moving door.
    if env::var("CORTEX_RISING_SHUTTERS").as_deref() == Ok("1") {
        assert!(
            (465..=499).contains(&z) && first > 0 && first * 2 < open,
            "expected an early partial reveal, got Z {z}, quads {first} -> {open}"
        );
        println!("North court selected quads grew from {first} to {open}.");
    }
    println!("North seal hid the court for {closed} draws. First reveal tick {tick}, Z {z}.");
}

fn main() {
    let mut args = env::args().skip(1);
    let ladder = match args.next().as_deref() {
        Some("assay") => {
            let log = fs::read_to_string(args.next().expect("guest log")).unwrap();
            let crossing = grapple::check(&log, [16352, 4880, -34560]).expect("Assay shelf");
            let mut gates = [
                (1022, 305, -2160),
                (1232, 255, -2152),
                (1235, 205, -2276),
                (934, 105, -2290),
            ]
            .into_iter()
            .peekable();
            let mut last = None;
            for row in log
                .lines()
                .filter_map(|line| line.split_once("] camera-pose,").map(|(_, s)| s))
            {
                let mut fields = row.split(',');
                let tick = fields.next().unwrap().parse::<u32>().unwrap();
                if tick < crossing.touchdown {
                    continue;
                }
                if let Some(t) = last {
                    assert_eq!(tick, t + 1, "missing pose on switchback");
                }
                last = Some(tick);
                let [x, y, z] =
                    std::array::from_fn(|_| fields.next().unwrap().parse::<i32>().unwrap());
                assert_eq!(
                    fields.nth(17),
                    Some("1"),
                    "lost ground at {tick} near {x} {y} {z}"
                );
                if let Some(&(a, b, c)) = gates.peek() {
                    if x.abs_diff(a) <= 20 && y.abs_diff(b) <= 8 && z.abs_diff(c) <= 20 {
                        println!("{tick} switchback {x} {y} {z}");
                        gates.next();
                    }
                }
            }
            assert!(
                gates.peek().is_none(),
                "missed switchback turn {:?}",
                gates.peek()
            );
            println!("{crossing}");
            return;
        }
        Some("plunge") => {
            let log = fs::read_to_string(args.next().expect("guest log")).unwrap();
            check_north_seal(&log);
            let crossing = grapple::check(&log, [14160, 3840, -13984]).expect("strike crown");
            let tick = grapple::charged_cut(&log, &crossing).expect("charged heavy hit");
            println!("{crossing}\nCharged drop connected at tick {tick}.");
            return;
        }
        Some("crown") => {
            let log = fs::read_to_string(args.next().expect("guest log")).unwrap();
            check_north_seal(&log);
            let crossing = grapple::check(&log, [21424, 6400, -12992]).expect("Crown to east walk");
            assert_eq!(crossing.perch, [21424, 7904, -12992]);
            assert_eq!(crossing.landing, [21424, 6400, -12992]);
            // This tape ends stationary. Keep its exact end check in
            // addition to the reusable first-landing test.
            let poses: Vec<_> = log
                .lines()
                .filter_map(|line| line.split_once("] camera-pose,").map(|(_, row)| row))
                .collect();
            for row in &poses[poses.len() - 30..] {
                let fields: Vec<_> = row.split(',').collect();
                assert_eq!(&fields[1..4], ["1339", "400", "-812"]);
                assert_eq!(fields[21], "1", "finish grounded on the east walk");
            }
            let held = poses
                .iter()
                .filter(|row| {
                    let fields: Vec<_> = row.split(',').collect();
                    fields[21] == "2" && fields[1..4] == ["1339", "494", "-812"]
                })
                .count();
            assert!(held >= 30, "missed stable perch");
            println!("{crossing}");
            return;
        }
        Some("ladder") => true,
        Some("lift") => false,
        _ => panic!("pass ladder, lift, assay, plunge or crown, then the guest log"),
    };
    let log = fs::read_to_string(args.next().expect("guest log")).unwrap();
    let (foot, top, exit) = if ladder {
        (520, 440, (435, 400, -755))
    } else {
        (1240, 1240, (1313, 400, -685))
    };
    let stops = [(foot, 240), (top, 400), (foot, 240), (top, 400)];
    let mut reached = 0;
    let mut last = None;
    let mut final_pos = None;
    let mut moving = [0; 3];
    for line in log.lines() {
        let Some((_, values)) = line.split_once("camera-pose,") else {
            continue;
        };
        let mut cols = values.split(',').map(|s| s.parse::<i32>().unwrap());
        let [tick, x, y, z, _, _, _, fx, fy, fz] = std::array::from_fn(|_| cols.next().unwrap());
        final_pos = Some((x, y, z));
        if reached == stops.len() {
            continue;
        }
        if let Some(prev) = last {
            assert!(
                tick > prev && tick - prev <= 3,
                "camera update gap {prev} to {tick}"
            );
        }
        last = Some(tick);
        assert!(
            (fy - y - 80).abs() <= 4 && (fx - x).abs() <= 4 && (fz - z).abs() <= 4,
            "lost focus at {tick}"
        );
        assert_eq!(z, -680, "drift at {tick}");
        if stops[reached] == (x, y) {
            reached += 1;
        } else if reached > 0 && (241..400).contains(&y) {
            moving[reached - 1] += 1;
        }
    }
    assert_eq!(reached, stops.len(), "incomplete traversal");
    assert!(
        moving.iter().all(|&n| n >= 70),
        "insufficient moving samples {moving:?}"
    );
    assert_eq!(final_pos, Some(exit), "missed landing");
    println!("Up, down, up and dismount passed with {moving:?} camera samples between stops");
}
