//! Rebuild the first two character retouches from the shipped PSMD assets.
//! See README.md for input constraints, preview conventions and the build command.
use psx_asset::{Animation, Model};
use std::fs;
const PLAYER: &str =
    "projects/cortex-gallery/assets/models/aletha_closed_458/aletha_mirror_458.psxmdl";
const ENEMY: &str = "projects/cortex-gallery/assets/models/light_body_v1/light.psxmdl";
pub(crate) const P_IDLE: &str =
    "projects/default/assets/animations/aletha_delivered/aletha_idle.psxanim";
const E_IDLE: &str = "projects/cortex-gallery/assets/animations/light_stalk_v2/idle.psxanim";
const OUT: &str = "assets/models/cortex-characters";
const E_MAP: &str = "projects/default/assets/models/shared_enemy_01/shared_enemy_01.psxt";
const P_MAP: &str = "projects/cortex-gallery/assets/textures/aletha_mirror_128_4bit.psxt";
type V = [f32; 3];
pub(crate) fn point(m: Model, i: u16) -> V {
    let p = m.vertex(i).unwrap().position;
    [p.x as f32, p.y as f32, p.z as f32]
}
fn aletha(i: u16, [mut x, mut y, mut z]: V) -> V {
    // Give both cuffs a broad contact plane and centre the fist on the wrist.
    match i {
        174..=176 | 181 | 220..=222 | 227 => {
            x += (x - x.signum() * 14040.) * 0.65;
            y += (y - 3810.) * 0.65;
            z += (z + 6300.) * 0.65;
        }
        177..=188 | 223..=234 => {
            let t = ((3800. - y) / 2300.).clamp(0., 1.);
            z -= 520. * t;
            y -= 360. * t;
            x += x.signum() * 590. * t;
        }
        _ => (),
    }
    // Inset the waist. The lower hem breaks into two unequal folded points.
    if (7900.0..14600.0).contains(&y) && x.abs() < 3200.0 {
        let t = (1.0 - (y - 10200.).abs() / 4400.).max(0.);
        x *= 1. - 0.145 * t;
        z = -5500. + (z + 5500.) * (1. - 0.09 * t);
    }
    match i {
        3 | 6 => x += 360.,
        9 => {
            x += 980.;
            y -= 1720.;
            z -= 360.;
        }
        22 => {
            x -= 300.;
            y -= 410.;
        }
        43 | 44 | 46 | 47 | 70 | 71 | 73 | 74 => {
            x = x.signum() * 2674. + (x - x.signum() * 2674.) * 0.48;
            z += 670.;
        }
        144 | 145 | 147 | 148 | 190 | 191 | 193 | 194 => {
            y -= 570.;
            x *= 1.05;
        }
        143 | 146 | 189 | 192 => {
            y += 310.;
        }
        1430 => (),
        // Raise the crystalline chin and cut a longer underside to the mask.
        131 => {
            y += 1000.;
            z -= 320.;
        }
        130 | 124 | 139 => {
            y += 320.;
            z += 230.;
        }
        123 | 138 => {
            x *= 1.12;
            z += 140.;
        }
        // A sloping crest, with one long rear facet catching the rim light.
        126 => {
            x += 830.;
            y += 660.;
            z -= 470.;
        }
        141 => {
            x -= 500.;
            y -= 190.;
            z -= 280.;
        }
        127 => {
            x += 460.;
            y -= 420.;
            z -= 950.;
        }
        128 => {
            z -= 400.;
        }
        132 | 142 => {
            x *= 1.13;
        }
        134 | 136 => {
            x += 710.;
            z -= 420.;
        }
        _ => (),
    }
    [x, y, z]
}
fn artigli(i: u16, [mut x, mut y, mut z]: V) -> V {
    match i {
        // Fold the high back into a protective mantle.
        39 | 46 => {
            x = -2600. + (x + 2600.) * 1.35;
            y += 1280.;
            z -= 650.;
        }
        40 | 44 => {
            x = -2600. + (x + 2600.) * 1.18;
            y += 500.;
        }
        33 | 34 => {
            z -= 270.;
        }
        36 | 38 => {
            x = -2600. + (x + 2600.) * 1.14;
            z -= 710.;
        }
        // Slanted shutter hood. Leave the socket and optical centre fixed.
        62 | 69 => {
            z -= 430.;
        }
        70 | 76 => {
            x = -2600. + (x + 2600.) * 1.24;
            y += 280.;
            z += 190.;
        }
        71 => {
            z += 90.;
            y += 160.;
        }
        79 => {
            z += 420.;
        }
        66 | 67 => {
            x = -2600. + (x + 2600.) * 0.65;
            z -= 100.;
        }
        81..=105 => {
            x = -2600. + (x + 2600.) * 1.32;
            y = 16277. + (y - 16277.) * 1.08;
        }
        _ => (),
    }
    [x, y, z]
}
fn cross(a: V, b: V) -> V {
    std::array::from_fn(|i| a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3])
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
pub(crate) fn normal([a, b, c]: [V; 3]) -> V {
    cross(sub(b, a), sub(c, a))
}
pub(crate) fn dot(a: V, b: V) -> f32 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}
fn main() {
    enamel();
    crystal();
    for (path, name, shape, clip) in [
        (PLAYER, "aletha", aletha as fn(u16, V) -> V, P_IDLE),
        (ENEMY, "artigli", artigli, E_IDLE),
    ] {
        let bytes = fs::read(path).unwrap();
        let mut updated = bytes.clone();
        let src = Model::from_bytes(&bytes).unwrap();
        assert_eq!(
            (src.vertex_count(), src.face_count()),
            if name == "aletha" {
                (235, 458)
            } else {
                (410, 457)
            }
        );
        let base = 28
            + 4 * src.joint_count() as usize
            + 8 * src.material_count() as usize
            + 16 * src.part_count() as usize;
        let mut edits = 0;
        for i in 0..src.vertex_count() {
            let p = point(src, i);
            let q = shape(i, p);
            if p != q {
                edits += 1;
            }
            for (j, v) in q.into_iter().enumerate() {
                assert!(v.abs() < 32767.);
                let start = base + i as usize * 8 + j * 2;
                updated[start..start + 2].copy_from_slice(&(v.round() as i16).to_le_bytes());
            }
        }
        let dst = Model::from_bytes(&updated).unwrap();
        let mut min = 1.0f32;
        for i in 0..src.face_count() {
            let tri = src.face(i).unwrap();
            assert_eq!(dst.face(i).unwrap(), tri);
            let n = |m| normal(tri.corners.map(|c| point(m, c.vertex_index)));
            let (a, b) = (n(src), n(dst));
            let score = dot(a, b) / (dot(a, a) * dot(b, b)).sqrt();
            assert!(
                score.is_finite() && score > 0.0,
                "flipped or degenerate triangle {i}"
            );
            min = min.min(score);
        }
        println!(
            "{name}: {edits} edits; {} bytes, lowest face normal dot {min}",
            bytes.len()
        );
        let buf = fs::read(clip).unwrap();
        let anim = Animation::from_bytes(&buf).unwrap();
        assert_eq!(anim.joint_count(), dst.joint_count());
        check_motion(src, dst, name);
        write_changed(format!("{OUT}/{name}.psxmdl"), &updated);
        study(name, src, dst, anim);
    }
}
const W: usize = 420;
const H: usize = 580;
pub(crate) fn skin(m: Model, a: Animation, frame: u16) -> Vec<V> {
    let mut v = vec![[0.; 3]; m.vertex_count() as usize];
    for part in 0..m.part_count() {
        let p = m.part(part).unwrap();
        for i in p.first_vertex()..p.first_vertex() + p.vertex_count() {
            let vertex = m.vertex(i).unwrap();
            let at = point(m, i);
            let pose = |joint| -> V {
                let q = a.pose(frame, joint).unwrap();
                let t = q.translation;
                std::array::from_fn(|j| {
                    [t.x, t.y, t.z][j] as f32
                        + (0..3).map(|k| q.matrix[k][j] as f32 * at[k]).sum::<f32>() / 4096.
                })
            };
            let mut pos = pose(p.joint_index());
            if vertex.is_blend() {
                let next = pose(vertex.joint1.into());
                let w = vertex.blend as f32 / 255.;
                pos = std::array::from_fn(|j| pos[j] + (next[j] - pos[j]) * w);
            }
            v[i as usize] = pos;
        }
    }
    v
}
fn render(model: Model, anim: Animation, player: bool, turn: f32, tex: &[u8]) -> Vec<[u8; 3]> {
    let mut v = skin(model, anim, 0);
    let s = if player { 0.00865 } else { 0.0130 };
    let (sin, cos) = turn.sin_cos();
    for p in &mut v {
        let [x, y, z] = *p;
        let x = x + if player { 0. } else { 2600. };
        let z = z + if player { 5800. } else { -1500. };
        *p = [
            210. + s * (x * cos + z * sin),
            if player { 300. - s * y } else { 270. - s * y },
            s * (z * cos - x * sin),
        ];
    }
    let mut pixels = vec![[6, 11, 18]; W * H];
    let mut depth = vec![-f32::MAX; W * H];
    for i in 0..model.face_count() {
        let tri = model.face(i).unwrap().corners;
        let pts = tri.map(|c| v[c.vertex_index as usize]);
        let [a, b, c] = pts;
        let norm = normal(pts);
        let mag = dot(norm, norm).sqrt();
        if norm[2].abs() < 1e-5 {
            continue;
        }
        let n = norm.map(|x| x * norm[2].signum() / mag);
        let min = |j: usize| {
            pts.into_iter()
                .map(|p| p[j].floor() as i32)
                .min()
                .unwrap()
                .max(0) as usize
        };
        let max = |j: usize| {
            pts.into_iter()
                .map(|p| p[j].ceil() as i32)
                .max()
                .unwrap()
                .max(0) as usize
        };
        let bank = model.face_palette_bank(i).unwrap_or(0) as usize;
        let w = model.texture_width() as usize;
        let h = model.texture_height() as usize;
        for y in min(1)..max(1).min(H) {
            for x in min(0)..max(0).min(W) {
                let r = [x as f32 + 0.5, y as f32 + 0.5, 0.];
                let aa = normal([r, b, c])[2] / norm[2];
                let bb = normal([r, c, a])[2] / norm[2];
                let cc = 1. - aa - bb;
                if aa < 0. || bb < 0. || cc < 0. {
                    continue;
                }
                let id = y * W + x;
                let d = a[2] * aa + b[2] * bb + c[2] * cc;
                if d < depth[id] {
                    continue;
                }
                let rgb = if player {
                    let k = (0.09
                        + 0.56 * dot(n, [-0.45, -0.7, 0.55]).max(0.)
                        + 0.36 * (1. - n[2]).powi(2)
                        + 0.57 * dot(n, [0.7, 0., 0.71]).max(0.).powi(14))
                    .min(1.);
                    let k = if y < 111 { k * 0.67 + 0.33 } else { k };
                    [237. * k, 253. * k + 6., 262. * k + 14.]
                } else {
                    let uv = tri.map(|corner| [corner.uv.0 as f32, corner.uv.1 as f32]);
                    let coord =
                        |j: usize| (uv[0][j] * aa + uv[1][j] * bb + uv[2][j] * cc).round() as usize;
                    let idx = coord(1) * w + coord(0);
                    let value = (tex[28 + idx / 2] >> (4 * (idx % 2))) & 15;
                    let off = 28 + (w * h / 2) + bank * 32 + 2 * value as usize;
                    let color = u16::from_le_bytes([tex[off], tex[off + 1]]);
                    if color == 0 {
                        continue;
                    }
                    let k = 0.64 + 0.60 * dot(n, [-0.45, -0.7, 0.55]).max(0.);
                    [0, 5, 10].map(|shift| ((color >> shift) & 31u16) as f32 * 8.22 * k)
                };
                pixels[id] = rgb.map(|v| v as u8);
                depth[id] = d;
            }
        }
    }
    pixels
}
pub(crate) fn study(name: &str, src: Model, dst: Model, anim: Animation) {
    let player = name == "aletha";
    let orig = fs::read(if player { P_MAP } else { E_MAP }).unwrap();
    let now = if player {
        orig.clone()
    } else {
        fs::read(format!("{OUT}/artigli.psxt")).unwrap()
    };
    let mut ppm = format!("P6\n{} {}\n255\n", 4 * W, H).into_bytes();
    let imgs = [
        render(src, anim, player, 0., &orig),
        render(dst, anim, player, 0., &now),
        render(src, anim, player, 1.05, &orig),
        render(dst, anim, player, 1.05, &now),
    ];
    for y in 0..H {
        for img in &imgs {
            for px in &img[y * W..(y + 1) * W] {
                ppm.extend(px);
            }
        }
    }
    fs::write(format!("/tmp/cortex-{name}.ppm"), ppm).unwrap();
}
fn enamel() {
    let mut b = fs::read(E_MAP).unwrap();
    let n = b.len();
    assert_eq!(n, 32924);
    for word in b[n - 128..].chunks_exact_mut(2) {
        let c = u16::from_le_bytes([word[0], word[1]]);
        let [r, g, b] = [0, 5, 10].map(|k| (c >> k) & 31u16);
        if c == 0 {
            continue;
        }
        let v = (2 * r + 5 * g + b) / 8;
        let [r, g, b] = if r > g * 2 && r > 11 {
            [r, g, b]
        } else {
            // The same alloy spans every bank. The UV islands for either
            // side of the body can point at different palettes.
            let l = (v * 5 + 2) / 4;
            [l + l / 8, l, l - l / 7]
        };
        let d = r.min(31) | (g.min(31) << 5) | (b.min(31) << 10) | (c & 0x8000);
        word.copy_from_slice(&d.to_le_bytes());
    }
    psx_asset::Texture::from_bytes(&b).unwrap();
    write_changed(format!("{OUT}/artigli.psxt"), &b);
}

