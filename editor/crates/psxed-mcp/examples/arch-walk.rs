//! Replay the Arch foot walk against a prepared disc. See docs/cortex/arch-walk.md.
//! Usage: arch-walk <frontend> <disc.cue> <new-output-directory> [--pickup]
use psxed_mcp::{cost, play, route, shot, track};
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let frontend = args.next().ok_or("missing frontend")?;
    let cue = args.next().ok_or("missing disc cue")?;
    let out = args.next().ok_or("missing new output directory")?;
    fs::create_dir(&out)?;
    let tape = out.join("walk.csv");
    let pickup = args.next().is_some_and(|v| v.as_os_str() == "--pickup");
    // Separate interaction test on the station disc. Keep the baseline
    // walk identical between projects and independent of the pickup UI.
    let tape_data = if pickup {
        let press = route::Leg {
            polls: 5,
            buttons: Some(vec!["cross".into()]),
            ..Default::default()
        };
        let wait = route::Leg {
            polls: 45,
            ..Default::default()
        };
        route::build(
            450,
            &[
                route::Leg {
                    polls: 112,
                    dir: Some("forward".into()),
                    ..Default::default()
                },
                route::Leg {
                    polls: 8,
                    ..Default::default()
                },
                press.clone(),
                wait.clone(),
                press.clone(),
                wait.clone(),
                press,
                wait,
                route::Leg {
                    polls: 30,
                    ..Default::default()
                },
            ],
        )?
    } else {
        route::build(
            450,
            &[route::Leg {
                polls: 300,
                dir: Some("forward".to_owned()),
                ..Default::default()
            }],
        )?
    };
    fs::write(&tape, tape_data.csv)?;
    let result = play::run_route(&frontend, &cue, &out, &tape, tape_data.polls, 15, true)?;
    fs::write(out.join("guest.log"), &result.log)?;
    if result.report.port1_polls < u64::from(tape_data.polls) {
        return Err(format!("short replay: {} polls", result.report.port1_polls).into());
    }
    let start = u64::from(tape_data.start);
    let marks = if pickup {
        [0, 120, 150, 200, 255]
    } else {
        [0, 60, 120, 180, 240]
    };
    let samples = track::parse(&result.log, &result.route_csv);
    // Use presentation cadence on every build so comparisons have the same basis.
    let mut report = cost::route_summary(&cost::Table::parse(&result.route_csv)?, start)?
        .replace(" (no guest telemetry in this disc)", "");
    report.push_str("The first interval starts at the measurement boundary and can be partial.\n");
    if !samples.is_empty() {
        report.push_str(&track::describe(&samples, start, &marks));
    }
    for offset in marks {
        let (tick, ppm) = play::frame_near_poll(&result.route_csv, &result.frames, start + offset)
            .ok_or("no captured frame")?;
        fs::write(
            out.join(format!("tick-{tick}.png")),
            shot::png_from_ppm(&fs::read(ppm)?)?,
        )?;
        report.push_str(&format!(
            "Poll {} nearest capture tick {tick}\n",
            start + offset
        ));
    }
    fs::write(
        out.join("final.png"),
        shot::png_from_ppm(&fs::read(&result.final_ppm)?)?,
    )?;
    fs::write(out.join("summary.txt"), &report)?;
    print!("{report}");
    Ok(())
}
