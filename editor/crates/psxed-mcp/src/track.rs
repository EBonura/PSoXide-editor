//! The player's path through a playtest, from the guest's camera-pose log.
//!
//! A disc built with the guest's `camera-pose-log` feature prints one
//! `camera-pose,tick,player.x,player.y,player.z,...` line per update. The
//! emulator stamps each line with the bus cycle it arrived at
//! (`[guest f<frame> c<cycles>] ...`), and the route log maps bus cycles to
//! port-1 polls, so every position lands on the poll it belongs to. Positions
//! are runtime units; times 16 is editor units, the same units nodes use.

use std::fmt::Write as _;

/// Editor units per runtime unit.
pub const EDITOR_PER_RUNTIME: i32 = 16;

/// The player at one poll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sample {
    /// Port-1 poll (simulation tick) the position belongs to.
    pub poll: u64,
    /// Player position, EDITOR units.
    pub editor: [i32; 3],
    /// Spring arm length in runtime units and collision flag, when logged.
    pub arm: Option<(i32, bool)>,
    /// True only when the logged motor is grounded without flight or attachment.
    pub grounded: Option<bool>,
}

/// Pull the player's positions out of the emulator's output, each placed on
/// its poll through `route_csv`.
pub fn parse(output: &str, route_csv: &str) -> Vec<Sample> {
    let mut lines = route_csv.lines();
    let Some(header) = lines.next() else {
        return Vec::new();
    };
    let cols: Vec<&str> = header.split(',').collect();
    let (Some(cycle_col), Some(poll_col)) = (
        cols.iter().position(|c| *c == "bus_cycles"),
        cols.iter().position(|c| *c == "port1_polls"),
    ) else {
        return Vec::new();
    };
    let ticks: Vec<(i64, u64)> = lines
        .filter_map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            Some((
                cells.get(cycle_col)?.parse().ok()?,
                cells.get(poll_col)?.parse().ok()?,
            ))
        })
        .collect();
    let mut out = Vec::new();
    for line in output.lines() {
        let Some(rest) = line.split("] camera-pose,").nth(1) else {
            continue;
        };
        let Some(cycles) = line
            .split(" c")
            .nth(1)
            .and_then(|s| s.split(']').next())
            .and_then(|s| s.parse::<i64>().ok())
        else {
            continue;
        };
        // Keep field positions even on incomplete or older guest logs.
        let mut fields = rest.split(',').map(|v| v.trim().parse::<i32>().ok());
        let [Some(_), Some(x), Some(y), Some(z)] = std::array::from_fn(|_| fields.next().flatten())
        else {
            continue;
        };
        // Skip eye, focus, yaw and pitch. A short arm on its own can
        // also be an intentional change of stance or framing.
        let arm = match (fields.nth(8).flatten(), fields.next().flatten()) {
            (Some(length), Some(flag @ 0..=1)) if length >= 0 => Some((length, flag == 1)),
            _ => None,
        };
        // The last route row at or before this line's bus cycle.
        let at = ticks.partition_point(|(c, _)| *c <= cycles);
        let poll = at.checked_sub(1).map_or(0, |i| ticks[i].1);
        out.push(Sample {
            poll,
            editor: [x, y, z].map(|v| v.saturating_mul(EDITOR_PER_RUNTIME)),
            arm,
            grounded: fields
                .nth(7)
                .flatten()
                .filter(|v| (0..=7).contains(v))
                .map(|v| v == 1),
        });
    }
    out
}

/// Guest debug lines worth reporting by name, with the route poll each landed
/// on: the hook runtime's `arch:attached`, `arch:drop`, `arch:blocked` and
/// `arch:timeout` (a perch, its end, a flight that hit something, a perch that
/// ran out of air time).
pub fn events(output: &str, route_csv: &str) -> Vec<(u64, String)> {
    let mut lines = route_csv.lines();
    let Some(header) = lines.next() else {
        return Vec::new();
    };
    let cols: Vec<&str> = header.split(',').collect();
    let (Some(cycle_col), Some(poll_col)) = (
        cols.iter().position(|c| *c == "bus_cycles"),
        cols.iter().position(|c| *c == "port1_polls"),
    ) else {
        return Vec::new();
    };
    let ticks: Vec<(i64, u64)> = lines
        .filter_map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            Some((
                cells.get(cycle_col)?.parse().ok()?,
                cells.get(poll_col)?.parse().ok()?,
            ))
        })
        .collect();
    let mut out = Vec::new();
    for line in output.lines() {
        let Some(name) = line.split("] arch:").nth(1).map(str::trim) else {
            continue;
        };
        let Some(cycles) = line
            .split(" c")
            .nth(1)
            .and_then(|s| s.split(']').next())
            .and_then(|s| s.parse::<i64>().ok())
        else {
            continue;
        };
        let at = ticks.partition_point(|(c, _)| *c <= cycles);
        let poll = at.checked_sub(1).map_or(0, |i| ticks[i].1);
        out.push((poll, format!("arch:{name}")));
    }
    out
}

