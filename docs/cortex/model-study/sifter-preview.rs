#[allow(dead_code)]
#[path = "retouch.rs"]
mod study;
use psx_asset::{Animation, Model};
use std::{
    fs,
    io::{self, Write},
};
use study::{dot, normal, skin};
const W: usize = 640;
const H: usize = 408;
fn render(
    model: Model,
    anim: Animation,
    frame: u16,
    s: f32,
    dx: f32,
    dy: f32,
    dz: f32,
    turn: f32,
    tex: &[u8],
) -> Vec<[u8; 3]> {
    let mut v = skin(model, anim, frame);

    let (sin, cos) = turn.sin_cos();
    for p in &mut v {
        let [x, y, z] = *p;
        let x = x + dx;
        let z = z + dz;
        *p = [
            320. + s * (x * cos + z * sin),
            204. + dy - s * y,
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
                let rgb = {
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
                    let k = 0.85
                        + 0.85 * dot(n, [-0.45, -0.7, 0.55]).max(0.)
                        + 0.55 * (1. - n[2]).powi(3);
                    [0, 5, 10].map(|shift| ((color >> shift) & 31u16) as f32 * 8.22 * k)
                };
                pixels[id] = rgb.map(|v| v as u8);
                depth[id] = d;
            }
        }
    }
    pixels
}
fn main() {
    let root = "assets/models/cortex-characters";
    let t = fs::read(format!("{root}/finishes/graphite.psxt")).unwrap();
    let mesh = fs::read(format!("{root}/sifter.psxmdl")).unwrap();
    let clip = fs::read(format!("{root}/sifter-hover.psxanim")).unwrap();
    let m = Model::from_bytes(&mesh).unwrap();
    let a = Animation::from_bytes(&clip).unwrap();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mode = std::env::args().nth(1).unwrap();
    if mode == "cycle" {
        for (name, frames) in [("hover", 48), ("signal", 24), ("stall", 16)] {
            let data = fs::read(format!("{root}/sifter-{name}.psxanim")).unwrap();
            let anim = Animation::from_bytes(&data).unwrap();
            for i in 0..frames {
                let img = render(m, anim, i, 0.019, 0., 12., 0., -0.13, &t);
                out.write_all(img.as_flattened()).unwrap();
            }
        }
        return;
    }
    if mode == "lineup" {
        let mut scene = vec![[6, 11, 18]; 1100 * H];
        for (x, y, scale, dx, dz, model, anim) in [
            (
                224,
                23,
                0.0100,
                -1830.,
                5280.,
                "projects/cortex-gallery/assets/models/enemy_reduced/heavy.psxmdl",
                "projects/default/assets/animations/tank_boss_ai/idle.psxanim",
            ),
            (
                652,
                -7,
                0.009,
                1950.,
                -1300.,
                "assets/models/cortex-characters/artigli.psxmdl",
                "projects/cortex-gallery/assets/animations/light_stalk_v2/idle.psxanim",
            ),
            (
                940,
                -52,
                0.009,
                0.,
                0.,
                "assets/models/cortex-characters/sifter.psxmdl",
                "assets/models/cortex-characters/sifter-hover.psxanim",
            ),
        ] {
            let mesh = fs::read(model).unwrap();
            let clip = fs::read(anim).unwrap();
            let img = render(
                Model::from_bytes(&mesh).unwrap(),
                Animation::from_bytes(&clip).unwrap(),
                0,
                scale,
                dx,
                y as f32,
                dz,
                -0.17,
                &t,
            );
            for (id, p) in img.iter().enumerate() {
                let col = x + (id % W) as i32 - 320;
                if *p != [6, 11, 18] && (0..1100).contains(&col) {
                    scene[id / W * 1100 + col as usize] = *p;
                }
            }
        }
        out.write_all(scene.as_flattened()).unwrap();
        return;
    }
    for i in 0..if mode == "orbit" { 96 } else { 1 } {
        let turn = if mode == "orbit" {
            (i as f32 * std::f32::consts::TAU / 96.).sin() * 1.15
        } else {
            mode.parse().unwrap()
        };
        let img = render(m, a, i % 48, 0.0305, 0., 0., 0., turn, &t);
        out.write_all(img.as_flattened()).unwrap();
    }
}
