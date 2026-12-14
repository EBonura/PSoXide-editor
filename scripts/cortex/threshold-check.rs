// Check the covered return using actual motor positions (80 units per sector).
use std::{env, fs};

fn main() {
    let log = fs::read_to_string(env::args().nth(1).expect("guest log")).unwrap();
    let route = env::args().nth(2);
    let west = route.as_deref() == Some("west");
    if west || route.as_deref() == Some("cleft") {
        check_north_seal(&log);
        check_counterweight(&log);
    }
    let gates: &[(_, [i32; 3], [u32; 3])] = if west {
        &[
            ("court", [827, 240, -670], [75, 4, 55]),
            ("north sill", [933, 285, -1490], [40, 5, 40]),
            ("low passage", [933, 105, -2210], [35, 4, 25]),
            ("west fork", [760, 105, -2280], [24, 4, 28]),
            ("first landing", [760, 143, -2440], [24, 4, 30]),
            ("outer turn", [600, 180, -2440], [30, 4, 24]),
            ("assay 08", [600, 205, -2280], [25, 4, 25]),
            ("foot", [600, 105, -2040], [25, 4, 30]),
            ("rejoin", [920, 105, -2040], [30, 4, 25]),
            ("return", [920, 285, -1330], [40, 4, 25]),
        ]
    } else if route.as_deref() == Some("cleft") {
        &[
            ("court", [827, 240, -670], [75, 4, 55]),
            ("north sill", [933, 285, -1490], [40, 5, 40]),
            ("descent", [933, 193, -1776], [40, 15, 35]),
            ("basalt", [933, 105, -2062], [40, 4, 35]),
            ("overlook", [933, 105, -2268], [40, 4, 12]),
            ("ascent", [902, 203, -1750], [40, 15, 35]),
            ("return", [902, 285, -1330], [40, 4, 25]),
        ]
    } else {
        &[
            ("court", [830, 240, -670], [75, 4, 55]),
            ("threshold", [900, 285, -1340], [105, 12, 70]),
            ("covered rise", [680, 340, -1360], [80, 35, 70]),
            ("west turn", [445, 400, -1360], [40, 4, 75]),
            ("upper passage", [440, 400, -1000], [40, 4, 45]),
            ("ladder gallery", [440, 400, -760], [70, 4, 90]),
        ]
    };
    let mut next = 0;
    let mut draws = 0;
    let mut last: Option<[i32; 3]> = None;
    for line in log.lines() {
        if let Some((_, row)) = line.split_once("grid-draw,") {
            if next > 0 {
                let mut counts = row.split(',').skip(8);
                assert_eq!(
                    (counts.next(), counts.next()),
                    (Some("0"), Some("0")),
                    "missing geometry or overflow near {last:?}"
                );
                draws += 1;
            }
            continue;
        }
        let Some((_, tail)) = line.split_once("camera-pose,") else {
            continue;
        };
        let mut fields = tail.split(',').map(|s| s.parse::<i32>().unwrap());
        let [tick, x, y, z] = std::array::from_fn(|_| fields.next().unwrap());
        let pos = [x, y, z];
        if let Some([px, py, pz]) = last {
            assert!(
                x.abs_diff(px) <= 18 && z.abs_diff(pz) <= 18 && y.abs_diff(py) <= 12,
                "discontinuity at {tick} from {last:?} to {pos:?}"
            );
        }
        if let Some(&(name, target, tolerance)) = gates.get(next) {
            if (0..3).all(|i| pos[i].abs_diff(target[i]) <= tolerance[i]) {
                println!("{tick} {name} {pos:?}");
                next += 1;
            }
        }
        if next > 0 {
            // The incline has a sightline through the south wall. A solid
            // sector here used to halve the exploration arm for 85 ticks.
            let distance = fields.nth(8).expect("missing camera arm");
            assert!(
                distance >= 200,
                "camera squeezed to {distance} at {tick} near {pos:?}"
            );
            last = Some(pos);
        }
    }
    if let Some(&(name, ..)) = gates.get(next) {
        panic!("missed {name}, ended at {last:?}");
    }
    assert!(draws > 0, "missing grid draw records");
    println!("{draws} complete grid draws from the court onward");
}

