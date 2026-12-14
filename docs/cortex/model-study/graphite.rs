//! Cleft's Graphite mesh, derived from the full Artigli PSMD v5.
#[allow(dead_code)]
#[path = "retouch.rs"]
mod study;
use psx_asset::{Animation, Model};
use std::{collections::BTreeSet, fs};
use study::{dot, normal, skin};
const ROOT: &str = "assets/models/cortex-characters";
type Face = [(u16, u8, u8); 3];
fn put(b: &mut [u8], i: usize, x: u16) {
    b[i..i + 2].copy_from_slice(&x.to_le_bytes());
}
fn add_quad(list: &mut Vec<(u8, Face)>, bank: u8, [a, b, c, d]: [(u16, u8, u8); 4]) {
    list.extend([(bank, [a, b, c]), (bank, [a, c, d])]);
}

// A shared edge needs one triangle in each direction. The rear of the
// optical housing is the only open loop in these three replacement parts.
fn check_edges(faces: &[(u8, Face)], boundary: &[(u16, u16)]) {
    let mut edges = BTreeSet::new();
    for (_, face) in faces {
        let [a, b, c] = face.map(|v| v.0);
        for edge in [(a, b), (b, c), (c, a)] {
            assert!(edges.insert(edge), "duplicate edge {edge:?}");
        }
    }
    let open: BTreeSet<_> = edges
        .iter()
        .copied()
        .filter(|&(a, b)| !edges.contains(&(b, a)))
        .collect();
    assert_eq!(open, boundary.iter().copied().collect());
}

