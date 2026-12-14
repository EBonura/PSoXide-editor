//! Bake the Cleft gameplay variant from the full Prism PSMD v4.
#[allow(dead_code)]
#[path = "retouch.rs"]
mod study;
use psx_asset::{Animation, Model};
use std::{collections::BTreeMap, fs};
use study::{dot, normal, point, skin};
const ROOT: &str = "assets/models/cortex-characters";
// Ordered edge contractions on the Prism rig. Each pair keeps the second
// vertex and its authored weights. The skirt, leg shafts, outer mask and
// ten fingertip vertices stay intact. Never move a corner across joints.
const EDGES: &[(u16, u16)] = &[
    // Forearms
    (185, 187),
    (231, 233),
    (183, 184),
    (229, 230),
    (181, 186),
    (227, 232),
    (179, 180),
    (225, 226),
    (178, 187),
    (224, 233),
    (182, 184),
    (228, 230),
    // Crown and throat
    (130, 131),
    (150, 148),
    (132, 147),
    (149, 143),
    // Shoe tips and insteps
    (58, 57),
    (61, 60),
    (57, 60),
    (85, 84),
    (88, 87),
    (84, 87),
    (62, 63),
    (89, 90),
    (65, 66),
    (92, 93),
    // Palm interiors
    (192, 190),
    (238, 236),
    (194, 195),
    (240, 241),
    (196, 189),
    (242, 235),
    // Waist
    (105, 102),
    (108, 115),
    (110, 114),
    (106, 104),
    (95, 104),
    (100, 102),
    (111, 114),
    (113, 114),
    (98, 102),
    (99, 103),
    (101, 104),
    // Upper arms
    (176, 177),
    (222, 223),
    (171, 168),
    (174, 175),
    (217, 214),
    (220, 221),
    (172, 173),
    (218, 219),
];
fn put(b: &mut [u8], i: usize, x: u16) {
    b[i..i + 2].copy_from_slice(&x.to_le_bytes());
}
fn tri(m: Model, i: u16) -> [u16; 3] {
    m.face(i).unwrap().corners.map(|c| c.vertex_index)
}
fn main() {
    let bytes = fs::read(format!("{ROOT}/aletha-prism.psxmdl")).unwrap();
    let m = Model::from_bytes(&bytes).unwrap();
    assert_eq!(
        (
            m.vertex_count(),
            m.face_count(),
            m.part_count(),
            bytes.len()
        ),
        (249, 486, 26, 8380)
    );
    let parts = 28 + 4 * m.joint_count() as usize + 8 * m.material_count() as usize;
    let vertices = parts + 16 * 26;
    let faces = vertices + 249 * 8;
    let mut joint = [0; 249];
    for i in 0..26 {
        let p = m.part(i).unwrap();
        for k in p.first_vertex()..p.first_vertex() + p.vertex_count() {
            joint[k as usize] = i;
        }
    }
    let mut map: Vec<_> = (0u16..249).collect();
    for &(x, y) in EDGES {
        assert_eq!(joint[x as usize], joint[y as usize]);
        assert_eq!((map[x as usize], map[y as usize]), (x, y));
        for v in &mut map {
            if *v == x {
                *v = y;
            }
        }
    }
    let mut out = bytes[..vertices].to_vec();
    let mut order = Vec::new();
    let mut ids = [u16::MAX; 249];
    for i in 0..26 {
        let p = m.part(i).unwrap();
        let start = order.len();
        for v in p.first_vertex()..p.first_vertex() + p.vertex_count() {
            if map[v as usize] != v {
                continue;
            }
            let o = vertices + 8 * v as usize;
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
    let mut source = Vec::new();
    let mut edges = BTreeMap::new();
    for i in 0..26 {
        let p = m.part(i).unwrap();
        let start = source.len();
        for f in p.first_face()..p.first_face() + p.face_count() {
            let original = tri(m, f);
            let t = original.map(|v| map[v as usize]);
            let [a, b, c] = t;
            if a == b || b == c || c == a {
                continue;
            }
            for (x, y) in [(a, b), (b, c), (c, a)] {
                *edges.entry((x, y)).or_insert(0) += 1;
            }
            let o = faces + 12 * f as usize;
            let mut face = bytes[o..o + 12].to_vec();
            for (k, v) in t.into_iter().enumerate() {
                let mask = u16::from_le_bytes([face[k * 4], face[k * 4 + 1]]) & 0xc000;
                put(&mut face, k * 4, mask | ids[v as usize]);
            }
            if original != t {
                let before = normal(original.map(|v| point(m, v)));
                let after = normal(t.map(|v| point(m, v)));
                let sign = dot(before, [2, 3, 6].map(|k| face[k] as i8 as f32)).signum();
                for (k, v) in [2, 3, 6].into_iter().zip(after) {
                    face[k] = (sign * 127. * v / dot(after, after).sqrt()).round() as i8 as u8;
                }
            }
            out.extend(face);
            source.push(f);
        }
        put(&mut out, parts + i as usize * 16 + 6, start as u16);
        put(
            &mut out,
            parts + i as usize * 16 + 8,
            (source.len() - start) as u16,
        );
    }
    for (&(a, b), &count) in &edges {
        assert_eq!((count, edges.get(&(b, a))), (1, Some(&1)), "edge {a}-{b}");
    }
    assert_eq!(source.len(), 486 - 2 * EDGES.len());
    let len = (out.len() - 12) as u32;
    out[8..12].copy_from_slice(&len.to_le_bytes());
    put(&mut out, 16, order.len() as u16);
    put(&mut out, 18, source.len() as u16);
    let dst = Model::from_bytes(&out).unwrap();
    // The skirt is part of the first rigid section. A reduction can pass
    // the orientation checks below while still losing a fold or a facet.
    let pelvis = m.part(0).unwrap();
    assert_eq!(dst.part(0), Some(pelvis));
    for i in pelvis.first_vertex()..pelvis.first_vertex() + pelvis.vertex_count() {
        assert_eq!(dst.vertex(i), m.vertex(i), "changed pelvis vertex {i}");
    }
    for i in pelvis.first_face()..pelvis.first_face() + pelvis.face_count() {
        // Faces joining the torso can change with the waist contractions.
        // Check the rigid skirt itself, including all its reflection words.
        let vertices = pelvis.first_vertex()..pelvis.first_vertex() + pelvis.vertex_count();
        if !tri(m, i).iter().all(|v| vertices.contains(v)) {
            continue;
        }
        let mut face = dst.face(i).unwrap();
        for corner in &mut face.corners {
            corner.vertex_index = order[usize::from(corner.vertex_index)];
        }
        assert_eq!(Some(face), m.face(i), "changed pelvis face {i}");
    }
    let mut frames = 0;
    for e in fs::read_dir(format!("{ROOT}/motion")).unwrap() {
        let path = e.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("psxanim") {
            continue;
        }
        let bytes = fs::read(&path).unwrap();
        let anim = Animation::from_bytes(&bytes).unwrap();
        for frame in 0..anim.frame_count() {
            frames += 1;
            let before = skin(m, anim, frame);
            let after = skin(dst, anim, frame);
            for (k, &v) in order.iter().enumerate() {
                assert_eq!(before[v as usize], after[k]);
            }
            for (k, &f) in source.iter().enumerate() {
                let old = normal(tri(m, f).map(|v| before[v as usize]));
                let new = normal(tri(dst, k as u16).map(|v| after[v as usize]));
                assert!(
                    dot(old, new) > 0.15 * (dot(old, old) * dot(new, new)).sqrt(),
                    "{path:?} frame {frame} face {f}"
                );
            }
        }
    }
    assert_eq!(frames, 1122);
    println!(
        "{} vertices, {} faces, {} bytes, {frames} poses",
        order.len(),
        source.len(),
        out.len()
    );
    let path = format!("{ROOT}/aletha-cleft.psxmdl");
    if std::env::args().nth(1).as_deref() == Some("--check") {
        assert!(
            fs::read(&path).unwrap() == out,
            "stale {path}, rebake from Prism"
        );
    } else {
        fs::write(path, out).unwrap();
    }
}
