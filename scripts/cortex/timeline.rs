//! Offline route viewer. Capture and PC samples share the emulator tick axis.
use std::{collections::BTreeMap, fmt::Write, fs};

#[derive(Default)]
pub(super) struct Timeline(BTreeMap<usize, Window>);

#[derive(Default)]
struct Window {
    poll: Option<usize>,
    cycles: u64,
    flips: Vec<[usize; 2]>,
    samples: [u64; 7],
    functions: BTreeMap<String, (usize, u64)>,
}

impl Window {
    fn ranked(&self) -> Vec<(&str, usize, u64)> {
        let mut rows: Vec<_> = self
            .functions
            .iter()
            .map(|(symbol, &(group, n))| (symbol.as_str(), group, n))
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.2));
        rows
    }
}

// Encode linker symbols for an inline script, including generic arguments.
pub(super) fn js_symbol(name: &str) -> String {
    let mut out = String::from("\"");
    for c in name.chars() {
        match c {
            '<' | '"' | '\\' | '\u{2028}' | '\u{2029}' | '\0'..='\x1f' => {
                write!(out, "\\u{:04x}", c as u32).unwrap()
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

impl Timeline {
    pub fn record(&mut self, tick: usize, poll: usize, flip: usize, cycles: u64) {
        let item = self.0.entry(tick / 100 * 100).or_default();
        item.poll.get_or_insert(poll);
        item.cycles += cycles;
        if flip != 0 {
            item.flips.push([tick, poll]);
        }
    }
    pub fn sample(&mut self, tick: usize, name: &str, n: u64) {
        let index = group(name);
        let window = self.0.get_mut(&tick).expect("sample outside replay");
        window.samples[index] += n;
        if let Some((_, count)) = window.functions.get_mut(name) {
            *count += n;
        } else {
            window.functions.insert(name.to_owned(), (index, n));
        }
    }
    pub fn write(&self, start: usize, end: usize) {
        let late = longest_late(
            self.0
                .range(start..end)
                .flat_map(|(_, w)| w.flips.iter().copied()),
        );
        let mut data = String::new();
        let mut table = String::from("tick\tpoll\tsamples\twindow_samples\tfunction\n");
        // Sparse captures still need the full instruction profile.
        for (&tick, w) in self.0.range(start..end) {
            let total = w.samples.iter().sum::<u64>();
            for (symbol, _, count) in w.ranked() {
                writeln!(
                    table,
                    "{tick}\t{}\t{count}\t{total}\t{symbol}",
                    w.poll.unwrap()
                )
                .unwrap();
            }
        }
        fs::write("window-samples.tsv", table).unwrap();
        for tick in (start..end).step_by(100) {
            let w = &self.0[&tick];
            assert!(w.cycles > 0 && w.samples.iter().sum::<u64>() > 0);
            let fps = w.flips.len() as f64 * 33_868_800. / w.cycles as f64;
            let shot = (tick + 65) / 30 * 30;
            let Ok(ppm) = fs::read(format!("frames/tick-{shot:06}.ppm")) else {
                eprintln!("Timeline skipped because capture {shot} is unavailable");
                return;
            };
            let Some(raw) = ppm.strip_prefix(b"P6\n320 240\n255\n") else {
                eprintln!("Timeline skipped for non-320x240 capture");
                return;
            };
            assert_eq!(raw.len(), 320 * 240 * 3);
            write!(
                data,
                "[{tick},{},{fps:.2},{shot},{:?},'",
                w.poll.unwrap(),
                w.samples
            )
            .unwrap();
            for &byte in raw {
                write!(data, "{byte:02x}").unwrap();
            }
            write!(data, "',{:?},[", w.flips).unwrap();
            for (symbol, group, count) in w.ranked() {
                write!(data, "[{group},{count},{}],", js_symbol(symbol)).unwrap();
            }
            data.push_str("]],\n");
        }
        fs::write(
            "timeline.html",
            include_str!("timeline.html")
                .replace("__LATE__", &format!("{late:?}"))
                .replace("__DATA__", &data),
        )
        .unwrap();
    }
}

// Count only complete frame intervals in the displayed range. A late run
// spans successive misses and can cross any number of 100-tick windows.
// Return start/end ticks, start/end controller polls and interval count.
fn longest_late(flips: impl Iterator<Item = [usize; 2]>) -> [usize; 5] {
    let mut best = [0; 5];
    let mut first = [0; 2];
    let mut previous = None;
    let mut count = 0;
    for now in flips {
        if let Some([tick, poll]) = previous.replace(now) {
            if now[0] - tick > 2 {
                if count == 0 {
                    first = [tick, poll];
                }
                count += 1;
                if now[0] - first[0] > best[1] - best[0] {
                    best = [first[0], now[0], first[1], now[1], count];
                }
            } else {
                count = 0;
            }
        }
    }
    if best[4] > 0 {
        println!("Longest continuous run over two VBlanks in plotted windows spans ticks {}..{}, polls {}..{}, {} late intervals ({} VBlanks)", best[0], best[1], best[2], best[3], best[4], best[1] - best[0]);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranks_per_window_and_combines_addresses_in_one_function() {
        let mut t = Timeline::default();
        t.record(99, 2, 1, 1);
        t.record(100, 3, 1, 1);
        t.sample(0, "psx_grid::render::select", 4);
        t.sample(0, "facet_reflection", 5);
        t.sample(0, "psx_grid::render::select", 2);
        t.sample(100, "facet_reflection", 1);
        assert_eq!(
            t.0[&0].ranked(),
            [
                ("psx_grid::render::select", 0, 6),
                ("facet_reflection", 1, 5)
            ]
        );
        assert_eq!(t.0[&100].ranked(), [("facet_reflection", 1, 1)]);
        assert_eq!(js_symbol("</script>\""), r#""\u003c/script>\u0022""#);
    }
    #[test]
    fn streak_continues_across_windows_and_stops_at_target() {
        let ticks = [93, 95, 99, 102, 108, 110, 116, 122];
        assert_eq!(
            longest_late(ticks.into_iter().map(|t| [t, t + 9])),
            [95, 108, 104, 117, 3]
        );
    }

    #[test]
    fn late_run_uses_elapsed_time_and_includes_last_frame() {
        let ticks = [2, 5, 8, 11, 13, 19, 25];
        assert_eq!(
            longest_late(ticks.into_iter().map(|t| [t, t])),
            [13, 25, 13, 25, 2]
        );
        assert_eq!(longest_late([[1, 1], [3, 2], [4, 3]].into_iter()), [0; 5]);
        assert_eq!(longest_late(std::iter::empty()), [0; 5]);
    }
}

#[path = "../../editor/crates/psxed-mcp/src/cost/groups.rs"]
mod groups;
pub(super) use groups::group;
