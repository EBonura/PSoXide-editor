//! Sifter. A furnace inspector assembled from the shared enemy atlas and
//! posed PSMD salvage. Run from the editor root after the Graphite bake.
#[path = "retouch.rs"]
#[allow(dead_code)]
mod study;
use psx_asset::{Animation, Model};
use std::{collections::BTreeMap, fs};
const R: &str = "assets/models/cortex-characters";
type P = [i16; 3];
type U = [u8; 2];
type Face = (u8, [(u16, U); 3]);
#[derive(Default)]
struct Part {
    pivot: P,
    v: Vec<P>,
    f: Vec<Face>,
}
impl Part {
    fn vertex(&mut self, p: P) -> u16 {
        let i = self.v.len() as u16;
        self.v.push(p);
        i
    }
    // Retain the original UV islands and per-face palette banks.
    fn salvage(
        &mut self,
        m: Model,
        v: &[[f32; 3]],
        range: std::ops::Range<u16>,
        place: impl Fn([f32; 3]) -> P,
        flip: bool,
    ) {
        let mut map = BTreeMap::new();
        for i in range {
            let mut tri = m.face(i).unwrap().corners.map(|c| {
                let n = *map
                    .entry(c.vertex_index)
                    .or_insert_with(|| self.vertex(place(v[usize::from(c.vertex_index)])));
                (n, [c.uv.0, c.uv.1])
            });
            if flip {
                tri.swap(1, 2);
            }
            self.f.push((m.face_palette_bank(i).unwrap(), tri));
        }
    }
    // Folded sheet with a cracked leading edge. The back has its own
    // oxidised surface and the open end exposes the dark core.
    fn plate(&mut self, mut corners: [P; 4], z: i16, uv: [u8; 4], bank: u8) {
        let [l, t, r, b] = uv;
        let mut tex = [[l, t], [r, t], [r, b], [l, b]];
        let [a, c, d, _] = corners.map(|v| v.map(i32::from));
        if (c[0] - a[0]) * (d[1] - a[1]) - (c[1] - a[1]) * (d[0] - a[0]) > 0 {
            corners.reverse();
            tex.reverse();
        }
        let front = corners.map(|p| self.vertex(p));
        let back = corners.map(|[x, y, h]| self.vertex([x, y, h - z]));
        for ids in [[0, 1, 2], [0, 2, 3]] {
            self.f.push((bank, ids.map(|i| (front[i], tex[i]))));
            let mut rev = ids.map(|i| (back[i], tex[i]));
            rev.reverse();
            self.f.push((0, rev));
        }
        for i in 0..4 {
            let j = (i + 1) % 4;
            let side = [front[i], back[i], back[j], front[j]];
            for ids in [[0, 1, 2], [2, 3, 0]] {
                self.f.push((
                    0,
                    ids.map(|k| (side[k], [[15, 33], [21, 34], [21, 43], [15, 43]][k])),
                ));
            }
        }
    }
}
fn put(b: &mut [u8], i: usize, x: usize) {
    b[i..i + 2].copy_from_slice(&u16::try_from(x).unwrap().to_le_bytes());
}
fn save(parts: &[Part], src: &[u8]) {
    let n = parts.len();
    let mut bytes = src[..28].to_vec();
    put(&mut bytes, 12, n);
    put(&mut bytes, 14, n);
    for i in 0..n {
        bytes.extend(if i == 0 { [255, 255, 0, 0] } else { [0; 4] });
    }
    bytes.extend([0, 0, 0, 0, 255, 255, 255, 255]);
    let mut nv = 0;
    let mut faces = vec![];
    let mut verts = vec![];
    for (i, p) in parts.iter().enumerate() {
        for k in [i, nv, p.v.len(), faces.len(), p.f.len(), 0, 0, 0] {
            bytes.extend((k as u16).to_le_bytes());
        }
        for v in &p.v {
            for j in 0..3 {
                verts.extend((v[j] - p.pivot[j]).to_le_bytes());
            }
            verts.extend([255, 0]);
        }
        for (bank, f) in &p.f {
            faces.push((*bank, f.map(|(id, t)| (nv as u16 + id, t))));
        }
        nv += p.v.len();
    }
    put(&mut bytes, 16, nv);
    put(&mut bytes, 18, faces.len());
    bytes.extend(verts);
    let mut banks = vec![0u8; faces.len().div_ceil(4)];
    for (i, (bank, f)) in faces.iter().enumerate() {
        banks[i / 4] |= *bank << (2 * (i % 4));
        for (id, t) in f {
            bytes.extend(id.to_le_bytes());
            bytes.extend(t);
        }
    }
    bytes.extend(banks);
    let size = bytes.len() - 12;
    bytes[8..12].copy_from_slice(&(size as u32).to_le_bytes());
    let m = Model::from_bytes(&bytes).unwrap();
    assert_eq!(m.face_count() as usize, faces.len());
    println!(
        "Sifter: {} vertices, {} triangles, {} joints, {} model bytes",
        nv,
        faces.len(),
        n,
        bytes.len()
    );
    fs::write(format!("{R}/sifter.psxmdl"), &bytes).unwrap();
    for (name, frames) in [("hover", 48), ("signal", 24), ("stall", 16)] {
        let mut clip = b"PSXA\x02\x00\x00\x00\x00\x00\x00\x00".to_vec();
        for k in [n, frames, 16, 0] {
            clip.extend((k as u16).to_le_bytes());
        }
        for frame in 0..frames {
            let t = frame as f32 * std::f32::consts::TAU / 48.;
            let phase = frame as f32 / (frames - 1) as f32;
            let ease = |x: f32| {
                let x = x.clamp(0., 1.);
                x * x * (3. - 2. * x)
            };
            // Freeze the search sweep while the raised panels broadcast.
            let signal = if name == "signal" {
                ease(phase * 3.5) * ease((1. - phase) * 4.)
            } else {
                0.
            };
            // One broken drive leaves the right wing sagging until recovery.
            // Vertical movement and collision belong to the controller.
            let hit = if name == "stall" {
                ease(phase * 7.)
            } else {
                0.
            };
            let bank = 0.04 * t.sin() * (1. - signal)
                + hit * (-0.21 - 0.43 * (-5. * phase).exp() * (11. * phase).sin());
            let yaw = 0.31 * (t + 0.5).sin() * (1. - signal) * (1. - hit);
            let (sb, cb) = bank.sin_cos();
            for (i, p) in parts.iter().enumerate() {
                let side = p.pivot[0].signum() as f32;
                let hinge = match i {
                    1 | 2 => {
                        side * ((0.10 + 0.18 * (t * 6. + side * 0.16).sin())
                            * (1. - hit)
                            * (1. - signal)
                            + signal * 0.86
                            - hit * if i == 1 { 0.42 } else { 0.95 })
                    }
                    3 | 4 => side * (0.12 * (2. * t - 0.6).sin() + signal * 0.51 - hit * 0.10),
                    _ => 0.,
                };
                let (s, c) = (bank + hinge).sin_cos();
                let (r, a) = yaw.sin_cos();
                let mat = [[c * a, s, -c * r], [-s * a, c, s * r], [r, 0., a]];
                for x in mat.iter().flatten() {
                    clip.extend(((x * 4096.).round() as i16).to_le_bytes());
                }
                let [x, y, z] = p.pivot.map(f32::from);
                let (x, y) = (cb * x - sb * y, sb * x + cb * y);
                let lift = 390. * (t * 2.).sin() * (1. - hit) * (1. - signal) + signal * 570.;
                for v in [a * x + r * z, y + lift, a * z - r * x] {
                    clip.extend((v.round() as i16).to_le_bytes());
                }
            }
        }
        let len = clip.len() - 12;
        clip[8..12].copy_from_slice(&(len as u32).to_le_bytes());
        let anim = Animation::from_bytes(&clip).unwrap();
        for frame in 0..frames {
            let vs = study::skin(m, anim, frame as u16);
            for i in 0..m.face_count() {
                let pts = m
                    .face(i)
                    .unwrap()
                    .corners
                    .map(|c| vs[c.vertex_index as usize]);
                let norm = study::normal(pts);
                assert!(study::dot(norm, norm) > 1., "collapsed face {i}");
            }
        }
        fs::write(format!("{R}/sifter-{name}.psxanim"), &clip).unwrap();
    }
}
fn main() {
    let read = |s: &str| fs::read(format!("projects/cortex-gallery/assets/{s}")).unwrap();
    let a = fs::read(format!("{R}/artigli.psxmdl")).unwrap();
    let b = read("models/enemy_reduced/heavy.psxmdl");
    let light = Model::from_bytes(&a).unwrap();
    let heavy = Model::from_bytes(&b).unwrap();
    let l = read("animations/light_stalk_v2/idle.psxanim");
    let h = fs::read("projects/default/assets/animations/tank_boss_ai/idle.psxanim").unwrap();
    let lv = study::skin(light, Animation::from_bytes(&l).unwrap(), 0);
    let hv = study::skin(heavy, Animation::from_bytes(&h).unwrap(), 0);
    let mut parts: [Part; 5] = std::array::from_fn(|_| Part::default());
    // Scale up the optic inside the stolen hood.
    parts[0].salvage(
        light,
        &lv,
        83..152,
        |[x, y, z]| [(x + 1850.) as i16, (y - 12300.) as i16, (z - 7100.) as i16],
        false,
    );
    parts[0].salvage(
        heavy,
        &hv,
        10..22,
        |[x, y, z]| {
            [
                ((x - 1150.) * 0.64) as i16,
                ((y - 3600.) * 0.53) as i16,
                (z + 5830.) as i16,
            ]
        },
        false,
    );
    for (i, s) in [-1i16, 1].into_iter().enumerate() {
        let wing = &mut parts[i + 1];
        wing.pivot = [s * 1620, 260, -630];
        // Riveted trunnion, cut-back cooling fins and a mismatched outer plate.
        wing.salvage(
            heavy,
            &hv,
            252..264,
            |[x, y, z]| {
                [
                    s * (x - 7860.) as i16,
                    (y + 2070.) as i16,
                    (z + 6700.) as i16,
                ]
            },
            s < 0,
        );
        let fold = |p: [P; 4]| p.map(|[x, y, z]| [x * s, y, z]);
        wing.plate(
            fold([
                [1720, 1200, -460],
                [4740, 3510, -1140],
                [6940, 3320, -1710],
                [2470, 260, 170],
            ]),
            310,
            [4, 120, 63, 156],
            0,
        );
        wing.plate(
            fold([
                [3470, 1170, -360],
                [6440, 2720, -1250],
                [
                    if i == 0 { 9420 } else { 8340 },
                    if i == 0 { 4040 } else { 2850 },
                    -2490,
                ],
                [5810, 570, -680],
            ]),
            190,
            [135, 6, 182, 100],
            if i == 0 { 0 } else { 2 },
        );
        wing.plate(
            fold([
                [2210, 430, -670],
                [5540, 740, -750],
                [if i == 0 { 6400 } else { 7750 }, -1230, -2130],
                [3230, -660, -1030],
            ]),
            220,
            [127, 135, 184, 161],
            0,
        );
        wing.plate(
            fold([
                [2580, 890, 140],
                [3970, 1990, -120],
                [4260, 1870, -140],
                [3120, 720, 190],
            ]),
            90,
            [77, 188, 107, 235],
            3,
        );
        let leg = &mut parts[i + 3];
        leg.pivot = [s * 820, -1190, -310];
        leg.plate(
            fold([
                [510, -730, 90],
                [1460, -620, 360],
                [2320, -3000, 267],
                [1920, -3110, 409],
            ]),
            360,
            [120, 138, 155, 204],
            0,
        );
        leg.plate(
            fold([
                [1910, -2930, 470],
                [2350, -2800, 430],
                [1650, -4230, 990],
                [990, -5020, 1640],
            ]),
            168,
            [131, 10, 176, 99],
            2,
        );
    }
    // A bent feeler on one side, a snapped stub on the other.
    parts[0].plate(
        [
            [-1150, 1890, -820],
            [-864, 1860, -780],
            [-1940, 4190, -1550],
            [-2040, 4270, -1520],
        ],
        115,
        [131, 30, 183, 62],
        0,
    );
    parts[0].plate(
        [
            [970, 1680, -1050],
            [1230, 1590, -990],
            [1610, 2600, -1410],
            [1480, 2690, -1390],
        ],
        116,
        [113, 42, 168, 80],
        2,
    );
    save(&parts, &a);
}