fn crystal() {
    let mut map = fs::read(P_MAP).unwrap();
    assert_eq!(map.len(), 8252);
    // Lift the dark end away from the ink-blue walls. Keep a plum shadow,
    // a neutral middle and a cool white reflection instead of a flat tint.
    let ramp: [[u16; 3]; 16] = [
        [4, 3, 6],
        [6, 5, 8],
        [7, 7, 10],
        [9, 9, 12],
        [11, 12, 15],
        [14, 15, 18],
        [16, 18, 20],
        [18, 20, 22],
        [20, 22, 24],
        [22, 24, 26],
        [24, 26, 28],
        [26, 28, 30],
        [27, 30, 31],
        [29, 30, 31],
        [30, 31, 31],
        [31, 31, 31],
    ];
    for (word, [r, g, b]) in map[8220..].chunks_exact_mut(2).zip(ramp) {
        let flag = u16::from_le_bytes([word[0], word[1]]) & 0x8000;
        word.copy_from_slice(&(flag | r | (g << 5) | (b << 10)).to_le_bytes());
    }
    psx_asset::Texture::from_bytes(&map).unwrap();
    write_changed(format!("{OUT}/aletha.psxt"), &map);
}
fn write_changed(path: String, bytes: &[u8]) {
    if fs::read(&path).ok().as_deref() != Some(bytes) {
        fs::write(path, bytes).unwrap();
    }
}

