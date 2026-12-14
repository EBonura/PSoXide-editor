//! Generate a separate, grid-only sorting station from the rib kit.
//! Run from the editor root. The default validates a fresh generation in
//! memory. Pass --write to replace the editable prototype after a good cook.
use psxed_project::{
    grid::{
        bands::{Anchor, BandSet},
        tree::{edge_overrides::leaf_edge_key, ops::subdivide_all_to},
        GridRoom, GridSurface, WallEdge,
    },
    NodeKind, ProjectDocument, ResourceId, Scene,
};
#[path = "sorting/route.rs"]
mod route;
#[path = "sorting/tiles.rs"]
mod tiles;
use std::path::Path;

fn mat(id: u16) -> Option<ResourceId> {
    Some(ron::from_str(&format!("({id})")).unwrap())
}
fn pos(x: f32, y: f32, z: f32) -> [f32; 3] {
    [1280. * x, y * 1.25, 1280. * z]
}
fn light(
    s: &mut Scene,
    name: &str,
    x: f32,
    y: f32,
    z: f32,
    color: [u8; 3],
    intensity: f32,
    radius: f32,
) {
    let id = s.add_node(
        s.root,
        name,
        NodeKind::PointLight {
            color,
            intensity,
            radius,
        },
    );
    s.node_mut(id).unwrap().transform.translation = pos(x, y, z);
}

fn shape(r: &mut GridRoom, [roller, casing, guard, shutter, fault]: [ResourceId; 5]) {
    r.ambient = [40, 47, 61];
    let keys: Vec<_> = r
        .leaves()
        .filter(|(k, _)| {
            let [x, z] = k.cell();
            (98..105).contains(&x) && (3..9).contains(&z)
        })
        .map(|(k, _)| k)
        .collect();
    subdivide_all_to(r, &keys, 3);
    let mut steel = BandSet::single("Press / recessed trim", mat(236));
    steel.insert_line(0, Anchor::Bottom(256));
    steel.insert_line(1, Anchor::Top(320));
    steel.set_band_material(0, mat(358));
    steel.set_band_material(2, Some(guard));
    steel.bands[2].uv.mode = psxed_project::face_uv::UvMode::Fit {
        repeats_q4: [16, 16],
    };
    let band = r.band_sets.len() as u8;
    r.band_sets.push(steel);
    let seam = r.band_sets.len() as u8;
    for (j, name) in ["Intake / west", "Intake / shutters", "Intake / east"]
        .into_iter()
        .enumerate()
    {
        let mut b = BandSet::single(name, mat(358));
        for (i, height) in [64, 640, 1792, 2048, 3072, 3456].into_iter().enumerate() {
            assert!(b.insert_line(i, Anchor::Abs(height)));
            let strip = &mut b.bands[i + 1];
            strip.material = match i {
                1 | 3 if j == 1 => Some(shutter),
                1 | 3 => Some(fault),
                5 => mat(358),
                _ => mat(238),
            };
            if i == 1 || i == 3 {
                // Four physical faces share one continuous seam.
                let shutter_face = j == 1;
                strip.uv.mode = psxed_project::face_uv::UvMode::Fit {
                    repeats_q4: if shutter_face { [16, 16] } else { [8, 8] },
                };
                if !shutter_face {
                    strip.uv.offset_texels =
                        [if j == 0 { 0 } else { 32 }, if i == 1 { 32 } else { 0 }];
                }
            }
        }
        r.band_sets.push(b);
    }
    // A paired stepped throat narrows into the receiving bed. All dimensions
    // below are half sectors measured from its centreline and north edge.
    let leaves: Vec<_> = r.leaves().map(|(k, _)| k).collect();
    for k in leaves {
        let [x, z] = k.cell();
        let a = (k.x + k.edge_clicks() / 2 - 406).abs() / 2;
        let row = k.z / 2 - 6;
        let sec = r.leaf_mut(k).unwrap();
        if (98..105).contains(&x) && (3..9).contains(&z) {
            let (h, m) = match (a, row) {
                (0, 0) => (5376, 238),
                (1, 0..=1) => (4608, 358),
                (2, 0..=1) => (3328, 238),
                (0, 1..=7) | (1, 2..=7) => (-384, 239),
                (0..=1, 8) => (-192, 358),
                (2, 2..=7) => (128, 238),
                (3..=4, 0..=1) => (5760, 358),
                (3..=4, 2..=3) => (2816, 238),
                (3..=4, 4..=5) => (1536, 358),
                (3..=4, 6..=7) => (768, 238),
                (5, 0..=3) => (768, 358),
                (5, 4..=7) => (128, 238),
                (6, 0..=7) => (-128, 239),
                (2..=4, 8) => (192, 358),
                _ => (0, 237),
            };
            let tile = match (m, a) {
                (239, 0..=1) => Some(roller),
                (358 | 238, 3..=4) => Some(casing),
                _ => mat(m),
            };
            let mut floor = GridSurface::flat(h, tile);
            if tile == Some(roller) {
                floor.tri_a.uv.offset_texels[0] = 16;
            }
            if (3..=4).contains(&a) && row % 2 == 1 && row < 8 {
                floor.heights = [h, h, h - 384, h - 384];
            }
            sec.set_ground_floor(Some(floor));
            sec.set_ground_wall_material(mat(236));
            if h >= 768 {
                for e in [WallEdge::South, WallEdge::East, WallEdge::West] {
                    r.edge_overrides.edit(leaf_edge_key(k, e), |o| {
                        o.band_set = Some(if a < 2 && row < 2 {
                            seam + if a == 1 {
                                1
                            } else if k.x < 406 {
                                0
                            } else {
                                2
                            }
                        } else {
                            band
                        })
                    });
                }
            }
        }
        let sec = r.leaf_mut(k).unwrap();
        // Twin overhead guide rails, dropped from the existing ceiling.
        if (3..10).contains(&z) && (100..103).contains(&x) {
            let h = if a == 2 {
                if row < 4 {
                    5632
                } else {
                    6784
                }
            } else if a == 1 {
                7552
            } else {
                8320
            };
            sec.set_ground_ceiling(Some(GridSurface::flat(
                h,
                mat(if a == 2 { 238 } else { 239 }),
            )));
        }
        if (94..98).contains(&x) && (3..6).contains(&z) {
            let h = if x % 2 == 0 && z == 3 {
                2560
            } else if z == 3 {
                384
            } else {
                0
            };
            sec.set_ground_floor(Some(GridSurface::flat(
                h,
                mat(if h > 0 { 358 } else { 237 }),
            )));
            sec.set_ground_wall_material(mat(239));
        }
        if (94..107).contains(&x) && z == 9 {
            sec.set_ground_floor(Some(GridSurface::flat(-128, mat(239))));
        }
    }
}

