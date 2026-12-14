//! The Weigh House pressings. Native PS1 CLUT indices, no shared asset edits.
use psxed_project::{face_uv::UvMode, ProjectDocument, ResourceData};
use std::path::Path;
type Pixel = fn(i32, i32) -> u8;
// Blue-black oxide, satin steel, chalk paint, iron primer.
const METAL: [[u8; 3]; 16] = [
    [8, 12, 17],
    [16, 22, 28],
    [26, 34, 42],
    [36, 45, 54],
    [49, 59, 68],
    [62, 73, 82],
    [77, 87, 96],
    [91, 102, 111],
    [105, 117, 126],
    [121, 132, 139],
    [139, 149, 155],
    [156, 167, 172],
    [184, 195, 196],
    [216, 222, 213],
    [110, 75, 46],
    [205, 151, 77],
];
fn noise(x: i32, y: i32) -> i32 {
    let a = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0xb5026f5b);
    let b = (a ^ (a >> 14)).wrapping_mul(0x85ebca6b);
    (b >> 24) as i32
}
// Pitting concentrates in the joints. A few longer drag marks run with traffic.
fn patina(x: i32, y: i32, value: i32, edge: i32) -> u8 {
    let p = noise(x, y);
    let grain = noise(x / 5, y / 4) + noise(x / 11, y / 9) + noise(x, y / 9);
    let shift = if p < 5 || grain < 140 {
        -1
    } else if p > 249 || grain > 630 {
        1
    } else {
        0
    };
    let oil = if edge < 3 && p + noise(x / 4, y / 4) < 250 {
        1
    } else {
        0
    };
    (value + shift - oil).clamp(1, 12) as u8
}
fn sink(x: i32, y: i32) -> Option<u8> {
    match x * x + y * y {
        0..=1 => Some(if y < 0 { 8 } else { 3 }),
        2..=5 => Some(if y > 0 { 11 } else { 2 }),
        _ => None,
    }
}
fn plate(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    let d = a.min(b).min(a + b - 6);
    if d < 0 {
        return 3;
    }
    if d == 0 {
        return if x < 2 || y < 2 { 4 } else { 6 };
    }
    if d == 1 {
        return if y == 1 || x == 1 { 12 } else { 7 };
    }
    if let Some(v) = sink(a - 6, b - 6) {
        return v;
    }
    if (26..38).contains(&x) && (3..6).contains(&b) {
        return if b == 5 {
            11
        } else if (28..36).contains(&x) {
            3
        } else {
            7
        };
    }
    if (a == 9 || a == 12) && (13..50).contains(&y) && noise(x, y / 4) > 153 {
        return 8;
    }
    let wear = if a > 15 && a < 24 && noise(x, y / 11) > 179 {
        1
    } else {
        0
    };
    patina(x, y, if a < 4 || b < 4 { 8 } else { 9 + wear }, d - 1)
}
// Steel rail, black gaskets and a removable inspection strip on either side.
fn rail(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    if a < 11 {
        if b == 0 {
            return 2;
        }
        if let Some(v) = sink(a - 6, b - 7) {
            return v;
        }
        if (3..6).contains(&a) && (14..50).contains(&y) && noise(x, y) > 30 {
            return 12;
        }
        return patina(x, y, if a == 1 { 10 } else { 6 }, a);
    }
    if a < 17 {
        return [3, 1, 2, 1, 4, 9][(a - 11) as usize];
    }
    if a < 25 {
        let t = y % 8;
        return if t < 4 {
            1
        } else if t == 4 {
            5
        } else if t == 7 {
            7
        } else {
            3
        };
    }
    if a < 28 {
        return [1, 2, 4][(a - 25) as usize];
    }
    patina(
        x,
        y,
        if x == 28 {
            12
        } else if x == 35 {
            5
        } else {
            9
        },
        6,
    )
}
// Rolled pressure shell. Cut off the corners before beveling, and recess
// the centre. The drain slots sit under a projecting upper lip.
fn shell(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    let d = (a - 5).min(b - 4).min(a + b - 15);
    if d < 0 {
        if let Some(v) = sink(a - 4, b - 4) {
            return v.min(7);
        }
        return match a.min(b) {
            0 => 1,
            1 => {
                if x == 1 || y == 1 {
                    6
                } else {
                    3
                }
            }
            _ => patina(x, y, 4, 3),
        };
    }
    let lit = x > 32 && a <= b + 2 || y > 32 && b < a + 2;
    if d < 5 {
        return [
            1,
            if lit { 7 } else { 2 },
            if lit { 5 } else { 2 },
            1,
            if lit { 2 } else { 5 },
        ][d as usize];
    }
    if (15..49).contains(&x) && (43..51).contains(&y) {
        return match y {
            43 => 1,
            44 => 6,
            50 => 5,
            _ => {
                if x % 6 < 2 {
                    3
                } else {
                    1
                }
            }
        };
    }
    if (a == 12 || a == 15) && (20..39).contains(&y) {
        return if a == 12 { 2 } else { 4 };
    }
    if (25..39).contains(&x) && (12..15).contains(&y) {
        return if y == 14 { 5 } else { 2 };
    }
    patina(x, y, if y < 19 { 3 } else { 4 }, d - 4)
}
// Twin folded returns on the load-bearing uprights. Keep the centre
// free of repeating fasteners so narrow vertical faces can crop it.
fn upright(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    let lit = x < 32;
    if a < 4 {
        return [1, 2, 6, 4][a as usize];
    }
    if a < 12 {
        if let Some(v) = sink(a - 7, b - 7) {
            return v;
        }
        return patina(x, y, if b < 2 { 2 } else { 5 }, 4);
    }
    if a < 17 {
        return [1, 1, if lit { 9 } else { 4 }, 6, 4][(a - 12) as usize];
    }
    if b < 2 {
        return if y == 1 { 7 } else { 2 };
    }
    if (23..41).contains(&x) && (8..15).contains(&y) {
        if y == 8 || y == 14 {
            return 2;
        }
        return if (x + y / 2) % 8 < 4 && noise(x, y) > 28 {
            14
        } else {
            3
        };
    }
    patina(x, y, if lit { 5 } else { 4 }, a - 16)
}
fn flange(x: i32, y: i32) -> u8 {
    let b = y.min(63 - y);
    if let Some(v) = sink(x.min(63 - x) - 7, b - 11) {
        return v;
    }
    if (21..43).contains(&y) {
        if x % 8 < 2 {
            return 2;
        }
        return if x % 8 == 2 {
            7
        } else if x % 8 == 7 {
            3
        } else {
            4
        };
    }
    match b {
        0..=1 => 1,
        2 => 10,
        3..=5 => 6,
        6 | 16 => 3,
        17..=18 => 8,
        19..=20 => 2,
        _ => patina(x, y, 5, b),
    }
}
fn web(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    if let Some(v) = sink(a - 6, b - 6) {
        return v;
    }
    if a < 10 {
        return [1, 7, 4, 4, 4, 4, 4, 4, 3, 1][a as usize];
    }
    let d = (a - 10).min(b - 2).min(a + b - 20);
    if d < 0 {
        return 3;
    }
    if d <= 3 {
        return [2, 1, 6, 4][d as usize];
    }
    if (18..46).contains(&x) && (14..50).contains(&y) {
        return match y % 6 {
            0 => 6,
            1 | 2 => 4,
            3 => 2,
            _ => 1,
        };
    }
    patina(x, y, 4, d)
}
// A long runner buffed by the carriers. Let the brushed bands pass
// through the joint rather than adding four more corner fasteners.
fn runner(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    if a < 3 {
        return [2, 5, 11][a as usize];
    }
    if a < 10 {
        if let Some(v) = sink(a - 6, y - 32) {
            return v;
        }
        if a == 9 {
            return 4;
        }
        return patina(x, y, 6, a);
    }
    if a < 13 && noise(x, y) > 26 {
        return if a == 10 { 7 } else { 12 };
    }
    let streak = noise(x, y / 16);
    let steel = match a {
        14..=22 if streak > 35 => 10,
        23..=25 if streak < 113 => 7,
        _ => 9,
    };
    if (y == 0 || y == 63) && a > 12 {
        return if y == 0 { 6 } else { 10 };
    }
    patina(x, y, steel, a - 10)
}
// One quadrant of a recessed load cell. Mirroring across the two axes
// gives a 128 px tread in the space of one 64 px texture.
fn scale(x: i32, y: i32) -> u8 {
    let (u, v) = (63 - x, 63 - y);
    let r = u * u + v * v;
    if let Some(val) = sink(x - 8, y - 8) {
        return val;
    }
    if x.min(y) < 3 {
        return [2, 6, 10][x.min(y) as usize];
    }
    let d = u.min(v);
    let value = match r {
        0..=120 => 5,
        121..=180 => 11,
        181..=255 => 2,
        256..=1599 if d < 2 => 4,
        256..=1599 => 8,
        1600..=1799 => 10,
        1800..=2115 => {
            if d < 4 {
                12
            } else {
                3
            }
        }
        2116..=2399 => {
            if (u - v).abs() < 3 {
                15
            } else {
                7
            }
        }
        2400..=2808 => {
            if d < 2 {
                2
            } else {
                11
            }
        }
        2809..=3024 => 3,
        3025..=3363 => {
            if d % 8 < 2 {
                9
            } else {
                5
            }
        }
        3364..=3600 => 2,
        _ => 7,
    };
    if value == 15 {
        return value;
    }
    patina(x, y, value as i32, 5)
}
pub fn finish(p: &mut ProjectDocument, root: &Path) -> Result<(), String> {
    let mut ids = Vec::new();
    for (source, name, draw) in [
        ("Grey plate", "deck", plate as Pixel),
        ("Lip steel", "rail", rail),
        ("Black panel", "shell", shell),
        ("Rib flange", "sill", flange),
        ("Rib web", "vent", web),
        ("Rib side", "upright", upright),
        ("", "runner", runner),
        ("", "scale", scale),
    ] {
        let id = if source.is_empty() {
            p.add_resource(
                format!("Weigh House / {name}"),
                ResourceData::Material(psxed_project::MaterialResource::opaque(None)),
            )
        } else {
            let label = format!("SF / {source}");
            p.resources
                .iter()
                .find(|r| r.name == label)
                .ok_or_else(|| format!("missing {source}"))?
                .id
        };
        ids.push(id);
        let r = p.resource_mut(id).ok_or("missing material")?;
        let ResourceData::Material(m) = &mut r.data else {
            return Err(source.into());
        };
        let path = format!("level_textures/intake_{name}.psxt");
        let indices: Vec<_> = (0..4096).map(|i| draw(i % 64, i / 64)).collect();
        let bytes = psxed_tex::encode_indexed_psxt(
            64,
            64,
            psxed_tex::PsxtDepth::Bit4,
            &indices,
            &METAL,
            false,
        )
        .map_err(|e| format!("{e:?}"))?;
        std::fs::write(root.join(&path), bytes).map_err(|e| e.to_string())?;
        m.psxt_path = Some(path);
        m.tint = [128; 3];
        r.name = format!("Weigh House / {name}");
    }
    let [deck, rail, shell, sill, vent, _, runner, scale] = ids[..] else {
        unreachable!()
    };
    for room in &mut p.active_scene_mut().world.grid_mut().unwrap().rooms {
        // A full rail belongs only on the sorting floor. Use plain folded steel for thin reveals.
        for band in room.band_sets.iter_mut().flat_map(|s| &mut s.bands) {
            if band.material == Some(rail) {
                band.material = Some(sill);
            }
            if band.material == Some(shell) {
                band.uv.mode = UvMode::world(32);
            }
        }
        let keys: Vec<_> = room.leaves().map(|(k, _)| k).collect();
        for key in keys {
            let [x, z] = key.cell();
            let Some(f) = room.leaf_mut(key).unwrap().ground_floor_mut() else {
                continue;
            };
            for tri in std::iter::once(&mut f.tri_a).chain(f.tri_b.iter_mut()) {
                if matches!(x, 10 | 11) && matches!(z, -10 | -9) {
                    tri.material = Some(scale);
                    tri.uv.mode = UvMode::fit(1, 1);
                    tri.uv.flip = [x == 11, z == -9];
                } else if x == 10 && (7..23).contains(&z) {
                    tri.material = Some(runner);
                    tri.uv.mode = UvMode::world(64);
                    tri.uv.flip = [false, z % 2 == 0];
                } else if matches!(x, 9 | 12) && (-14..=-4).contains(&z) {
                    tri.material = Some(rail);
                } else if (4..=6).contains(&z) || (23..=25).contains(&z) {
                    if (2..19).contains(&x) {
                        tri.material = Some(if matches!(z, 4 | 25) { sill } else { deck });
                    }
                }
                if [deck, rail, sill, vent]
                    .iter()
                    .any(|&id| tri.material == Some(id))
                {
                    tri.uv.mode = UvMode::world(64);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn tiles_fit_one_opaque_clut() {
    for tile in [
        plate as Pixel,
        rail,
        shell,
        flange,
        web,
        upright,
        runner,
        scale,
    ] {
        for i in 0..4096 {
            let colour = METAL[tile(i % 64, i / 64) as usize];
            assert!(colour.iter().any(|&v| v >= 8));
        }
    }
}
