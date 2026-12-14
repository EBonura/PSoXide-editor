//! Dynamic instruction counts from the training tape, without sampling.
//! Only direct SP-relative integer accesses count as stack traffic. Frame
//! pointers and accesses through computed addresses are deliberately excluded.
use super::{hex, link_symbols, lookup};
use std::{collections::BTreeMap, fs};

#[derive(Default)]
struct Traffic {
    instructions: u64,
    loads: u64,
    stores: u64,
    clips: u64,
    multiplies: u64,
    divides: u64,
    transforms: u64,
}
impl Traffic {
    fn add(&mut self, word: u32, hits: u64) {
        self.instructions += hits;
        // The GTE command parameters (matrix, vector, shift, etc.) occupy
        // the middle bits. Count all forms, excluding COP2 register moves.
        match word & 0xfe00_003f {
            0x4a00_0006 => self.clips += hits,
            0x4a00_0012 => self.transforms += hits,
            _ => {}
        }
        if word >> 26 == 0 {
            match word & 63 {
                24 | 25 => self.multiplies += hits,
                26 | 27 => self.divides += hits,
                _ => {}
            }
        }
        if word >> 21 & 31 == 29 {
            match word >> 26 {
                32..=38 => self.loads += hits,
                40..=43 | 46 => self.stores += hits,
                _ => {}
            }
        }
    }
}

pub(super) fn report() {
    let mut args = std::env::args_os().skip(2);
    let map = fs::read_to_string(args.next().expect("expected link map")).unwrap();
    let exe = fs::read(args.next().expect("expected PS-X EXE")).unwrap();
    let words = fs::read_to_string(args.next().expect("expected PC word log")).unwrap();
    assert!(exe.starts_with(b"PS-X EXE"));
    let base = u32::from_le_bytes(exe[24..28].try_into().unwrap());
    let size = u32::from_le_bytes(exe[28..32].try_into().unwrap()) as usize;
    let text = &exe[2048..2048 + size];
    let symbols = link_symbols(&map);
    let mut counts = BTreeMap::<_, Traffic>::new();
    let mut rows = words.lines();
    assert_eq!(rows.next(), Some("pc,instructions,percent"));
    let mut outside = 0;
    for row in rows {
        let mut fields = row.split(',');
        let pc = hex(fields.next().unwrap().trim_start_matches("0x")).unwrap();
        let hits = fields.next().unwrap().parse::<u64>().unwrap();
        let offset = pc.wrapping_sub(base) as usize;
        let Some(bytes) = text.get(offset..).and_then(|s| s.first_chunk::<4>()) else {
            outside += hits;
            continue;
        };
        counts
            .entry(lookup(&symbols, pc))
            .or_default()
            .add(u32::from_le_bytes(*bytes), hits);
    }
    assert!(
        !counts.is_empty(),
        "no instruction addresses inside the EXE"
    );
    let mut rows: Vec<_> = counts.into_iter().collect();
    rows.sort_by_key(|(_, c)| std::cmp::Reverse(c.instructions));
    eprintln!("{outside} instructions outside the EXE payload");
    println!("instructions\tsp_loads\tsp_stores\tnclip\tfunction\tmult\tdiv\tmvmva");
    for (name, c) in rows {
        println!(
            "{}\t{}\t{}\t{}\t{name}\t{}\t{}\t{}",
            c.instructions, c.loads, c.stores, c.clips, c.multiplies, c.divides, c.transforms
        );
    }
}

#[test]
fn arithmetic_uses_dynamic_hits_and_distinguishes_register_transfers() {
    let mut c = Traffic::default();
    c.add(0x0109_0018, 2); // MULT
    c.add(0x0109_0019, 3); // MULTU
    c.add(0x0109_001a, 5); // DIV
    c.add(0x0109_001b, 7); // DIVU
    c.add(0x4a00_6012, 11); // rotation with no translation
    c.add(0x4a08_0012, 13); // shifted MVMVA
    c.add(0x4800_0000, 17); // MFC2
    c.add(0x0000_0812, 19); // MFLO
    c.add(0x8fa2_0018, 23); // LW with MULT in its low bits
    assert_eq!((c.multiplies, c.divides, c.transforms), (5, 12, 24));
}

#[test]
fn direct_stack_access_and_clip_counts() {
    let mut counts = Traffic::default();
    counts.add(0x8fa2_0010, 4); // lw v0,16(sp)
    counts.add(0xafa2_0010, 3); // sw v0,16(sp)
    counts.add(0x8fc2_0010, 2); // lw v0,16(fp)
    counts.add(0x4a00_0006, 7); // NCLIP
    counts.add(0x4a00_0012, 5); // MVMVA
    assert_eq!(
        (
            counts.instructions,
            counts.loads,
            counts.stores,
            counts.clips
        ),
        (21, 4, 3, 7)
    );
}
