// Verify physical crossings in order. Camera-pose records contain integer
// world units, with 80 units per sector in the service galleries.
use std::{collections::BTreeMap, env, fs};
fn main() {
    let path = env::args().nth(1).expect("pass a diagnostic emulator log");
    let log = fs::read_to_string(path).unwrap();
    let gates = [
        ("entry", 840, 240, 2160),
        ("bridge", 840, 310, 1120),
        ("north landing", 840, 240, 454),
        ("east ramp", 1400, 20, 1120),
        ("underpass", 840, 15, 1120),
        ("west ramp", 290, 20, 1120),
        ("south landing", 280, 240, 1880),
        ("return", 840, 240, 2160),
    ];
    let mut next = 0;
    let mut passage_samples = 0;
    let mut merged_frames = 0;
    let mut jamb_min = i32::MAX;
    let mut stop_min = i32::MAX;
    let mut stop_samples = 0;
    let mut previous: Option<(i32, i32)> = None;
    let mut pending = BTreeMap::new();
    let mut attempt = 0;
    let mut frames = [0u32; 2];
    let mut costs = BTreeMap::<(usize, u32), [u32; 8]>::new();
    for line in log.lines() {
        if let Some((_, tail)) = line.split_once("grid-room,") {
            let mut fields = tail.split(',').map(|v| v.parse::<u32>().unwrap());
            let pass = fields.next().unwrap();
            if pass != attempt {
                pending.clear();
                attempt = pass;
            }
            let room = fields.next().unwrap();
            let counts: [u32; 8] = std::array::from_fn(|_| fields.next().unwrap());
            assert!(
                pending.insert(room, counts).is_none(),
                "duplicate room {room}"
            );
            continue;
        }
        if let Some((_, tail)) = line.split_once("grid-draw,") {
            if matches!(next, 1 | 2) && !pending.is_empty() {
                let packets = tail.split(',').nth(5).unwrap().parse::<u32>().unwrap();
                assert_eq!(
                    pending.values().map(|v| v[4]).sum::<u32>(),
                    packets,
                    "room counters disagree with the committed gallery draw"
                );
                frames[next - 1] += 1;
                for (&room, counts) in &pending {
                    let total = costs.entry((next - 1, room)).or_default();
                    for (sum, count) in total.iter_mut().zip(counts) {
                        *sum += count;
                    }
                }
            }
            pending.clear();
            if next > 0 {
                let mut cols = tail.split(',').skip(6).map(|v| v.parse::<u32>().unwrap());
                let [proxies, replaced, missing, overflow] =
                    std::array::from_fn(|_| cols.next().unwrap());
                assert_eq!(
                    (missing, overflow),
                    (0, 0),
                    "incomplete grid draw at {previous:?}"
                );
                if next == 2 && proxies > 0 && replaced > 0 {
                    merged_frames += 1;
                }
            }
            continue;
        }
        let Some((_, tail)) = line.split_once("camera-pose,") else {
            continue;
        };
        let mut cols = tail.split(',').map(|v| v.parse::<i32>().unwrap());
        let [tick, x, y, z] = std::array::from_fn(|_| cols.next().unwrap());
        if next == 0 && (950..1200).contains(&x) && (2440..=2480).contains(&z) {
            jamb_min = jamb_min.min(cols.clone().nth(8).unwrap());
        }
        // Continue through the stop after the last gate. The boom can
        // collapse here long after the geometry crossing has succeeded.
        if next == gates.len() && z >= 2536 {
            stop_min = stop_min.min(cols.clone().nth(8).unwrap());
            stop_samples += 1;
        }
        if matches!(next, 4 | 5) && (700..=970).contains(&x) && y == 15 && (z - 1120).abs() <= 16 {
            let arm = cols.nth(8).unwrap();
            let right_x = cols.nth(1).unwrap();
            assert_eq!(right_x, 0, "unexpected yaw input at {tick}");
            assert!(
                arm >= 150,
                "camera crowded the crossing at {tick}, arm {arm}"
            );
            passage_samples += 1;
        }
        if next > 0 {
            let (t, h) = previous.unwrap();
            assert!(tick > t && tick - t <= 4, "missing samples around {tick}");
            assert!(
                (y - h).abs() <= 3 * (tick - t),
                "vertical discontinuity at {tick}: {h} to {y}"
            );
        }
        previous = Some((tick, y));
        if next == gates.len() {
            continue;
        }
        let (name, gx, gy, gz) = gates[next];
        if (x - gx).abs() <= 24 && (y - gy).abs() <= 5 && (z - gz).abs() <= 16 {
            println!("{tick:4} {name:16} {x} {y} {z}");
            next += 1;
            if next == gates.len() {
                assert!(passage_samples > 0, "missing underpass camera samples");
                assert!(
                    merged_frames > 0,
                    "no active far geometry merges after bridge"
                );
                println!(
                    "{merged_frames} frames with active merges between bridge and north landing"
                );
            }
        }
    }
    if let Some(gate) = gates.get(next) {
        panic!("route never reached {}", gate.0);
    }
    if !costs.is_empty() {
        println!("Mean per frame including frames where a room was hidden");
        println!("segment room frames cells quads vertices culled packets robust merged replaced");
        for ((part, room), totals) in costs {
            let n = frames[part];
            print!("{} {room} {n}", ["approach", "crossing"][part]);
            for count in totals {
                print!(" {:.1}", f64::from(count) / f64::from(n));
            }
            println!();
        }
    }
    assert!((180..i32::MAX).contains(&jamb_min), "jamb arm {jamb_min}");
    assert!(stop_samples >= 30, "missing return stop");
    assert!(stop_min >= 120, "return stop arm {stop_min}");
    println!(
        "Minimum arm at jamb {jamb_min}, at return stop {stop_min} over {stop_samples} updates"
    );
}