/// The events as report lines, polls relative to the route start.
pub fn describe_events(events: &[(u64, String)], from_poll: u64) -> String {
    if events.is_empty() {
        return String::new();
    }
    let mut out = String::from("hook events (route poll):");
    for (poll, name) in events {
        let _ = write!(out, " {} at {}", name, poll.saturating_sub(from_poll));
        out.push(',');
    }
    out.pop();
    out.push('\n');
    out
}

/// The sample at or after `poll`, else the last one.
pub fn at_poll(samples: &[Sample], poll: u64) -> Option<Sample> {
    samples
        .iter()
        .find(|s| s.poll >= poll)
        .or_else(|| samples.last())
        .copied()
}

/// A short account of the path: where the route's polls start and end, the
/// positions at the polls asked for, and how high and low the player went.
pub fn describe(samples: &[Sample], from_poll: u64, wanted: &[u64]) -> String {
    let inside: Vec<&Sample> = samples.iter().filter(|s| s.poll >= from_poll).collect();
    let (Some(first), Some(last)) = (inside.first(), inside.last()) else {
        return "player path: no camera-pose lines came back (the disc needs the guest's camera-pose-log feature; build without skip_build)\n".to_string();
    };
    let mut out = format!(
        "player path (editor units): start [{}, {}, {}] -> end [{}, {}, {}] over {} update(s)\n",
        first.editor[0],
        first.editor[1],
        first.editor[2],
        last.editor[0],
        last.editor[1],
        last.editor[2],
        inside.len()
    );
    let lowest = inside.iter().map(|s| s.editor[1]).min().unwrap_or(0);
    if inside.iter().any(|s| s.arm.is_some()) {
        let mut runs = Vec::new();
        for span in inside.split(|s| !matches!(s.arm, Some((_, true)))) {
            if let Some(tight) = span.iter().min_by_key(|s| s.arm.unwrap().0) {
                runs.push((tight.arm.unwrap().0, span, tight));
            }
        }
        runs.sort_by_key(|r| r.0);
        let _ = writeln!(
            out,
            "camera collision: {} pull-in(s), up to five closest shown",
            runs.len()
        );
        for (length, span, tight) in runs.into_iter().take(5) {
            let _ = writeln!(out, "  route polls {}..{}: min arm {length} runtime units at {} near {:?} (editor units)",
                span[0].poll - from_poll, span[span.len()-1].poll - from_poll,
                tight.poll - from_poll, tight.editor);
        }
    }
    let highest = inside.iter().map(|s| s.editor[1]).max().unwrap_or(0);
    let _ = writeln!(
        out,
        "height range {lowest}..{highest} (a fall shows as a low minimum)"
    );
    for poll in wanted {
        if let Some(s) = at_poll(samples, from_poll + poll) {
            let _ = writeln!(
                out,
                "  at route poll {poll}: [{}, {}, {}]",
                s.editor[0], s.editor[1], s.editor[2]
            );
        }
    }
    // The whole path at a glance, one point every half second. A player who
    // stands still (against a wall, say) is one `from-to:` entry, not twenty.
    let last_poll = last.poll;
    let mut runs: Vec<(u64, u64, [i32; 3])> = Vec::new();
    let mut poll = from_poll;
    while poll <= last_poll {
        if let Some(s) = at_poll(samples, poll) {
            let at = poll - from_poll;
            match runs.last_mut() {
                Some((_, to, pos)) if *pos == s.editor => *to = at,
                _ => runs.push((at, at, s.editor)),
            }
        }
        poll += 30;
    }
    let mut trace = String::new();
    for (from, to, pos) in &runs {
        let when = if from == to {
            from.to_string()
        } else {
            format!("{from}-{to}")
        };
        let _ = write!(trace, " {when}:[{},{},{}]", pos[0], pos[1], pos[2]);
    }
    let _ = writeln!(
        out,
        "path, route poll:[x,y,z] every 30 polls (a stay is from-to):{trace}"
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_events_land_on_their_polls() {
        let route = "route_tick,bus_cycles,port1_polls\n0,0,0\n1,1000,10\n2,2000,20\n3,3000,30\n";
        let log = "[guest f1 c2500] arch:attached\n[guest f3 c2999] camera-pose,1\n[guest f3 c3999] arch:drop\n";
        let events = events(log, route);
        assert_eq!(
            events,
            vec![
                (20, "arch:attached".to_string()),
                (30, "arch:drop".to_string())
            ]
        );
        let text = describe_events(&events, 10);
        assert_eq!(
            text,
            "hook events (route poll): arch:attached at 10, arch:drop at 20\n"
        );
        assert!(describe_events(&[], 0).is_empty());
    }

    #[test]
    fn pose_lines_land_on_their_polls_in_editor_units() {
        let route = "route_tick,bus_cycles,port1_polls\n0,0,0\n1,1000,10\n2,2000,20\n3,3000,30\n";
        let log = "[guest f1 c500] camera-pose,0,280,4,360,1,2,3\n\
                   [guest f2 c2500] camera-pose,1,281,5,300,1,2,3\n\
                   [guest f3 c9999] unrelated line\n";
        let samples = parse(log, route);
        assert_eq!(samples.len(), 2);
        assert_eq!(
            samples[0],
            Sample {
                poll: 0,
                editor: [4480, 64, 5760],
                grounded: None,
                arm: None
            }
        );
        assert_eq!(samples[1].poll, 20);
        assert_eq!(at_poll(&samples, 5).unwrap().poll, 20);
        assert_eq!(at_poll(&samples, 99).unwrap().poll, 20);
        let text = describe(&samples, 0, &[0, 20]);
        assert!(text.contains("start [4480, 64, 5760]"), "{text}");
        assert!(text.contains("height range 64..80"), "{text}");
        assert!(!text.contains("camera collision"));
    }

    #[test]
    fn camera_contacts_exclude_warmup_and_intentional_zoom() {
        let route = "bus_cycles,port1_polls\n0,0\n10,10\n20,20\n30,30\n40,40\n";
        let mut log = String::new();
        for (cycle, arm, hit) in [
            (0, 20, 1),
            (10, 150, 1),
            (20, 102, 1),
            (30, 80, 0),
            (40, 170, 1),
        ] {
            writeln!(
                log,
                "[guest f0 c{cycle}] camera-pose,1,3,4,-5,0,0,0,0,0,0,0,0,{arm},{hit},"
            )
            .unwrap();
        }
        let text = describe(&parse(&log, route), 10, &[]);
        assert!(text.contains("2 pull-in(s)"));
        assert!(text.contains("0..10: min arm 102 runtime units at 10 near [48, 64, -80]"));
        assert!(text.contains("30..30: min arm 170"));
    }
}
/// Require ordered, supported visits to inclusive editor-space boxes.
/// Each visit consumes a separate sample after warm-up.
pub fn ground_route(
    samples: &[Sample],
    start: u64,
    zones: &[[[i32; 3]; 2]],
) -> Result<String, String> {
    let mut route = samples.iter().filter(|s| s.poll >= start);
    let mut report = String::new();
    for (idx, [low, high]) in zones.iter().enumerate() {
        let hit = route.find(|s| {
            s.grounded == Some(true) && (0..3).all(|i| (low[i]..=high[i]).contains(&s.editor[i]))
        });
        let Some(sample) = hit else {
            return Err(format!("{report}No grounded visit to zone {} {low:?}..{high:?}. Check the route and motor flags in the camera-pose log.",idx+1));
        };
        writeln!(
            report,
            "Ground zone {} at route poll {} {:?}.",
            idx + 1,
            sample.poll - start,
            sample.editor
        )
        .unwrap();
    }
    Ok(report)
}

#[cfg(test)]
mod visit_tests {
    use super::*;
    #[test]
    fn requires_order_and_support_after_warmup() {
        let route = "bus_cycles,port1_polls\n0,0\n100,10\n200,20\n300,30\n";
        let mut log = String::new();
        for (i, x, flag) in [(0, 1, 1), (1, 1, 2), (2, 2, 1), (3, 1, 1)] {
            writeln!(
                log,
                "[guest f0 c{}] camera-pose,{i},{x},0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,{flag},",
                i * 100
            )
            .unwrap();
        }
        let samples = parse(&log, route);
        let a = [[16, 0, 0]; 2];
        let b = [[32, 0, 0]; 2];
        assert!(ground_route(&samples, 1, &[a, b]).is_err());
        assert!(ground_route(&samples, 1, &[b, a]).is_ok());
        assert!(ground_route(&samples, 1, &[b, b]).is_err());
        assert!(ground_route(&[], 0, &[b]).is_err());
    }
}
