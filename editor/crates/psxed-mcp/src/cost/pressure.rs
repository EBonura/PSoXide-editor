//! Match instruction samples to the same refresh windows as the offline timeline.
use super::groups::group;
use std::{collections::BTreeMap, fmt::Write};

const GROUPS: [&str; 7] = [
    "Grid render",
    "Reflections",
    "Collision",
    "Models",
    "Pad",
    "Unmapped",
    "Other",
];
const WIDTH: usize = 100;

/// Compare two complete 100-refresh windows of a single saved Cortex run.
pub fn compare_windows(
    route: &str,
    samples: &str,
    reference: usize,
    target: usize,
) -> Result<String, String> {
    let starts = [reference, target];
    if reference == target
        || starts
            .iter()
            .any(|t| t % WIDTH != 0 || t.checked_add(WIDTH).is_none())
    {
        return Err("Choose two different window starts divisible by 100".into());
    }
    let mut rows = route.lines();
    let header = rows.next().ok_or("Empty route")?;
    let col = |name| {
        header
            .split(',')
            .position(|c| c == name)
            .ok_or_else(|| format!("Missing {name}"))
    };
    let tick = col("route_tick")?;
    let poll = col("port1_polls")?;
    let change = col("display_start_changed")?;
    let mut flips = [0usize; 2];
    let mut polls = [0usize; 2];
    let mut lengths = [0; 2];
    for (index, row) in rows.enumerate() {
        let field = |i| {
            row.split(',')
                .nth(i)
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or_else(|| format!("Invalid route at tick {index}"))
        };
        if field(tick)? != index {
            return Err(format!("Missing route tick {index}"));
        }
        for (i, &start) in starts.iter().enumerate() {
            if (start..start + WIDTH).contains(&index) {
                if index == start {
                    polls[i] = field(poll)?;
                }
                flips[i] += field(change).map(|n| usize::from(n != 0))?;
                lengths[i] += 1;
            }
        }
    }
    if lengths != [WIDTH; 2] || flips.contains(&0) {
        return Err("Both windows need 100 refreshes and at least one display change".into());
    }
    let mut functions = BTreeMap::<&str, [u64; 2]>::new();
    let mut totals = [0u64; 2];
    let mut expected = [None; 2];
    let mut lines = samples.lines();
    if lines.next() != Some("tick\tpoll\tsamples\twindow_samples\tfunction") {
        return Err("Invalid window-samples.tsv header".into());
    }
    for row in lines {
        let mut fields = row.splitn(5, '\t');
        let mut number = || {
            fields
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or("Invalid sample row")
        };
        let t = number()?;
        let Some(i) = starts.iter().position(|&start| start as u64 == t) else {
            continue;
        };
        let (p, n, total) = (number()?, number()?, number()?);
        let name = fields
            .next()
            .filter(|s| !s.is_empty())
            .ok_or("Missing symbol")?;
        if p != polls[i] as u64 || *expected[i].get_or_insert(total) != total || total == 0 {
            return Err(format!("Inconsistent profile at tick {t}"));
        }
        totals[i] = totals[i].checked_add(n).ok_or("Sample count overflow")?;
        functions.entry(name).or_default()[i] += n;
    }
    if totals.map(Some) != expected {
        return Err("Missing or incomplete samples for a selected window".into());
    }
    let mut groups = [[0u64; 2]; 7];
    for (name, counts) in &functions {
        for i in 0..2 {
            groups[group(name)][i] += counts[i];
        }
    }
    let mut report = String::new();
    for i in 0..2 {
        writeln!(
            report,
            "Tick {} (poll {})   {} flips over 100 refreshes   {} samples",
            starts[i], polls[i], flips[i], totals[i]
        )
        .unwrap();
    }
    report.push_str("Instruction samples, excluding stall time. Columns run from reference to target.\n  per refresh       per displayed frame    delta/frame\n");
    let per_frame = |n: [u64; 2]| [n[0] as f64 / flips[0] as f64, n[1] as f64 / flips[1] as f64];
    let mut show = |name: &str, n: [u64; 2]| {
        let [a, b] = per_frame(n);
        writeln!(
            report,
            "{:7.2} {:7.2}     {a:8.2} {b:8.2}     {:+8.2}   {name}",
            n[0] as f64 / 100.,
            n[1] as f64 / 100.,
            b - a
        )
        .unwrap();
    };
    for (name, counts) in GROUPS.into_iter().zip(groups) {
        show(name, counts);
    }
    show("Total", totals);
    let mut ranked: Vec<_> = functions.into_iter().collect();
    let delta = |n| {
        let [a, b] = per_frame(n);
        b - a
    };
    ranked.sort_by(|a, b| delta(b.1).total_cmp(&delta(a.1)));
    for (name, n) in ranked
        .into_iter()
        .take(12)
        .take_while(|(_, n)| delta(*n) > 0.)
    {
        show(name, n);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLES: &str = "tick\tpoll\tsamples\twindow_samples\tfunction\n0\t3\t100\t100\tpsx_pad::poll\n100\t103\t100\t300\tpsx_pad::poll\n100\t103\t200\t300\tpsx_grid::render::emit\n";
    fn route() -> String {
        let mut log = String::from("port1_polls,display_start_changed,route_tick\n");
        for t in 0..200 {
            let period = if t < 100 { 2 } else { 4 };
            writeln!(log, "{},{},{}", t + 3, usize::from(t % period == 0), t).unwrap();
        }
        log
    }

    #[test]
    fn fixed_poll_work_doubles_per_frame_when_flips_halve() {
        let text = compare_windows(&route(), SAMPLES, 0, 100).unwrap();
        let pad = text.lines().find(|s| s.ends_with("   Pad")).unwrap();
        assert_eq!(
            pad.split_whitespace().collect::<Vec<_>>(),
            ["1.00", "1.00", "2.00", "4.00", "+2.00", "Pad"]
        );
        assert!(text.find("psx_grid::render").unwrap() < text.find("psx_pad::poll").unwrap());
        let back = compare_windows(&route(), SAMPLES, 100, 0).unwrap();
        assert!(back.contains("-8.00   Grid render"));
    }

    #[test]
    fn rejects_partial_or_misaligned_profiles() {
        let r = route();
        for (a, b) in [(0, 0), (1, 100), (100, 200), (0, usize::MAX)] {
            assert!(compare_windows(&r, SAMPLES, a, b).is_err());
        }
        for s in [
            SAMPLES.replace("103", "104"),
            SAMPLES.replace("200", "199"),
            SAMPLES.replace("300", "0"),
        ] {
            assert!(compare_windows(&r, &s, 0, 100).is_err());
        }
        assert!(compare_windows(&r.replace(",182\n", ",181\n"), SAMPLES, 0, 100).is_err());
        assert!(compare_windows(&r.replace(",1,", ",0,"), SAMPLES, 0, 100).is_err());
    }
}
