//! Validate the first grapple on a tracked route using the motor's state.
//! Shared with scripts/cortex/traversal-check.rs. Positions are editor units.

const GROUND: u8 = 1;
const HELD: u8 = 2;
const FLYING: u8 = 4;
const MIN_TICKS: u32 = 30;

/// First completed grapple, in simulation ticks and editor units.
#[derive(Debug)]
pub struct Crossing {
    /// Recorded launch during the crossing.
    pub launch: u32,
    /// Recorded approach during the crossing.
    pub approach: [i32; 3],
    /// Recorded latch during the crossing.
    pub latch: u32,
    /// Recorded perch during the crossing.
    pub perch: [i32; 3],
    /// Recorded release during the crossing.
    pub release: u32,
    /// Recorded touchdown during the crossing.
    pub touchdown: u32,
    /// Recorded landing during the crossing.
    pub landing: [i32; 3],
}

impl std::fmt::Display for Crossing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Grapple passed (simulation ticks, editor units)\nLaunch {} at {:?}, latch {} at {:?}, release {} after {} attached ticks, touchdown {} at {:?}, grounded for at least {} ticks.",
            self.launch,self.approach,self.latch,self.perch,self.release,self.release-self.latch,self.touchdown,self.landing,MIN_TICKS)
    }
}

/// Verify one continuous flight, attachment, drop and stable landing.
/// Never infer support from a stationary position or from the latch itself.
pub fn check(log: &str, target: [i32; 3]) -> Result<Crossing, String> {
    let mut launch = None;
    let mut latch = None;
    let mut release = None;
    let mut touchdown = None;
    let mut previous: Option<u32> = None;
    let mut attached = false;
    let mut dropped = false;
    let mut poses = false;
    for line in log.lines() {
        match line.split_once("] arch:").map(|(_, s)| s.trim()) {
            Some("blocked") => {
                return Err(format!(
                    "Flight blocked after simulation tick {}",
                    previous.unwrap_or_default()
                ))
            }
            Some("timeout") => {
                return Err(format!(
                    "Perch timed out after simulation tick {}",
                    previous.unwrap_or_default()
                ))
            }
            Some("attached") if launch.is_some() => attached = true,
            Some("drop") if latch.is_some() => dropped = true,
            _ => {}
        }
        let Some((_, data)) = line.split_once("] camera-pose,") else {
            continue;
        };
        poses = true;
        let mut fields = data.split(',');
        let tick = fields
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .ok_or("Missing simulation tick")?;
        let mut point = [0; 3];
        for axis in &mut point {
            *axis = fields
                .next()
                .and_then(|s| s.parse::<i32>().ok())
                .and_then(|x| x.checked_mul(16))
                .ok_or("Invalid player position")?;
        }
        let state = fields
            .nth(17)
            .and_then(|s| s.parse::<u8>().ok())
            .filter(|&s| s <= 7)
            .ok_or(
                "Missing motor flags. Rebuild with the current Cortex SDK and camera-pose-log.",
            )?;
        // Circle consumes the release update before the follow-camera pass.
        // Allow that single missing pose only across the actual drop event.
        let next = previous.and_then(|p| p.checked_add(1));
        let release_gap =
            dropped && release.is_none() && next.and_then(|p| p.checked_add(1)) == Some(tick);
        if launch.is_some() && next != Some(tick) && !release_gap {
            return Err(format!("Incomplete grapple trace before tick {tick}"));
        }
        previous = Some(tick);
        if state & FLYING != 0 {
            if latch.is_some() || attached {
                return Err(format!("New flight before landing at tick {tick}"));
            }
            launch.get_or_insert((tick, point));
            continue;
        }
        let Some((start, approach)) = launch else {
            continue;
        };
        if state & HELD != 0 {
            if !attached || dropped {
                return Err(format!("Unexpected tether state at tick {tick}"));
            }
            latch.get_or_insert((tick, point));
            continue;
        }
        let Some((held, perch)) = latch else {
            return Err(format!(
                "Lost flight without latching at tick {tick} near {point:?}"
            ));
        };
        if !dropped {
            return Err(format!("Missing drop event at tick {tick}"));
        }
        let drop_tick = *release.get_or_insert(tick - u32::from(release_gap));
        if drop_tick - held < MIN_TICKS {
            return Err(format!(
                "Only {} attached ticks at {perch:?}, expected {MIN_TICKS}",
                drop_tick - held
            ));
        }
        if state != GROUND {
            if touchdown.is_some() {
                return Err(format!("Lost ground at tick {tick} near {point:?}"));
            }
            continue;
        }
        if point[0].abs_diff(target[0]) > 128
            || point[1].abs_diff(target[1]) > 32
            || point[2].abs_diff(target[2]) > 128
        {
            return Err(format!("Outside landing at tick {tick}, player {point:?}, expected {target:?} ± [128, 32, 128] editor units"));
        }
        let (landed, landing) = *touchdown.get_or_insert((tick, point));
        if tick - landed + 1 >= MIN_TICKS {
            return Ok(Crossing {
                launch: start,
                approach,
                latch: held,
                perch,
                release: drop_tick,
                touchdown: landed,
                landing,
            });
        }
    }
    Err(match (poses, launch, latch, release, touchdown) {
        (false, ..) => "No tracked poses. Rebuild with camera-pose-log.",
        (_, None, ..) => "No grapple launch. Check the approach, stance, aim and clearance.",
        (_, _, None, ..) => "Route ended in flight.",
        (_, _, _, None, _) => "Route ended on the perch before release.",
        (_, _, _, _, None) => "No grounded landing after release.",
        _ => "Route ended before 30 grounded ticks.",
    }
    .into())
}

