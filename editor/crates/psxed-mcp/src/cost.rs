//! Per-frame cost of a headless run, from the emulator's own logs.
//!
//! Two sources, in order of preference:
//!
//! * the guest telemetry CSV (`--profile-log`), which exists only when the
//!   disc was built with the `emulator-telemetry` feature. It carries cycles
//!   per render and per update task, so frames over the 30 fps work budget can
//!   be counted exactly;
//! * the emulator-owned route log (`--route-log`), which works for any disc
//!   and sees only when the display flips. That gives frame cadence in
//!   vblanks, not cycles spent.
//!
//! The budget figure is two vblanks, the 30 fps work budget the rest of the
//! project measures against (`psoxide-perf cortex-30fps-report`).

use std::fmt::Write as _;
mod groups;
mod pressure;
pub use pressure::compare_windows;

/// Cycles in two vblanks, the work budget of one 30 fps frame.
pub const TWO_VBLANK_CYCLES: i64 = 1_128_960;
/// Cycles in one vblank, the time a 60 Hz simulation tick has to finish in.
pub const ONE_VBLANK_CYCLES: i64 = TWO_VBLANK_CYCLES / 2;
const NTSC_HZ: f64 = 60.0;

/// A CSV parsed to named integer columns. Timing columns are mandatory
/// on every row when present in the header.
pub struct Table {
    header: Vec<String>,
    rows: Vec<Vec<i64>>,
}

impl Table {
    /// Parse `text`. Non-numeric cells outside cadence fields read as zero
    /// because both logs carry text columns the cost maths never touches.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        let header: Vec<String> = lines
            .next()
            .ok_or("the log is empty")?
            .split(',')
            .map(|c| c.trim().to_string())
            .collect();
        let timing = ["port1_polls", "display_start_changed", "bus_cycle_delta"]
            .map(|name| header.iter().position(|h| h == name));
        let rows = lines
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
            .map(|(i, l)| {
                let fields = l
                    .split(',')
                    .map(|c| c.trim().parse::<i64>())
                    .collect::<Vec<_>>();
                for &column in timing.iter().flatten() {
                    if !matches!(fields.get(column), Some(Ok(_))) {
                        return Err(format!("Invalid {} on CSV line {}", header[column], i + 2));
                    }
                }
                Ok(fields.into_iter().map(|v| v.unwrap_or(0)).collect())
            })
            .collect::<Result<_, String>>()?;
        Ok(Self { header, rows })
    }

    fn col(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }

    fn get(&self, row: usize, col: usize) -> i64 {
        self.rows[row].get(col).copied().unwrap_or(0)
    }

    /// Number of data rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether there are no data rows.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Linear-interpolated percentile of integer samples.
pub fn percentile(values: &[i64], fraction: f64) -> i64 {
    if values.is_empty() {
        return 0;
    }
    let mut ordered = values.to_vec();
    ordered.sort_unstable();
    let position = (ordered.len() - 1) as f64 * fraction;
    let lower = position as usize;
    let upper = (lower + 1).min(ordered.len() - 1);
    let weight = position - lower as f64;
    (ordered[lower] as f64 + (ordered[upper] - ordered[lower]) as f64 * weight).round() as i64
}

fn mean(values: &[i64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<i64>() as f64 / values.len() as f64
    }
}