fn check_motion(src: Model, dst: Model, name: &str) {
    let paths = if name == "aletha" {
        [
            P_IDLE,
            "projects/default/assets/animations/aletha_delivered/aletha_walk_fwd.psxanim",
            "projects/default/assets/animations/aletha_delivered/aletha_run_fwd.psxanim",
        ]
    } else {
        [
            E_IDLE,
            "projects/cortex-gallery/assets/animations/light_walk_v5/walk.psxanim",
            "projects/cortex-gallery/assets/animations/light_motion_v1/run.psxanim",
        ]
    };
    for path in paths {
        let buf = fs::read(path).unwrap();
        let anim = Animation::from_bytes(&buf).unwrap();
        assert_eq!(dst.joint_count(), anim.joint_count());
        let mut max_delta = 0f32;
        for frame in 0..anim.frame_count() {
            let old = skin(src, anim, frame);
            let new = skin(dst, anim, frame);
            for (a, b) in old.into_iter().zip(new) {
                let d = sub(a, b);
                let distance = dot(d, d).sqrt();
                assert!(distance.is_finite() && distance < 2400.0);
                max_delta = max_delta.max(distance);
            }
        }
        println!(
            "{} frames, largest displacement {:.0} model units in {path}",
            anim.frame_count(),
            max_delta
        );
    }
}
