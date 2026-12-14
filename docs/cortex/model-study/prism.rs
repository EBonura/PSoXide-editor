//! Separate Aletha variant for the gallery rig, PSMD v4.
#[allow(dead_code)]
mod motion;
#[allow(dead_code)]
#[path = "retouch.rs"]
mod study;
use psx_asset::{Animation, Model};
use std::{collections::BTreeMap, fs};
use study::{dot, normal, point, skin, P_IDLE};
const ROOT: &str = "assets/models/cortex-characters";
fn cut(i: u16, [mut x, mut y, mut z]: [f32; 3]) -> [f32; 3] {
    match i {
        1 | 15 => {
            x = x.signum() * 2360.;
            y = 4030.;
            z = -8250.
        }
        3 | 17 => {
            x = x.signum() * 4480.;
            y = 3230.;
            z = -7120.
        }
        4 | 18 => {
            x = x.signum() * 2570.;
            y = 2500.;
            z = -8900.
        }
        5 => {
            y = 4030.;
            z = -7960.
        }
        6 | 19 => {
            x = x.signum() * 4640.;
            y = 3530.;
        }
        8 | 21 => {
            x = x.signum() * 300.;
            y = -280.;
            z = -7740.
        }
        9 | 22 => {
            x = x.signum() * 5120.;
            y = 1140.;
            z = -7450.
        }
        27..=80 => {
            let j = (i - 27) % 27 + 27;
            let cx = 2674. * x.signum();
            x = cx
                + (x - cx)
                    * match j {
                        34 | 39 => 0.8,
                        42 | 45 | 52 | 53 => 0.55,
                        43 | 44 | 46 | 47 => 0.32,
                        48..=51 => 0.7,
                        _ => 1.,
                    };
            match j {
                27 => x = x.signum() * 5390.,
                29 => {
                    x = x.signum() * 4890.;
                    z -= 350.
                }
                43 | 44 | 46 | 47 => {
                    z += 650.;
                    if j < 46 {
                        y -= 720.
                    }
                }
                52 | 53 => {
                    z += 1050.;
                    y += 610.
                }
                42 | 45 => z += 390.,
                _ => (),
            }
        }
        81..=82 | 84..=86 | 94 | 96..=97 => {
            x *= 1.13;
            z += 180.
        }
        87..=93 | 98..=101 => {
            x = x * 0.96 - 250.;
            y += x * 0.16
        }
        102 | 109 | 104 | 111 => x *= 1.02,
        83 | 95 => {
            x *= 1.05;
            z += 190.
        }
        144 | 145 | 147 | 148 | 190 | 191 | 193 | 194 => {
            x *= 0.94;
            y -= 480.
        }
        112..=121 => x *= 0.73,
        123 | 138 => {
            x *= 1.22;
            y += 200.
        }
        126 => {
            x += 690.;
            y -= 520.;
            z -= 1190.
        }
        141 => {
            x -= 440.;
            y -= 960.;
            z -= 1050.
        }
        127 => {
            x -= 1250.;
            z -= 1290.;
            y -= 800.
        }
        128 => z -= 570.,
        131 => {
            y -= 380.;
            z += 540.
        }
        134 | 136 => {
            x += 560.;
            y += 1000.;
            z -= 300.
        }
        132 | 142 => x *= 1.19,
        174..=188 | 220..=234 => {
            let j = if i >= 220 { i - 46 } else { i };
            // Distance down the palm, offset towards its back, spread across the fingers.
            let (t, b, w) = match j {
                177 => (1540., -205., 930.),
                178 => (1570., 200., 930.),
                179 => (1750., 365., 0.),
                180 => (1410., 220., -910.),
                182 => (1360., -175., -910.),
                183 => (1660., -270., 0.),
                184 => (3510., -120., 1220.),
                185 => (3840., -170., 375.),
                186 => (3490., -220., -490.),
                187 => (2920., -285., -1260.),
                188 => (2290., -1050., 1410.),
                _ => return [x, y, z],
            };
            x = x.signum() * (14040. + 0.52 * t + 0.85 * b);
            y = 3810. - 0.85 * t + 0.52 * b;
            z = -6300. + w;
        }
        _ => (),
    }
    if (122..=142).contains(&i) {
        x *= 0.80;
        y = 22800. + (y - 22800.) * 0.81;
        z = -6150. + (z + 6150.) * 0.78;
    }
    if (81..=101).contains(&i) {
        z += 300.;
    }
    if (10..=14).contains(&i) || (23..=26).contains(&i) {
        x *= 1.08;
        z += 170.;
    }
    [x, y, z]
}
fn edges(m: Model) -> BTreeMap<(u16, u16), i32> {
    let mut e = BTreeMap::new();
    for i in 0..m.face_count() {
        let [a, b, c] = indices(m, i);
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *e.entry((u.min(v), u.max(v))).or_default() += if u < v { 1 } else { -1 };
        }
    }
    e.retain(|_, v| *v != 0);
    e
}
fn indices(m: Model, i: u16) -> [u16; 3] {
    m.face(i).unwrap().corners.map(|c| c.vertex_index)
}
fn main() {
    let bytes = fs::read(format!("{ROOT}/aletha.psxmdl")).unwrap();
    let mut out = bytes.clone();
    let src = Model::from_bytes(&bytes).unwrap();
    assert_eq!(
        (src.vertex_count(), src.face_count(), bytes.len()),
        (235, 458, 7932)
    );
    let base = 28
        + 4 * src.joint_count() as usize
        + 8 * src.material_count() as usize
        + 16 * src.part_count() as usize;
    let faces = base + 235 * 8;
    for i in 0..235 {
        for (k, c) in cut(i, point(src, i)).into_iter().enumerate() {
            let o = base + i as usize * 8 + 2 * k;
            out[o..o + 2].copy_from_slice(&(c.round() as i16).to_le_bytes());
        }
    }
    // Preserve the wrist perimeter. Split each of five palm triangles at a fingertip.
    let [a, b, c, d] = [174u16, 176, 181, 175];
    let [p, q, r, s, t, u] = [177, 178, 179, 180, 182, 183];
    let mut hand = vec![
        [a, p, b],
        [b, p, q],
        [b, q, r],
        [b, r, c],
        [c, r, s],
        [c, s, t],
        [c, t, d],
        [d, t, u],
        [d, u, a],
    ];
    for ([i, j, k], tip) in [
        ([a, u, p], 188),
        ([r, q, p], 184),
        ([u, r, p], 185),
        ([s, r, u], 186),
        ([u, t, s], 187),
    ] {
        hand.extend([[i, j, tip], [j, k, tip], [k, i, tip]]);
    }
    for (h, tri) in hand.iter().enumerate() {
        for side in 0..2 {
            let mut tri = *tri;
            if side == 1 {
                tri.swap(1, 2);
            }
            for (k, v) in tri.into_iter().enumerate() {
                let o = faces + (347 + h + 87 * side) * 12 + 4 * k;
                let id = (v + 46 * side as u16)
                    | (u16::from_le_bytes([bytes[o], bytes[o + 1]]) & 0xc000);
                out[o..o + 2].copy_from_slice(&id.to_le_bytes());
            }
        }
    }
    let snapshot = out.clone();
    let dst = Model::from_bytes(&snapshot).unwrap();
    assert_eq!(edges(src), edges(dst));
    for i in 0..458 {
        let n = |m| normal(indices(m, i).map(|v| point(m, v)));
        let (old, new) = (n(src), n(dst));
        let len = dot(new, new).sqrt();
        assert!(len > 0.);
        let hand = (347..371).contains(&i) || i >= 434;
        assert!(hand || dot(old, new) > 0., "flip {i}");
        // The preview atlas shares one 4-bit palette. Tiny facets use a
        // single reflection sample to avoid flicker across a two-pixel hand.
        let ids = indices(dst, i);
        let mask = ids.iter().all(|v| (122..=142).contains(v))
            && ids.iter().any(|v| matches!(v, 124 | 130 | 131 | 135 | 139));
        let shoe = ids.iter().all(|v| matches!(v,40..=53|67..=80));
        let o = faces + 12 * i as usize + 10;
        let grad = u16::from_le_bytes([out[o], out[o + 1]]);
        let word = if mask {
            0x4000
        } else if hand {
            0x3000
        } else if shoe {
            0x2000
        } else {
            grad | 0x1000
        };
        out[o..o + 2].copy_from_slice(&word.to_le_bytes());
        if !hand && old == new {
            continue;
        }
        let o = faces + 12 * i as usize;
        let stored = [2, 3, 6].map(|k| bytes[o + k] as i8 as f32);
        let sign = dot(old, stored).signum();
        for (k, v) in [2, 3, 6].into_iter().zip(new) {
            out[o + k] = (sign * 127. * v / len).round() as i8 as u8;
        }
    }
    let out = peplum(&out, base);
    let dst = Model::from_bytes(&out).unwrap();
    let idle = fs::read(P_IDLE).unwrap();
    study::study("aletha", src, dst, Animation::from_bytes(&idle).unwrap());
    let mut clips = Vec::new();
    let mut options = String::new();
    for &(id, name) in motion::ACTIONS {
        let path = motion::source(if id == 225 { 36 } else { id });
        let buf = fs::read(&path).unwrap();
        let old = Animation::from_bytes(&buf).unwrap();
        let new = fs::read(format!("{ROOT}/motion/{name}.psxanim")).unwrap();
        let anim = Animation::from_bytes(&new).unwrap();
        let step = old.frame_count() / anim.frame_count();
        assert_eq!(old.frame_count(), step * anim.frame_count());
        let rate = u16::from_le_bytes([new[16], new[17]]);
        options.push_str(&format!("<option value=\"{rate}\">{name}</option>"));
        let frames = (if id == 45 { 84 } else { 0 }..anim.frame_count())
            .map(|f| {
                [(src, old, f * step), (dst, anim, f)].map(|(m, anim, f)| {
                    let pts = skin(m, anim, f);
                    for i in 0..m.face_count() {
                        let n = normal(indices(m, i).map(|v| pts[v as usize]));
                        assert!(dot(n, n) > 0., "{path} frame {f} face {i}");
                    }
                    pts.into_iter()
                        .map(|p| p.map(|c| c.round() as i32))
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>();
        println!("{path} {} frames", frames.len());
        clips.push(frames);
    }
    let tris = [src, dst].map(|m| {
        (0..m.face_count())
            .map(|i| indices(m, i))
            .collect::<Vec<_>>()
    });
    let html = include_str!("prism.html")
        .replace("__OPTIONS__", &options)
        .replace("__TRIS__", &format!("{tris:?}"))
        .replace("__POSES__", &format!("{clips:?}"));
    fs::write("/tmp/Aletha.html", html).unwrap();
    let map = fs::read(format!("{ROOT}/aletha.psxt")).unwrap();
    assert_eq!(map.len(), 8252);
    let mut atlas = map.clone();
    for y in 0..128 {
        for x in 0..128 {
            // Filter four source columns down to one in palette order.
            let start = 28 + y * 64 + (x % 32) * 2;
            let [a, b] = [map[start], map[start + 1]];
            let v = ((a & 15) + (a >> 4) + (b & 15) + (b >> 4) + 2) / 4;
            let index = match x / 32 {
                0 => v,
                1 => 5 + v * 2 / 3,
                2 => 8 + v * 7 / 15,
                _ => 12 + v / 5,
            };
            let byte = &mut atlas[28 + y * 64 + x / 2];
            if x % 2 == 0 {
                *byte = index
            } else {
                *byte |= index << 4
            }
        }
    }
    psx_asset::Texture::from_bytes(&atlas).unwrap();
    fs::write(format!("{ROOT}/aletha-prism.psxt"), atlas).unwrap();
    fs::write(format!("{ROOT}/aletha-prism.psxmdl"), out).unwrap();
}
// The back of the hem runs diagonally across the hip facets. Keep the
// inside seam tucked under it so a highlight never cuts through the fold.
// Order runs from front centre around the right hip.
const SEAM: [u16; 10] = [0, 7, 6, 3, 1, 5, 15, 17, 19, 20];
const HEM: [[i16; 3]; 10] = [
    [850, 1950, -1860],
    [3250, 3650, -2390],
    [5750, 3680, -3990],
    [5890, 2290, -7740],
    [3150, 2420, -9410],
    [0, 2970, -9350],
    [-3050, 3810, -9230],
    [-5510, 3480, -7650],
    [-5600, 3750, -3890],
    [-3240, 4480, -2500],
];
fn peplum(bytes: &[u8], base: usize) -> Vec<u8> {
    let m = Model::from_bytes(bytes).unwrap();
    let faces = base + 235 * 8;
    let mut pts = (0..235).map(|i| point(m, i)).collect::<Vec<_>>();
    pts.extend(HEM.map(|p| p.map(f32::from)));
    pts.extend([
        [1680., 390., -8520.],
        [-1680., 390., -8520.],
        [3840., 680., -8170.],
        [-3840., 680., -8170.],
    ]);
    let mut list = Vec::new();
    let mut extra = Vec::new();
    for i in 0..458 {
        let mut ids = indices(m, i);
        if (17..=26).contains(&i) || (44..=53).contains(&i) {
            for v in &mut ids {
                if let Some(k) = SEAM.iter().position(|j| j == v) {
                    *v = 235 + k as u16
                }
            }
        }
        for (a, b, mid) in [(8, 4, 245), (21, 18, 246), (4, 9, 247), (18, 22, 248)] {
            if ids.contains(&a) && ids.contains(&b) {
                let mut other = ids;
                ids[ids.iter().position(|v| *v == a).unwrap()] = mid;
                other[other.iter().position(|v| *v == b).unwrap()] = mid;
                extra.push((other, i));
            }
        }
        list.push((ids, i));
    }
    // Follow the original clockwise seam as seen from above.
    for k in 0..10 {
        let j = (k + 1) % 10;
        let (a, b, c, d) = (SEAM[k], SEAM[j], 235 + k as u16, 235 + j as u16);
        extra.extend([([b, a, c], 0), ([c, d, b], 0)]);
    }
    let mut out = bytes[..base + 27 * 8].to_vec();
    for p in &pts[235..] {
        for v in p {
            out.extend((*v as i16).to_le_bytes())
        }
        out.extend([255, 0]);
    }
    out.extend(&bytes[base + 27 * 8..faces]);
    let add = extra.len() as u16;
    list.splice(56..56, extra);
    let put = |buf: &mut [u8], o: usize, n: u16| buf[o..o + 2].copy_from_slice(&n.to_le_bytes());
    put(&mut out, 16, 249);
    put(&mut out, 18, list.len() as u16);
    let parts = base - 26 * 16;
    put(&mut out, parts + 4, 41);
    put(&mut out, parts + 8, 56 + add);
    for i in 1..26 {
        let p = m.part(i).unwrap();
        let o = parts + 16 * i as usize;
        put(&mut out, o + 2, p.first_vertex() + 14);
        put(&mut out, o + 6, p.first_face() + add);
    }
    for (idx, (ids, source)) in list.into_iter().enumerate() {
        let o = faces + 12 * source as usize;
        let mut f = bytes[o..o + 12].to_vec();
        for (k, v) in ids.into_iter().enumerate() {
            let shifted = match v {
                0..=26 => v,
                27..=234 => v + 14,
                _ => v - 235 + 27,
            };
            let flags = u16::from_le_bytes([f[k * 4], f[k * 4 + 1]]) & 0xc000;
            put(&mut f, k * 4, flags | shifted);
        }
        if idx < 56 + add as usize {
            let n = normal(ids.map(|v| pts[v as usize]));
            let len = dot(n, n).sqrt();
            assert!(len > 0.);
            for (k, x) in [2, 3, 6].into_iter().zip(n) {
                f[k] = (-127. * x / len).round() as i8 as u8;
            }
            if idx >= 64 {
                put(&mut f, 10, 0x2000);
            }
        }
        out.extend(f);
    }
    let size = (out.len() - 12) as u32;
    out[8..12].copy_from_slice(&size.to_le_bytes());
    let dst = Model::from_bytes(&out).unwrap();
    assert_eq!(edges(dst), edges(m));
    check_fold(dst);
    out
}

// A closed mesh can still fold through itself. Check for edges piercing
// the interior of another triangle in the pelvis part at bind pose.
fn check_fold(m: Model) {
    let part = m.part(0).unwrap();
    let faces = part.first_face()..part.first_face() + part.face_count();
    let sub = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|k| a[k] - b[k]);
    for i in faces.clone() {
        let triangle = indices(m, i);
        let points = triangle.map(|v| point(m, v));
        let n = normal(points);
        for j in faces.clone() {
            let other = indices(m, j);
            for edge in 0..3 {
                let (a, b) = (other[edge], other[(edge + 1) % 3]);
                if triangle.contains(&a) || triangle.contains(&b) {
                    continue;
                }
                let (s, t) = (point(m, a), point(m, b));
                let x = dot(n, sub(s, points[0]));
                let y = dot(n, sub(t, points[0]));
                if x * y >= 0. {
                    continue;
                }
                let hit = std::array::from_fn(|k| s[k] + (t[k] - s[k]) * x / (x - y));
                let inside =
                    (0..3).all(|k| dot(normal([points[k], points[(k + 1) % 3], hit]), n) > 0.);
                assert!(!inside, "pelvis edge {a}-{b} pierces face {i}");
            }
        }
    }
}
