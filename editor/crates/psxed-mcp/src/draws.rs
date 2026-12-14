//! Committed grid geometry from a camera-pose-log diagnostic replay.
//! A packet reservation retry restarts the room list within the same pose.
use std::{collections::BTreeMap, fmt::Write as _};

/// (Simulation tick, draw ordinal within the pose) → room index → grid-room counters after the pass and room IDs.
pub type Draws = BTreeMap<(u32, usize), BTreeMap<u32, [u32; 8]>>;

fn fields<const N: usize>(row: &str, line: usize) -> Result<[u32; N], String> {
    let mut parts = row.split(',');
    let mut values = [0; N];
    for v in &mut values {
        *v = parts
            .next()
            .and_then(|s| s.trim().parse().ok())
            .ok_or_else(|| format!("Invalid grid diagnostic on line {line}"))?;
    }
    Ok(values)
}

/// Validate and collect completed draws in the half-open simulation tick range.
pub fn parse(log: &str, start: u32, end: u32) -> Result<Draws, String> {
    if start >= end {
        return Err("Expected first_tick < end_tick".into());
    }
    let mut frames = Draws::new();
    let mut pending = BTreeMap::new();
    let mut attempt = 0;
    let mut pose = None;
    let mut ordinal = 0;
    for (i, line) in log.lines().enumerate() {
        if let Some((_, s)) = line.split_once("camera-pose,") {
            if !pending.is_empty() {
                return Err(format!("Uncommitted room draw before line {}", i + 1));
            }
            let [tick] = fields(s, i + 1)?;
            ordinal = 0;
            pose = (start..end).contains(&tick).then_some(tick);
            continue;
        }
        let Some(tick) = pose else { continue };
        if let Some((_, s)) = line.split_once("grid-room,") {
            let [pass, room, rest @ ..] = fields::<10>(s, i + 1)?;
            if pass != attempt {
                pending.clear();
                attempt = pass;
            }
            if pending.insert(room, rest).is_some() {
                return Err(format!("Duplicate room {room} at tick {tick}"));
            }
        } else if let Some((_, s)) = line.split_once("grid-draw,") {
            let total = fields::<10>(s, i + 1)?;
            if total[8] != 0 || total[9] != 0 {
                return Err(format!(
                    "Missing material, refused room or overflow at tick {tick}"
                ));
            }
            // Robust packets are already included in packets. There is no separate
            // robust count in grid-draw. Guest u16 counters saturate on addition.
            for (index, column) in [0, 1, 2, 3, 4, 6, 7].into_iter().enumerate() {
                let sum = pending.values().map(|v| u64::from(v[column])).sum::<u64>();
                let limit = if column == 4 {
                    u32::MAX
                } else {
                    u16::MAX.into()
                };
                if sum.min(limit.into()) != u64::from(total[index + 1]) {
                    return Err(format!(
                        "Room totals differ at tick {tick}, column {column}"
                    ));
                }
            }
            // An open message can hold a single pose for many complete draws.
            // A new camera record resets the ordinal, so reused ticks still fail.
            if frames
                .insert((tick, ordinal), std::mem::take(&mut pending))
                .is_some()
            {
                return Err(format!("Duplicate draw at tick {tick}"));
            }
            ordinal += 1;
        }
    }
    if !pending.is_empty() {
        return Err("Truncated final draw".into());
    }
    if frames.is_empty() {
        return Err("No completed grid draws in this simulation window. Use a camera-pose-log build with grid-room logging.".into());
    }
    Ok(frames)
}

#[derive(Default)]
struct Room {
    draws: usize,
    totals: [u64; 8],
    first: u32,
    last: u32,
    peak: u32,
    peak_tick: u32,
}

