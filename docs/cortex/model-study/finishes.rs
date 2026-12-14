//! Artigli material auditions. Run from the editor checkout.
//! Every bank is remapped from the original in the same colour space.
//! The full texture payload, UVs, transparency, flags and red optic survive.
use std::fs;
const BASE: &str = "projects/default/assets/models/shared_enemy_01/shared_enemy_01.psxt";
const OUT: &str = "assets/models/cortex-characters/finishes";
type Rgb = [u16; 3];
// Five paint values from recessed joints through worn edges, in PS1 channels.
const FINISHES: [(&str, [Rgb; 5]); 6] = [
    (
        "oxblood",
        [[1, 1, 1], [5, 1, 2], [12, 2, 2], [19, 5, 3], [28, 21, 15]],
    ),
    (
        "graphite",
        [[1, 1, 1], [2, 2, 3], [4, 5, 6], [8, 9, 10], [25, 26, 24]],
    ),
    (
        "verdigris",
        [[1, 1, 1], [2, 4, 4], [3, 9, 8], [6, 15, 12], [23, 23, 16]],
    ),
    (
        "ochre",
        [[1, 1, 1], [4, 3, 2], [12, 8, 2], [20, 14, 3], [27, 24, 14]],
    ),
    (
        "aubergine",
        [[1, 1, 1], [4, 2, 5], [8, 4, 9], [14, 8, 14], [26, 21, 22]],
    ),
    (
        "porcelain",
        [[1, 1, 1], [2, 3, 4], [5, 5, 6], [19, 18, 16], [27, 27, 24]],
    ),
];
fn remap(c: u16, ramp: &[Rgb; 5]) -> u16 {
    let [r, g, b] = [0, 5, 10].map(|bit| (c >> bit) & 31u16);
    if c == 0 || (r > g * 2 && r >= 7) {
        return c;
    }
    let v = ((2 * r + 5 * g + b + 4) / 8).min(23);
    let stops = [0u16, 5, 10, 15, 23];
    let i = (0..4).find(|&i| v <= stops[i + 1]).unwrap();
    let d = stops[i + 1] - stops[i];
    let t = v - stops[i];
    let mut out = c & 0x8000;
    for j in 0..3 {
        let value = (ramp[i][j] * (d - t) + ramp[i + 1][j] * t + d / 2) / d;
        out |= value << (5 * j);
    }
    out
}
fn main() {
    let src = fs::read(BASE).unwrap();
    assert_eq!(src.len(), 32924);
    fs::create_dir_all(OUT).unwrap();
    let start = src.len() - 128;
    for (name, ramp) in FINISHES {
        let mut buf = src.clone();
        for word in buf[start..].chunks_exact_mut(2) {
            let old = u16::from_le_bytes([word[0], word[1]]);
            let new = remap(old, &ramp);
            assert_eq!(old == 0, new == 0);
            assert_eq!(old & 0x8000, new & 0x8000);
            word.copy_from_slice(&new.to_le_bytes());
        }
        assert_eq!(&src[..start], &buf[..start]);
        psx_asset::Texture::from_bytes(&buf).unwrap();
        fs::write(format!("{OUT}/{name}.psxt"), buf).unwrap();
    }
}