fn station() -> Result<ProjectDocument, String> {
    let mut p = ProjectDocument::load_from_path("projects/rib-room-h/project.ron")
        .map_err(|e| e.to_string())?;
    p.name = "Cortex Ignition / Sorting Station".into();
    let eye = [119680, 7296, 15680];
    let aim = [129920, 1664, 8320];
    let (yaw, pitch) = psxed_mcp::shot::heading_toward(eye, aim)?;
    p.editor_camera.orbit_target = aim;
    p.editor_camera.orbit_radius = 13811;
    p.editor_camera.orbit_yaw_q12 = yaw;
    p.editor_camera.orbit_pitch_q12 = pitch;
    let intake = tiles::register(&mut p);
    let s = p.active_scene_mut();
    let nodes: Vec<_> = s
        .nodes()
        .iter()
        .filter(|n| n.parent == Some(s.root))
        .map(|n| (n.id, n.name.clone()))
        .collect();
    for (id, n) in nodes {
        let dest = match n.as_str() {
            "Aletha (Player)" => pos(101.5, -64., 9.75),
            "Fragment sprint" => pos(101.5, -384., 6.25),
            "Fragment dash" => pos(91.5, 3584., 7.),
            "Tunnel checkpoint" => pos(103.5, 0., 11.5),
            _ if n.starts_with("Sort ") => {
                if let NodeKind::PointLight { intensity, .. } = &mut s.node_mut(id).unwrap().kind {
                    *intensity *= if n.contains("floor key") { 0.32 } else { 0.74 };
                }
                continue;
            }
            _ => {
                s.remove_node(id);
                continue;
            }
        };
        s.node_mut(id).unwrap().transform.translation = dest;
    }
    let w = s.world.grid_mut().ok_or("missing grid")?;
    let idx = w
        .rooms
        .iter()
        .position(|r| r.name == "Sorting hall")
        .ok_or("missing Sorting hall")?;
    let hall = w.rooms.remove(idx);
    w.rooms = vec![hall];
    w.mesh_assets.clear();
    shape(&mut w.rooms[0], intake);
    route::connect(w, 0)?;
    for z in [5.25, 8.75] {
        light(
            s,
            "West / threshold",
            84.75,
            4352.,
            z,
            [255, 221, 185],
            1.2,
            2.35,
        );
    }
    light(s, "West / elbow", 81., 6280., 7., [194, 216, 255], 1.5, 3.5);
    light(s, "West / slit", 81., 5100., 0.7, [44, 145, 255], 2.4, 3.6);
    for x in [100.75, 102.25] {
        light(
            s,
            "Fault / lower spill",
            x,
            620.,
            5.4,
            [34, 137, 255],
            2.55,
            2.5,
        );
        light(
            s,
            "Fault / upper spill",
            x,
            2700.,
            3.65,
            [47, 142, 255],
            1.9,
            2.8,
        );
    }
    light(
        s,
        "Press / pilot",
        101.5,
        1640.,
        4.45,
        [43, 145, 255],
        4.2,
        3.1,
    );
    light(
        s,
        "Press / lintel",
        101.5,
        4992.,
        5.75,
        [176, 221, 255],
        2.6,
        4.5,
    );
    light(
        s,
        "Intake / mouth",
        101.5,
        600.,
        7.3,
        [95, 207, 255],
        1.8,
        2.7,
    );
    light(
        s,
        "Stair / amber",
        100.25,
        1100.,
        11.6,
        [255, 154, 65],
        1.9,
        3.0,
    );
    light(
        s,
        "Stair / top",
        93.25,
        4400.,
        11.5,
        [255, 183, 98],
        1.6,
        2.8,
    );
    Ok(p)
}