/// Require the same release to start a charged cut and connect near touchdown.
/// Events precede the camera sample for the corresponding simulation tick.
pub fn charged_cut(log: &str, crossing: &Crossing) -> Result<u32, String> {
    let mut tick = 0;
    let mut charged = false;
    let mut cut = false;
    let mut dropped = false;
    let mut attack = false;
    let mut hit = None;
    for msg in log
        .lines()
        .filter_map(|line| line.split_once("] ").map(|v| v.1.trim()))
    {
        if let Some(pose) = msg.strip_prefix("camera-pose,") {
            let current = pose
                .split(',')
                .next()
                .and_then(|v| v.parse::<u32>().ok())
                .ok_or("Invalid camera tick")?;
            tick = current.saturating_add(1);
            continue;
        }
        if tick < crossing.latch || tick > crossing.touchdown.saturating_add(12) {
            continue;
        }
        match msg {
            "arch:charged" if tick <= crossing.release => charged = true,
            "arch:charged-strike" if charged && tick == crossing.release => cut = true,
            "arch:drop" if cut && tick == crossing.release => dropped = true,
            "player attack:start" if dropped && !attack && tick == crossing.release => {
                attack = true
            }
            "player attack:start" if attack => return Err("Another swing replaced the drop".into()),
            "exchange:heavy-hit" if attack && hit.is_some() => {
                return Err("Multiple contacts in a single-target drop".into());
            }
            "exchange:heavy-hit" if attack => hit = Some(tick),
            _ => {}
        }
    }
    hit.ok_or_else(|| "Expected a charged heavy contact from the first grapple release".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_requires_charge_release_and_contact_on_the_same_swing() {
        let trace = route(80, 40).replace("[guest] arch:drop",
            "[guest] arch:charged\n[guest] arch:charged-strike\n[guest] arch:drop\n[guest] player attack:start\n[guest] exchange:heavy-hit");
        let crossing = check(&trace, [16, 32, -48]).unwrap();
        assert_eq!(charged_cut(&trace, &crossing), Ok(crossing.release));
        for event in [
            "arch:charged\n",
            "arch:charged-strike",
            "player attack:start",
            "exchange:heavy-hit",
        ] {
            assert!(charged_cut(&trace.replace(event, ""), &crossing).is_err());
        }
        let duplicate = trace.replace(
            "exchange:heavy-hit",
            "exchange:heavy-hit\n[guest] exchange:heavy-hit",
        );
        assert!(charged_cut(&duplicate, &crossing).is_err());
    }

    fn route(hold: u32, ground: u32) -> String {
        use std::fmt::Write;
        let mut log = String::new();
        for tick in 0..(hold + ground + 3) {
            if tick == 1 {
                log.push_str("[guest] arch:attached\n");
            }
            if tick == hold + 1 {
                log.push_str("[guest] arch:drop\n");
                continue;
            }
            let state = if tick == 0 {
                4
            } else if tick <= hold {
                2
            } else if tick == hold + 2 {
                0
            } else {
                1
            };
            writeln!(
                log,
                "[guest] camera-pose,{tick},1,2,-3,{}{state},",
                "0,".repeat(17)
            )
            .unwrap();
        }
        log
    }

    #[test]
    fn requires_ground_after_flight_and_hold() {
        let p = [16, 32, -48];
        let good = route(30, 30);
        let crossing = check(&good, p).unwrap();
        assert_eq!((crossing.release, crossing.touchdown), (31, 33));
        assert!(check(&route(29, 30), p).is_err());
        assert!(check(&route(30, 29), p).is_err());
        assert!(check(&good.replace(",1,\n", ",0,\n"), p).is_err());
        assert!(check(&good, [16, 65, -48]).is_err());
        assert!(check(&good.replace("camera-pose,43,", "missing,43,"), p).is_err());
    }

    #[test]
    fn rejects_incomplete_or_failed_replays() {
        let log = route(40, 40);
        for event in ["blocked", "timeout"] {
            let broken = log.replace("arch:drop", &format!("arch:drop\n[guest] arch:{event}"));
            assert!(check(&broken, [16, 32, -48])
                .unwrap_err()
                .contains(if event == "blocked" {
                    "blocked"
                } else {
                    "timed out"
                }));
        }
        assert!(check("[guest] camera-pose,2,1,2,3,", [0; 3])
            .unwrap_err()
            .contains("motor flags"));
        assert!(check("", [0; 3]).is_err());
    }
}
