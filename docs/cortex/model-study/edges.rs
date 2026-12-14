//! Offline experiment for the predecoded model face buffer. No asset writes.
use psx_asset::Model;

type Face = [u32; 3];
const TAG: u32 = 3 << 14;
fn face(model: Model<'_>, index: u16) -> Face {
    let mut words = model.face(index).unwrap().corners.map(|c| {
        assert!(c.vertex_index < 1 << 14);
        u32::from(c.vertex_index) | (u32::from(c.uv.0) << 16) | (u32::from(c.uv.1) << 24)
    });
    words[0] |= u32::from(model.face_palette_bank(index).unwrap()) << 14;
    words
}

// The two trailing indices have two spare bits each. Zero means single.
// Otherwise the tags locate the shared directed edge in each face, so the
// decoder can restore packet order even for rotating triangle fans.
fn pair(mut a: Face, mut b: Face) -> Option<[u32; 4]> {
    if (a[0] ^ b[0]) & TAG != 0 {
        return None;
    }
    let bank = a[0] & TAG;
    a[0] &= !TAG;
    b[0] &= !TAG;
    for i in 0..3 {
        for j in 0..3 {
            if a[i] == b[(j + 1) % 3] && a[(i + 1) % 3] == b[j] {
                a[0] |= bank;
                a[1] |= ((i + 1) as u32) << 14;
                a[2] |= ((j + 1) as u32) << 14;
                return Some([a[0], a[1], a[2], b[(j + 2) % 3]]);
            }
        }
    }
    None
}
fn pack(faces: &[Face]) -> Vec<u32> {
    let mut words = Vec::new();
    let mut iter = faces.iter().copied().peekable();
    while let Some(a) = iter.next() {
        if let Some(p) = iter.peek().and_then(|&b| pair(a, b)) {
            words.extend(p);
            iter.next();
        } else {
            words.extend(a);
        }
    }
    words
}
fn unpack(mut words: &[u32]) -> Vec<Face> {
    let mut out = Vec::new();
    while !words.is_empty() {
        let a = [words[0], words[1] & !TAG, words[2] & !TAG];
        out.push(a);
        let [i, j] = [words[1], words[2]].map(|v| ((v & TAG) >> 14) as usize);
        words = &words[3..];
        if i == 0 && j == 0 {
            continue;
        }
        assert!(i > 0 && j > 0);
        let mut b = [a[i % 3] & !TAG, a[i - 1] & !TAG, words[0]];
        b.rotate_right(j - 1);
        b[0] |= a[0] & TAG;
        out.push(b);
        words = &words[1..];
    }
    out
}
fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).unwrap();
        let m = Model::from_bytes(&bytes).unwrap();
        let mut total = 0;
        let mut packed = 0;
        let mut covered = vec![false; usize::from(m.face_count())];
        for i in 0..m.part_count() {
            let p = m.part(i).unwrap();
            for f in p.first_face()..p.first_face() + p.face_count() {
                assert!(
                    !std::mem::replace(&mut covered[usize::from(f)], true),
                    "overlapping parts"
                );
            }
            let source: Vec<_> = (p.first_face()..p.first_face() + p.face_count())
                .map(|f| face(m, f))
                .collect();
            let words = pack(&source);
            assert_eq!(unpack(&words), source, "{path} part {i}");
            total += source.len() * 12;
            packed += words.len() * 4;
        }
        // Clawless leaves gaps between part ranges. Keep those faces verbatim.
        let mut unused = 0;
        for (index, used) in covered.into_iter().enumerate() {
            if !used {
                let single = face(m, index as u16);
                assert_eq!(unpack(&single), [single]);
                unused += 1;
                total += 12;
                packed += 12;
            }
        }
        assert_eq!(total, usize::from(m.face_count()) * 12);
        println!(
            "{path}  {} pairs  {total} -> {packed} bytes, {unused} outside parts",
            (total - packed) / 8
        );
    }
}
#[test]
fn every_rotation_and_bank() {
    for bank in 0..4 {
        for i in 0..3 {
            for j in 0..3 {
                let mut a = [0xffff3fff, 2, 3];
                let mut b = [2, 0xffff3fff, 4];
                a.rotate_left(i);
                b.rotate_left(j);
                a[0] |= bank << 14;
                b[0] |= bank << 14;
                assert!(pair(a, b).is_some());
                let input = [a, b, [5, 6, 7]];
                assert_eq!(unpack(&pack(&input)), input);
                b[0] ^= 1 << 14;
                assert!(pair(a, b).is_none());
            }
        }
    }
    assert!(pair([1, 2, 3], [2, 1 | (1 << 16), 4]).is_none());
}