// The Cleft tape runs straight through the pressure door with no use input.
// Check real draws on either side of the trigger, including any retries.
fn check_north_seal(log: &str) {
    let mut position = None;
    let mut approach = 0;
    let mut closed = 0;
    let mut revealed = 0;
    let mut crossed = false;
    let mut first_gap = None;
    let mut open_quads = 0;
    let mut saw_loader = false;
    for line in log.lines() {
        if let Some((_, asset)) = line.split_once("queue-asset,") {
            if position.is_none() {
                saw_loader = true;
            }
            if matches!(position, Some((720..=960, 300..=550))) {
                panic!("texture requested during north seal reveal at {position:?}: {asset}");
            }
        }
        if let Some((_, row)) = line.split_once("camera-pose,") {
            let mut fields = row.split(',').skip(1).map(|s| s.parse::<i32>().unwrap());
            let [x, y, z] = std::array::from_fn(|_| fields.next().unwrap());
            if revealed > 0 && (720..960).contains(&x) && y == 240 && z < 300 {
                crossed = true;
            }
            position = Some((x, z));
        }
        let Some((720..=960, z)) = position else {
            continue;
        };
        let Some((_, row)) = line.split_once("grid-room,") else {
            continue;
        };
        let mut fields = row.split(',');
        let room = fields.nth(1).unwrap();
        let quads = fields.nth(1).unwrap().parse::<u32>().unwrap();
        let packets = fields.nth(2).unwrap().parse::<u32>().unwrap();
        // The rising slab should progressively reveal the Weigh House.
        // Compare to the same run after the lip passes the eye, so changes
        // in mesh density don't require absolute polygon thresholds.
        if room == "2" && packets > 0 {
            if (465..=499).contains(&z) {
                first_gap.get_or_insert(quads);
            } else if (350..=410).contains(&z) {
                open_quads = open_quads.max(quads);
            }
        }
        // Trigger starts at Z 500. Leave room for a complete draw either
        // side of it and stop before Aletha passes through the slab at 320.
        // Include the south aisle where another shutter is closer to the eye.
        if (550..=2400).contains(&z) {
            assert!(
                !matches!(room, "2" | "3"),
                "room {room} drawn behind closed seal at Z {z}"
            );
            if room == "1" && packets > 0 {
                if z <= 1600 {
                    closed += 1;
                }
                if z > 2100 {
                    approach += 1;
                }
            }
        } else if (330..=460).contains(&z) && room == "2" && packets > 0 {
            revealed += 1;
        }
    }
    assert!(
        saw_loader,
        "missing texture request diagnostics during loading"
    );
    assert!(
        approach > 0 && closed > 0 && revealed > 0 && crossed,
        "north seal failed: approach={approach}, closed={closed}, revealed={revealed}, crossed={crossed}"
    );
    if env::var("CORTEX_RISING_SHUTTERS").as_deref() == Ok("1") {
        let first = first_gap.expect("no court geometry visible under rising seal");
        assert!(
            first > 0 && first * 2 < open_quads,
            "seal quads {first} -> {open_quads}"
        );
        println!("Weigh House quads under seal {first} -> {open_quads}");
    }
    println!(
        "North seal: {closed} closed bridge draws, {revealed} visible court draws before crossing"
    );
}

// A camera-room exit alone cannot hide the Cleft on the bridge. Exercise
// the destination seal there, across the seam and on both legs of the walk.
fn check_counterweight(log: &str) {
    let mut z = None;
    let mut crossed = false;
    let (mut closed, mut early, mut revealed, mut returned) = (0, 0, 0, 0);
    for line in log.lines() {
        if let Some((_, row)) = line.split_once("camera-pose,") {
            let p = row.split(',').nth(3).unwrap().parse::<i32>().unwrap();
            crossed |= p < -1600;
            z = Some(p);
        }
        let Some(z) = z else { continue };
        let Some((_, row)) = line.split_once("grid-room,") else {
            continue;
        };
        let mut fields = row.split(',');
        let room = fields.nth(1).unwrap();
        let packets = fields.nth(4).unwrap().parse::<usize>().unwrap();
        if !crossed && (-1050..=470).contains(&z) {
            assert_ne!(room, "3", "Cleft submitted through closed stone at Z {z}");
            if room == "2" && packets > 0 {
                closed += 1;
            }
        }
        if room == "3" && packets > 0 {
            if !crossed && (-1180..=-1070).contains(&z) {
                early += 1;
            }
            if !crossed && (-1390..=-1200).contains(&z) {
                revealed += 1;
            }
            if crossed && (-1410..=-1320).contains(&z) {
                returned += 1;
            }
        }
    }
    assert!(
        closed > 0 && early > 0 && revealed > 0 && returned > 0,
        "counterweight closed={closed} early={early} revealed={revealed} returned={returned}"
    );
    println!("Counterweight passed with {closed} court draws before opening, {early} early Cleft draws, {revealed} near the threshold and {returned} after returning");
}