fn main() -> Result<(), String> {
    let mut root = Path::new("projects/cortex-sorting");
    let write = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [arg] if arg == "--write" => true,
        [arg] if arg == "--worklight" => {
            root = Path::new("projects/cortex-worklight");
            true
        }
        [arg, dir] if arg == "--swatches" => return tiles::swatches(Path::new(dir)),
        _ => return Err("usage: sorting-hall [--write | --worklight | --swatches DIR]".into()),
    };
    let mut p = station()?;
    if root.ends_with("cortex-worklight") {
        worklight(&mut p);
    }
    tiles::bake(root, write)?;
    if root.ends_with("cortex-worklight") {
        tiles::service_plate(root)?;
    }
    let report = psxed_mcp::grid::read::cook_check(&p, root);
    println!("{report}");
    if !report.starts_with("cook: OK") {
        return Err("station cook failed".into());
    }
    if write {
        p.save_to_path(root.join("project.ron"))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[test]
fn station_uses_only_grid_architecture() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let p =
        ProjectDocument::load_from_path(root.join("projects/cortex-sorting/project.ron")).unwrap();
    let w = p.active_scene().world.grid().unwrap();
    assert_eq!(w.rooms.len(), 1);
    assert!(
        w.mesh_assets.is_empty() && w.rooms[0].meshes.is_empty() && w.rooms[0].planes.is_empty()
    );
}

// The lit side of a rib faces the service lane. Leave its back in cool
// skylight. Keep the light count and the geometry identical to the baseline.
fn worklight(p: &mut ProjectDocument) {
    p.name = "Cortex Ignition / Worklight study".into();
    let s = p.active_scene_mut();
    let ids: Vec<_> = s.nodes().iter().map(|n| n.id).collect();
    for id in ids {
        let node = s.node_mut(id).unwrap();
        let n = node.name.as_str();
        let NodeKind::PointLight {
            color,
            intensity,
            radius,
            ..
        } = &mut node.kind
        else {
            continue;
        };
        let (rgb, gain, reach) = if n.starts_with("West") {
            continue;
        } else if n.contains("wash") {
            ([184, 205, 215], 0.68, 1.)
        } else if n.contains("low 0") {
            ([255, 207, 143], 1.75, 0.91)
        } else if n.contains("low 1") {
            if n == "Sort rib 2 low 1" {
                node.transform.translation = pos(103.6, 1550., 8.);
                ([180, 206, 210], 2.6, 0.63)
            } else {
                ([165, 193, 208], 0.48, 1.)
            }
        } else if n.contains("foot") {
            ([255, 211, 157], 1.22, 0.88)
        } else if n.starts_with("Fault") || n.ends_with("pilot") {
            ([75, 162, 236], 0.92, 0.81)
        } else if n.ends_with("lintel") {
            node.transform.translation = pos(99.25, 2830., 7.15);
            ([255, 190, 133], 1.08, 0.88)
        } else if n.ends_with("mouth") {
            ([151, 198, 214], 0.72, 0.91)
        } else if n.starts_with("Stair") {
            ([255, 164, 78], 0.91, 0.94)
        } else {
            ([240, 225, 203], 0.72, 1.)
        };
        *color = rgb;
        *intensity *= gain;
        *radius *= reach;
    }
}