fn thousands(value: i64) -> String {
    let digits = value.abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn stats(label: &str, values: &[i64]) -> String {
    format!(
        "{label}: mean {}, p90 {}, max {}",
        thousands(mean(values).round() as i64),
        thousands(percentile(values, 0.90)),
        thousands(values.iter().copied().max().unwrap_or(0))
    )
}

/// The bus cycle at which port 1 had completed `poll` polls.
fn cycle_at_poll(route: &Table, poll: u64) -> i64 {
    let (Some(cycles), Some(polls)) = (route.col("bus_cycles"), route.col("port1_polls")) else {
        return 0;
    };
    (0..route.len())
        .find(|&r| route.get(r, polls) as u64 >= poll)
        .map_or(0, |r| route.get(r, cycles))
}

/// Cadence from the route log over the polls `from_poll..`.
pub fn route_summary(route: &Table, from_poll: u64) -> Result<String, String> {
    route_window(route, from_poll, None)
}

/// Use display changes for frame counts and the emulated bus for elapsed time.
/// Intervals are complete only when both flips fall inside the poll window.
pub fn route_window(
    route: &Table,
    from_poll: u64,
    end_poll: Option<u64>,
) -> Result<String, String> {
    measure_window(route, from_poll, end_poll).map(|m| m.report)
}

struct Measurement {
    bounds: (u64, u64),
    fps: f64,
    report: String,
}

/// Compare a complete poll interval. Validate the input recording before
/// reporting deltas, since paths with different combat give misleading gains.
pub fn compare_cadence(
    before: (&Table, &[u8]),
    after: (&Table, &[u8]),
    first: u64,
    end: u64,
) -> Result<String, String> {
    if before.1.is_empty() || before.1 != after.1 {
        return Err("Expected identical nonempty tape.csv files for both runs".into());
    }
    let a = measure_window(before.0, first, Some(end))?;
    let b = measure_window(after.0, first, Some(end))?;
    if a.bounds != (first, end - 1) || a.bounds != b.bounds {
        return Err(format!(
            "Both runs must cover polls {first} through {}. Recorded {:?} and {:?}.",
            end - 1,
            a.bounds,
            b.bounds
        ));
    }
    Ok(format!(
        "Candidate change {:+.3} FPS at emulated bus time. Matching input tapes.\nReference\n{}Candidate\n{}",
        b.fps-a.fps,a.report,b.report
    ))
}

fn measure_window(
    route: &Table,
    from_poll: u64,
    end_poll: Option<u64>,
) -> Result<Measurement, String> {
    if end_poll.is_some_and(|end| end <= from_poll) {
        return Err("Expected first_poll < end_poll".into());
    }
    let (Some(polls), Some(flip), Some(delta)) = (
        route.col("port1_polls"),
        route.col("display_start_changed"),
        route.col("bus_cycle_delta"),
    ) else {
        return Err("Missing route cadence columns".into());
    };
    let mut periods_cycles = Vec::new();
    let mut periods_ticks = Vec::new();
    let mut ticks = 0i64;
    let mut cycles = 0i64;
    let mut last_flip = None;
    let mut previous_poll = 0;
    let mut first_seen = None;
    let mut last_seen = 0;
    let mut worst = (0, 0, 0, 0usize);
    let route_tick = route.col("route_tick");
    for r in 0..route.len() {
        let poll = u64::try_from(route.get(r, polls)).map_err(|_| "Negative poll")?;
        let elapsed = route.get(r, delta);
        let changed = route.get(r, flip);
        if poll < previous_poll || !matches!(changed, 0 | 1) || elapsed <= 0 {
            // The emulator records the initial display before the first refresh.
            if r == 0 && elapsed == 0 && changed == 0 {
                continue;
            }
            return Err(format!("Invalid route timing on CSV line {}", r + 2));
        }
        previous_poll = poll;
        if poll < from_poll || end_poll.is_some_and(|end| poll >= end) {
            continue;
        }
        first_seen.get_or_insert(poll);
        last_seen = poll;
        cycles = cycles
            .checked_add(elapsed)
            .ok_or("Route duration overflow")?;
        ticks += 1;
        if changed != 0 {
            if let Some((t, c, p, row)) = last_flip {
                periods_ticks.push(ticks - t);
                periods_cycles.push(cycles - c);
                if ticks - t > worst.0 {
                    worst = (ticks - t, p, poll, row);
                }
            }
            last_flip = Some((ticks, cycles, poll, r));
        }
    }
    let first_seen = first_seen.ok_or("No refreshes in the requested poll window")?;
    if ticks < 2 {
        return Err("The route window is too short to measure".into());
    }
    let flips = periods_ticks.len() + usize::from(last_flip.is_some());
    let fps = 33_868_800.0 * flips as f64 / cycles as f64;
    let finish = |report| Measurement {
        bounds: (first_seen, last_seen),
        fps,
        report,
    };
    let mut out = format!(
        "Recorded polls {first_seen} through {last_seen}. {flips} presented frames over {ticks} vblanks, {fps:.2} FPS at emulated bus time.\n"
    );
    if periods_ticks.is_empty() {
        out.push_str("No complete presentation intervals.\n");
        return Ok(finish(out));
    }
    let count = |lo: i64, hi: i64| {
        periods_ticks
            .iter()
            .filter(|&&t| t >= lo && t <= hi)
            .count()
    };
    let _ = writeln!(out, "Complete intervals by duration (vblanks)\n1 vblank {}, 2 vblanks {}, 3 vblanks {}, 4 or more {}",
        count(1,1), count(2,2), count(3,3), count(4,i64::MAX));
    let _ = writeln!(
        out,
        "{}",
        stats("presentation period cycles", &periods_cycles)
    );
    let _ = writeln!(out, "Intervals slower than 30 fps (more than 2 vblanks): {} of {}. Longest gap {} vblanks between polls {} and {}.",
        count(3, i64::MAX), periods_ticks.len(), worst.0, worst.1, worst.2);
    if let Some(col) = route_tick {
        let start = route.get(worst.3, col);
        let end = route.get(worst.3 + worst.0 as usize, col);
        if start < 0
            || (1..=worst.0).any(|offset| {
                start.checked_add(offset) != Some(route.get(worst.3 + offset as usize, col))
            })
        {
            return Err("Discontinuous route ticks in the longest gap".into());
        }
        let _ = writeln!(out, "Display flips at route ticks {start} and {end}.");
        if worst.2 > worst.1 {
            let _ = writeln!(out, "Profile the lead-up with CORTEX_CYCLES_FROM={start} CORTEX_CYCLES_STOP={}. Poll stops can precede the ending flip.", worst.2);
        }
    }
    Ok(finish(out))
}

/// Fixed simulation ticks that took longer than one vblank, over `rows`: the
/// `fixed_update_task` column when the guest recorded the task, else the
/// `update` stage (the scene's update, which is nearly all of a tick).
///
/// The playtest scheduler has no cap on the fixed ticks it runs before a
/// visual frame (`max_fixed_ticks_before_visual: 0`): a tick that outgrows a
/// vblank leaves the simulation permanently behind real time, so it runs back
/// to back and no frame is ever rendered. That is a total stall with a picture
/// frozen on screen, and this line is what names it. `None` when the log has
/// no such column.
fn tick_overruns(profile: &Table, rows: &[usize]) -> Option<String> {
    let ticks_of = |name: &str| -> Vec<i64> {
        profile.col(name).map_or_else(Vec::new, |c| {
            rows.iter()
                .map(|&r| profile.get(r, c))
                .filter(|&v| v > 0)
                .collect()
        })
    };
    let mut ticks = ticks_of("fixed_update_task");
    if ticks.is_empty() {
        ticks = ticks_of("update");
    }
    if ticks.is_empty() {
        return None;
    }
    let over = ticks.iter().filter(|&&c| c > ONE_VBLANK_CYCLES).count();
    let mut out = format!(
        "sim ticks over one vblank ({} cycles): {over} of {}, {}\n",
        thousands(ONE_VBLANK_CYCLES),
        ticks.len(),
        stats("tick cycles", &ticks)
    );
    if over * 2 > ticks.len() {
        let _ = writeln!(
            out,
            "the simulation cannot keep up with real time: ticks run back to back and starve rendering (the scheduler has no fixed-tick cap)"
        );
    }
    Some(out)
}

/// Cost from the guest telemetry CSV over the rows after `from_cycle`.
pub fn profile_summary(profile: &Table, from_cycle: i64) -> Result<String, String> {
    let (Some(start), Some(visual), Some(render), Some(update)) = (
        profile.col("start_bus_cycles"),
        profile.col("visual_frames"),
        profile.col("render"),
        profile.col("update"),
    ) else {
        return Err(
            "the profile log lacks start_bus_cycles, visual_frames, render or update columns"
                .to_string(),
        );
    };
    let world = profile.col("room");
    let rows: Vec<usize> = (0..profile.len())
        .filter(|&r| profile.get(r, start) >= from_cycle)
        .collect();
    if rows.is_empty() {
        return Err("no telemetry rows after the route started".to_string());
    }
    let visuals: Vec<usize> = rows
        .iter()
        .copied()
        .filter(|&r| profile.get(r, visual) > 0)
        .collect();
    if visuals.is_empty() {
        // The telemetry is there and says nothing was presented: that is the
        // finding (a stalled game), not a reason to fall back to the cadence
        // log, which cannot see why.
        let mut out = format!(
            "frame cost from guest telemetry: 0 presented frames over {} guest frames = 0.0 fps\n",
            rows.len()
        );
        out.push_str(&tick_overruns(profile, &rows).unwrap_or_default());
        return Ok(out);
    }
    let renders: Vec<i64> = visuals.iter().map(|&r| profile.get(r, render)).collect();
    let worlds: Option<Vec<i64>> =
        world.map(|c| visuals.iter().map(|&r| profile.get(r, c)).collect());
    // One presented frame's work: its render plus every update since the
    // previous presented frame.
    let mut work = Vec::new();
    let mut pending = 0i64;
    for &r in &rows {
        pending += profile.get(r, update);
        if profile.get(r, visual) > 0 {
            work.push(profile.get(r, render) + pending);
            pending = 0;
        }
    }
    let presented: i64 = visuals.iter().map(|&r| profile.get(r, visual)).sum();
    let over = work.iter().filter(|&&w| w > TWO_VBLANK_CYCLES).count();
    let mut out = format!(
        "frame cost from guest telemetry: {presented} presented frames over {} guest frames = {:.1} fps\n",
        rows.len(),
        NTSC_HZ * presented as f64 / rows.len() as f64
    );
    let _ = writeln!(
        out,
        "{}",
        stats("render cycles per presented frame", &renders)
    );
    if let Some(worlds) = &worlds {
        let _ = writeln!(out, "{}", stats("world (room draw) cycles", worlds));
    }
    let _ = writeln!(
        out,
        "{}",
        stats("frame work (render + updates) cycles", &work)
    );
    let _ = writeln!(
        out,
        "frames over {} cycles (the 30 fps work budget, two vblanks): {over} of {}",
        thousands(TWO_VBLANK_CYCLES),
        work.len()
    );
    out.push_str(&tick_overruns(profile, &rows).unwrap_or_default());
    Ok(out)
}

/// The cost block for a run: telemetry when the disc had it, else cadence.
pub fn summarize(
    route_csv: &str,
    profile_csv: Option<&str>,
    from_poll: u64,
) -> Result<String, String> {
    let route = Table::parse(route_csv)?;
    if let Some(text) = profile_csv {
        if let Ok(profile) = Table::parse(text) {
            if profile.len() > 30 {
                let from = cycle_at_poll(&route, from_poll);
                if let Ok(summary) = profile_summary(&profile, from) {
                    return Ok(summary);
                }
            }
        }
    }
    route_summary(&route, from_poll)
}

const CPU_HEADER: &str = "route_tick,tape_frame,cpu_tick,bus_cycles,issue_cycles,ram_load_stall_cycles,stack_ram_load_stall_cycles,ram_store_stall_cycles,mmio_stall_cycles,icache_refill_stall_cycles,uncached_fetch_stall_cycles,gte_busy_stall_cycles,muldiv_interlock_stall_cycles,other_stall_cycles,profiled_cpu_cycles";
/// Measure complete display intervals only, excluding warmup and partial frames.
pub fn cpu_summary(route: &str, cycles: &str, start: u64) -> Result<String, String> {
    let trace = Table::parse(route)?;
    let idx = |name: &str| {
        trace
            .col(name)
            .ok_or_else(|| format!("missing route column {name}"))
    };
    let polls = idx("port1_polls")?;
    let flip = idx("display_start_changed")?;
    let clock = idx("bus_cycles")?;
    let tick = idx("route_tick")?;
    let mut lines = cycles.lines();
    if lines.next() != Some(CPU_HEADER) {
        return Err("unsupported CPU profile columns".into());
    }
    let flips: Vec<_> = (0..trace.rows.len())
        .filter(|&i| trace.get(i, polls) >= start as i64 && trace.get(i, flip) == 1)
        .collect();
    if flips.len() < 2 {
        return Ok("CPU budget unavailable with fewer than two display changes\n".into());
    }
    let first = flips[0];
    let last = flips[flips.len() - 1];
    let frames = flips.len() - 1;
    let mut sum = [0u64; 11];
    for i in 0..trace.rows.len() {
        let line = lines.next().ok_or("truncated CPU profile")?;
        let bad = || format!("invalid CPU counters at route row {i}");
        let row = line
            .split(',')
            .map(str::parse::<u64>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| bad())?;
        if row.len() != 15
            || row[0] != trace.get(i, tick) as u64
            || row[3] != trace.get(i, clock) as u64
        {
            return Err(bad());
        }
        if i <= first || i > last {
            continue;
        }
        let v = &row[4..];
        if v[2] > v[1] || v[..10].iter().sum::<u64>() - v[2] != v[10] {
            return Err(bad());
        }
        for (s, n) in sum.iter_mut().zip(v) {
            *s += n;
        }
    }
    if lines.next().is_some() {
        return Err("CPU profile exceeds route length".into());
    }
    let elapsed = trace.get(last, clock) - trace.get(first, clock);
    if elapsed <= 0 || sum[10] != elapsed as u64 {
        return Err("CPU profile disagrees with elapsed bus cycles".into());
    }
    let mean = elapsed as f64 / frames as f64;
    let pct = |n: u64| 100.0 * n as f64 / elapsed as f64;
    Ok(format!("CPU budget over {frames} display intervals, {mean:.0} cycles/frame ({:.1}% of 30 FPS budget). Issue {:.1}%, RAM loads {:.1}%, stack loads {:.1}%, stores {:.1}%, MMIO {:.1}%, I-cache {:.1}%, uncached {:.1}%, GTE {:.1}%, mul/div {:.1}%, other {:.1}%\n",100.*mean/TWO_VBLANK_CYCLES as f64,pct(sum[0]),pct(sum[1]-sum[2]),pct(sum[2]),pct(sum[3]),pct(sum[4]),pct(sum[5]),pct(sum[6]),pct(sum[7]),pct(sum[8]),pct(sum[9])))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_interval_excludes_edges_and_splits_stack_loads() {
        let route="route_tick,bus_cycles,port1_polls,display_start_changed\n0,0,0,1\n1,8,1,1\n2,18,2,1\n3,22,3,0";
        let csv=format!("{CPU_HEADER}\n0,0,0,0,0,0,0,0,0,0,0,0,0,0,0\n1,1,8,8,8,0,0,0,0,0,0,0,0,0,8\n2,2,18,18,6,4,1,0,0,0,0,0,0,0,10\n3,3,22,22,4,0,0,0,0,0,0,0,0,0,4");
        let report = cpu_summary(route, &csv, 1).unwrap();
        assert!(report.contains("10 cycles/frame"));
        assert!(report.contains("RAM loads 30.0%, stack loads 10.0%"));
        assert!(cpu_summary(route, &csv.replace("6,4,1", "6,4,5"), 1).is_err());
        assert!(cpu_summary(route, &csv.replace("18,18", "18,19"), 1).is_err());
        assert!(cpu_summary(route, &csv, 2).unwrap().contains("unavailable"));
    }

    #[test]
    fn percentiles_interpolate_and_thousands_group() {
        assert_eq!(percentile(&[10, 20, 30, 40, 50], 0.5), 30);
        assert_eq!(percentile(&[10, 20], 0.9), 19);
        assert_eq!(percentile(&[], 0.9), 0);
        assert_eq!(thousands(1_128_960), "1,128,960");
        assert_eq!(thousands(12), "12");
    }

    #[test]
    fn cadence_locates_a_stall_on_the_refresh_clock() {
        let csv = "route_tick,port1_polls,bus_cycle_delta,display_start_changed\n2106,1947,571236,1\n2107,1949,571236,1\n2108,1951,571236,0\n2109,1951,571236,0\n2110,1951,571236,0\n2111,1952,571236,0\n2112,1954,571236,1\n";
        let report = route_window(&Table::parse(csv).unwrap(), 1949, None).unwrap();
        assert!(report.contains("route ticks 2107 and 2112"));
        assert!(report.contains("CORTEX_CYCLES_FROM=2107 CORTEX_CYCLES_STOP=1954"));
        let bad = Table::parse(&csv.replace("2112,", "2113,")).unwrap();
        assert!(route_window(&bad, 1949, None).is_err());
    }

    #[test]
    fn cadence_uses_bus_time_and_exact_poll_boundaries() {
        let csv = "port1_polls,bus_cycle_delta,display_start_changed\n0,0,0\n9,571236,1\n10,571236,0\n10,571236,1\n11,571236,0\n12,571236,1\n13,571236,1\n";
        let route = Table::parse(csv).unwrap();
        assert!(Table::parse(&csv.replace("12,571236,1", "12,571236,")).is_err());
        let text = route_window(&route, 10, Some(13)).unwrap();
        assert!(
            text.contains("2 presented frames over 4 vblanks, 29.65 FPS"),
            "{text}"
        );
        assert!(text.contains("0 of 1. Longest gap 2 vblanks between polls 10 and 12"));
        assert!(route_window(&route, 10, Some(11))
            .unwrap()
            .contains("No complete"));
        assert!(route_window(&route, 10, Some(10)).is_err());
        assert!(route_window(&route, 99, None).is_err());
        for bad in ["12,0,1", "8,571236,1", "12,571236,2"] {
            let route = Table::parse(&csv.replace("12,571236,1", bad)).unwrap();
            assert!(route_window(&route, 10, None).is_err());
        }
    }

    #[test]
    fn cadence_comparison_requires_same_tape_and_complete_poll_bounds() {
        let csv = "port1_polls,bus_cycle_delta,display_start_changed\n1,564480,1\n2,564480,0\n3,564480,0\n4,564480,1\n";
        let a = Table::parse(csv).unwrap();
        let b = Table::parse(&csv.replace("3,564480,0", "3,564480,1")).unwrap();
        let run = |tape: &[u8], start, end| compare_cadence((&a, b"A"), (&b, tape), start, end);
        assert!(run(b"A", 1, 5).unwrap().contains("+15.000 FPS"));
        assert!(run(b"B", 1, 5).is_err());
        assert!(run(b"A", 0, 5).is_err());
        assert!(run(b"A", 1, 6).is_err());
        assert!(run(b"A", 0, 0).is_err());
    }

    #[test]
    fn cadence_counts_flips_and_slow_frames() {
        // Only the gaps between flips at ticks 2, 4 and 7 are complete.
        let mut csv = String::from(
            "route_tick,bus_cycles,bus_cycle_delta,display_start_changed,port1_polls\n",
        );
        let flips = [0, 0, 1, 0, 1, 0, 0, 1];
        let mut cycles = 0;
        for (tick, flip) in flips.iter().enumerate() {
            cycles += 571_000;
            csv.push_str(&format!("{tick},{cycles},571000,{flip},{}\n", tick + 10));
        }
        let text = summarize(&csv, None, 10).unwrap();
        assert!(text.contains("3 presented frames over 8 vblanks"), "{text}");
        assert!(text.contains("2 vblanks 1, 3 vblanks 1"), "{text}");
        assert!(
            text.contains("slower than 30 fps (more than 2 vblanks): 1 of 2"),
            "{text}"
        );
    }

    #[test]
    fn telemetry_counts_frames_over_the_work_budget() {
        let mut csv =
            String::from("guest_frame,start_bus_cycles,visual_frames,render,update,room\n");
        for i in 0..40 {
            let render = if i == 20 { 1_300_000 } else { 400_000 };
            csv.push_str(&format!(
                "{i},{},1,{render},50000,{}\n",
                i * 600_000,
                render / 2
            ));
        }
        let route =
            "route_tick,bus_cycles,bus_cycle_delta,display_start_changed,port1_polls\n0,0,0,0,0\n";
        let text = summarize(route, Some(&csv), 0).unwrap();
        assert!(text.contains("40 presented frames"), "{text}");
        assert!(text.contains("1 of 40"), "{text}");
        assert!(text.contains("max 1,300,000"), "{text}");
    }

    fn ticks_csv(visual: i64, task: i64) -> String {
        let mut csv = String::from(
            "guest_frame,start_bus_cycles,fixed_update_task,visual_frames,render,update,room\n",
        );
        for i in 0..40 {
            csv.push_str(&format!(
                "{i},{},{task},{visual},400000,{task},0\n",
                i * 600_000
            ));
        }
        csv
    }

    const NO_ROUTE: &str =
        "route_tick,bus_cycles,bus_cycle_delta,display_start_changed,port1_polls\n0,0,0,0,0\n";

    #[test]
    fn ticks_longer_than_a_vblank_are_counted() {
        let text = summarize(NO_ROUTE, Some(&ticks_csv(1, 700_000)), 0).unwrap();
        assert!(
            text.contains("sim ticks over one vblank (564,480 cycles): 40 of 40"),
            "{text}"
        );
        assert!(text.contains("max 700,000"), "{text}");
        assert!(text.contains("cannot keep up with real time"), "{text}");
        let text = summarize(NO_ROUTE, Some(&ticks_csv(1, 120_000)), 0).unwrap();
        assert!(
            text.contains("over one vblank (564,480 cycles): 0 of 40"),
            "{text}"
        );
        assert!(!text.contains("cannot keep up"), "{text}");
    }

    #[test]
    fn the_update_stage_stands_in_when_the_task_is_not_recorded() {
        // The playtest disc leaves `fixed_update_task` at zero.
        let mut csv = String::from(
            "guest_frame,start_bus_cycles,fixed_update_task,visual_frames,render,update,room\n",
        );
        for i in 0..40 {
            let update = if i % 10 == 0 { 900_000 } else { 100_000 };
            csv.push_str(&format!("{i},{},0,1,400000,{update},0\n", i * 600_000));
        }
        let text = summarize(NO_ROUTE, Some(&csv), 0).unwrap();
        assert!(text.contains("(564,480 cycles): 4 of 40"), "{text}");
        assert!(!text.contains("cannot keep up"), "{text}");
    }

    #[test]
    fn a_stalled_run_reports_its_ticks_instead_of_a_cadence() {
        // Telemetry is present, the game ran, nothing was presented: the old
        // summary fell back to the route log and never said why.
        let text = summarize(NO_ROUTE, Some(&ticks_csv(0, 700_000)), 0).unwrap();
        assert!(
            text.contains("0 presented frames over 40 guest frames"),
            "{text}"
        );
        assert!(text.contains("40 of 40"), "{text}");
        assert!(!text.contains("no guest telemetry"), "{text}");
    }
}