/// Averages include zero for each frame in which the room was absent.
pub fn report(log: &str, start: u32, end: u32) -> Result<String, String> {
    let frames = parse(log, start, end)?;
    let mut rooms = BTreeMap::<u32, Room>::new();
    let mut peak = (0, frames.keys().next().unwrap().0);
    for (&(tick, _), draw) in &frames {
        let mut count = 0;
        for (&id, counters) in draw {
            let room = rooms.entry(id).or_default();
            if room.draws == 0 {
                room.first = tick;
            }
            if room.draws == 0 || counters[1] > room.peak {
                room.peak = counters[1];
                room.peak_tick = tick;
            }
            room.draws += 1;
            room.last = tick;
            for (sum, &v) in room.totals.iter_mut().zip(counters) {
                *sum += u64::from(v)
            }
            count += u64::from(counters[1]);
        }
        if count > peak.0 {
            peak = (count, tick);
        }
    }
    let mut order: Vec<_> = rooms.into_iter().collect();
    order.sort_by_key(|(_, room)| std::cmp::Reverse(room.totals[1]));
    // User-facing coordinates follow the editor's 16:1 scale. Keep a
    // counter-only report available for older logs with just a tick.
    let mut out = format!(
        "{} complete grid draws at simulation ticks [{start}, {end}). Peak {} selected quads at tick {}.\n",
        frames.len(), peak.0, peak.1
    );
    let position = log.lines().find_map(|line| {
        let mut parts = line.split_once("camera-pose,")?.1.split(',');
        if parts.next()?.parse::<u32>().ok()? != peak.1 {
            return None;
        }
        let mut xyz = [0; 6];
        for v in &mut xyz {
            *v = parts.next()?.parse::<i64>().ok()?.checked_mul(16)?;
        }
        Some(xyz)
    });
    if let Some(xyz) = position {
        writeln!(
            out,
            "Peak in editor units. Player {:?}, camera {:?}",
            &xyz[..3],
            &xyz[3..]
        )
        .unwrap();
    }
    out.push_str("Means per complete draw, including absent rooms. LOD shows merged quads and original faces replaced.\n");
    out.push_str("room draws first last peak@tick cells quads vertices screen_culled packets robust merged replaced\n");
    for (id, r) in order.iter().take(32) {
        write!(
            out,
            "{id} {} {} {} {}@{}",
            r.draws, r.first, r.last, r.peak, r.peak_tick
        )
        .unwrap();
        for v in r.totals {
            write!(out, " {:.1}", v as f64 / frames.len() as f64).unwrap();
        }
        out.push('\n');
    }
    if order.len() > 32 {
        writeln!(out, "{} more rooms omitted", order.len() - 32).unwrap();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "[guest f0 c15] camera-pose,7,2,3,-4,5,6,7,\n\
        grid-room,0,1,5,8,10,2,6,1,2,6,\n\
        grid-draw,1,5,8,10,2,6,2,6,0,0,\n\
        camera-pose,9,\n\
        grid-draw,0,0,0,0,0,0,0,0,0,0,";

    #[test]
    fn counts_absent_draws_and_reports_peak_simulation_tick() {
        let text = report(LOG, 7, 10).unwrap();
        assert!(text.contains("Player [32, 48, -64], camera [80, 96, 112]"));
        assert!(text.contains("Peak 8 selected quads at tick 7"));
        assert!(text.contains("1 1 7 7 8@7 2.5 4.0 5.0 1.0 3.0 0.5 1.0 3.0"));
        assert!(report(LOG, 7, 9).unwrap().contains("8@7 5.0 8.0"));
    }

    #[test]
    fn held_pose_counts_each_draw_and_checks_later_frames() {
        let held = LOG.replace("camera-pose,9,", "");
        let frames = parse(&held, 7, 8).unwrap();
        assert_eq!(frames[&(7, 0)][&1][1], 8);
        assert!(frames[&(7, 1)].is_empty());
        assert!(report(&held, 7, 8).unwrap().contains("8@7 2.5 4.0"));
        let corrupt = held.replace("grid-draw,0,0,", "grid-draw,0,1,");
        assert!(parse(&corrupt, 7, 8).is_err());
    }

    #[test]
    fn refuses_partial_or_corrupt_samples() {
        for log in [
            LOG.replace("5,8,10", "bad,8,10"),
            LOG.replace("grid-draw,1,5", "grid-draw,1,7"),
            LOG.split_once("grid-draw,").unwrap().0.to_string(),
            LOG.replace("camera-pose,9", "camera-pose,7"),
        ] {
            assert!(report(&log, 7, 10).is_err());
        }
        assert!(report(LOG, 8, 9).is_err());
        assert!(report(LOG, 9, 7).is_err());
    }
}