// Keep the exact socket center used by stance_eye. Connect the four
// cardinal points on each ring, retaining separate wall, lip and iris UVs.
fn optic(list: &mut Vec<(u8, Face)>) {
    let start = list.len();
    let rear = [81, 83, 85, 87];
    let rim = [(103, 82, 71), (102, 91, 94), (100, 68, 104), (98, 59, 81)];
    let inner = [(91, 80, 75), (95, 88, 93), (89, 70, 100), (96, 63, 82)];
    let lens = [(91, 75, 75), (95, 88, 87), (89, 75, 100), (96, 63, 87)];
    let strip = [98, 85, 71, 85];
    for i in 0..4 {
        let j = (i + 1) % 4;
        add_quad(
            list,
            2,
            [
                (rear[i], 49, strip[i]),
                (rear[j], 49, strip[j]),
                (rim[j].0, 42, strip[j]),
                (rim[i].0, 42, strip[i]),
            ],
        );
        add_quad(list, 1, [rim[j], inner[j], inner[i], rim[i]]);
        list.push((1, [lens[i], lens[j], (94, 75, 87)]));
    }
    check_edges(&list[start..], &[(81, 83), (83, 85), (85, 87), (87, 81)]);
}
// Reuse the four flat-side corners of each hexagonal hinge. A separate
// texture chart on each end prevents the cap from sampling the side strip.
fn hinge(list: &mut Vec<(u8, Face)>, base: u16) {
    let start = list.len();
    let bottom = [9, 8, 6, 1];
    let top = [11, 5, 3, 2];
    let uv = [(19, 32), (19, 25), (30, 25), (30, 32)];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let (u, v) = if i % 2 == 0 { (81, 72) } else { (89, 64) };
        add_quad(
            list,
            0,
            [
                (base + bottom[i], u, 213),
                (base + bottom[j], v, 213),
                (base + top[j], v, 193),
                (base + top[i], u, 193),
            ],
        );
    }
    add_quad(
        list,
        0,
        [0, 1, 2, 3].map(|k| (base + top[k], uv[k].0, uv[k].1)),
    );
    add_quad(
        list,
        0,
        [3, 2, 1, 0].map(|k| (base + bottom[k], uv[k].0, 57 - uv[k].1)),
    );
    check_edges(&list[start..], &[]);
}
fn main() {
    let bytes = fs::read(format!("{ROOT}/artigli.psxmdl")).unwrap();
    let m = Model::from_bytes(&bytes).unwrap();
    assert_eq!(
        (
            m.vertex_count(),
            m.face_count(),
            m.part_count(),
            bytes.len()
        ),
        (410, 457, 22, 9355)
    );
    let parts = 28 + 4 * m.joint_count() as usize + 8 * m.material_count() as usize;
    let vertices = parts + 16 * 22;
    let mut faces = vec![];
    let mut out = bytes[..vertices].to_vec();
    for i in 0..22 {
        let p = m.part(i).unwrap();
        let start = faces.len();
        for f in p.first_face()..p.first_face() + p.face_count() {
            match f {
                112 => optic(&mut faces),
                180 => hinge(&mut faces, 132),
                310 => hinge(&mut faces, 268),
                113..=151 | 181..=199 | 311..=329 => (),
                // Internal actuator and small secondary wrist hardware.
                174..=179 | 255..=266 | 268..=269 => (),
                _ => faces.push((
                    m.face_palette_bank(f).unwrap(),
                    m.face(f)
                        .unwrap()
                        .corners
                        .map(|c| (c.vertex_index, c.uv.0, c.uv.1)),
                )),
            }
        }
        put(&mut out, parts + i as usize * 16 + 6, start as u16);
        put(
            &mut out,
            parts + i as usize * 16 + 8,
            (faces.len() - start) as u16,
        );
    }
    let used: BTreeSet<_> = faces.iter().flat_map(|(_, t)| t.map(|c| c.0)).collect();
    let mut order = vec![];
    let mut ids = [u16::MAX; 410];
    for i in 0..22 {
        let p = m.part(i).unwrap();
        let start = order.len();
        for v in p.first_vertex()..p.first_vertex() + p.vertex_count() {
            if !used.contains(&v) {
                continue;
            }
            let o = vertices + v as usize * 8;
            ids[v as usize] = order.len() as u16;
            order.push(v);
            out.extend(&bytes[o..o + 8]);
        }
        put(&mut out, parts + i as usize * 16 + 2, start as u16);
        put(
            &mut out,
            parts + i as usize * 16 + 4,
            (order.len() - start) as u16,
        );
    }
    let mut banks = vec![0u8; faces.len().div_ceil(4)];
    for (i, (bank, t)) in faces.iter().enumerate() {
        banks[i / 4] |= bank << (2 * (i % 4));
        for &(id, u, v) in t {
            out.extend(ids[id as usize].to_le_bytes());
            out.extend([u, v]);
        }
    }
    out.extend(banks);
    let len = (out.len() - 12) as u32;
    out[8..12].copy_from_slice(&len.to_le_bytes());
    put(&mut out, 16, order.len() as u16);
    put(&mut out, 18, faces.len() as u16);
    let dst = Model::from_bytes(&out).unwrap();
    for (i, (bank, t)) in faces.iter().enumerate() {
        assert_eq!(dst.face_palette_bank(i as u16), Some(*bank));
        assert_eq!(
            dst.face(i as u16).unwrap().corners.map(|c| (
                order[c.vertex_index as usize],
                c.uv.0,
                c.uv.1
            )),
            *t
        );
    }
    let mut frames = 0;
    for clip in [
        "../default/assets/animations/mantis_combat/charge_volley",
        "assets/animations/light_stalk_v2/idle",
        "assets/animations/light_walk_v5/walk",
        "assets/animations/light_motion_v1/run",
        "assets/animations/light_motion_v1/turn",
        "assets/animations/light_motion_v1/alert",
        "assets/animations/light_directional_v1/strafe_left",
        "assets/animations/light_directional_v1/strafe_right",
        "assets/animations/light_death_v2/death",
        "assets/animations/light_hit_v1/hit",
        "assets/animations/light_directional_v1/walk_backward",
        "assets/animations/light_reaction_v1/stun",
        "assets/animations/light_heavy_v1/heavy",
        "assets/animations/light_attack_v2/strike",
        "assets/animations/knockdown_v1/light_knockdown",
        "assets/animations/knockdown_v1/light_dash_left",
        "assets/animations/knockdown_v1/light_dash_right",
    ] {
        let b = fs::read(format!("projects/cortex-cleft/{clip}.psxanim")).unwrap();
        let anim = Animation::from_bytes(&b).unwrap();
        for frame in 0..anim.frame_count() {
            frames += 1;
            let old = skin(m, anim, frame);
            let new = skin(dst, anim, frame);
            for (i, &v) in order.iter().enumerate() {
                assert_eq!(old[v as usize], new[i]);
            }
            for (i, (_, t)) in faces.iter().enumerate() {
                let n = normal(t.map(|c| old[c.0 as usize]));
                assert!(dot(n, n) > 0., "{clip} frame {frame} face {i}");
            }
        }
    }
    assert_eq!(frames, 724);
    println!(
        "{} vertices, {} faces, {} bytes, {frames} poses",
        order.len(),
        faces.len(),
        out.len()
    );
    fs::write(format!("{ROOT}/artigli-cleft.psxmdl"), out).unwrap();
}
