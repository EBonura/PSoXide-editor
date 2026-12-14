//! Add the first traversable split in the monolith to a copy of the current
//! service galleries. The gallery's authored scene and textures stay intact.
#[path = "cleft/lining.rs"]
mod lining;
#[path = "cleft/north.rs"]
mod north;
#[path = "cleft/skyline.rs"]
mod skyline;
#[path = "cleft/spire.rs"]
mod spire;

fn main() -> Result<(), String> {
    let root = Path::new("projects/cortex-cleft");
    // Preserve edits made since the original Gallery fork.
    if std::env::args().nth(1).as_deref() == Some("--repair-entry") {
        let path = root.join("project.ron");
        let mut p = ProjectDocument::load_from_path(&path).map_err(|e| e.to_string())?;
        let room = p
            .active_scene_mut()
            .world
            .grid_mut()
            .and_then(|world| world.rooms.get_mut(3))
            .filter(|r| r.name == "The cleft" && r.origin == [7, -32])
            .ok_or("Expected the Cleft entrance")?;
        lining::join(room)?;
        return p.save_to_path(path).map_err(|e| e.to_string());
    }
    let mut p = ProjectDocument::load_from_path("projects/cortex-gallery/project.ron")
        .map_err(|e| e.to_string())?;
    // The Gallery drop tutorial uses an extra tether. Keep the shelf
    // in slot 1 so its authored sway and replay stay unchanged.
    let gallery_only = p
        .active_scene()
        .nodes()
        .iter()
        .find(|n| n.name == "Weigh House / strike crown" && matches!(n.kind, NodeKind::HookPoint))
        .map(|n| n.id);
    if let Some(id) = gallery_only {
        p.active_scene_mut().remove_node(id);
    }
    if p.active_scene().world.grid().map(|w| w.rooms.len()) != Some(3) {
        return Err("expected the three-room service galleries".into());
    }
    // Swap only the two source meshes baked by docs/cortex/model-study.
    // Preserve custom characters and the author's texture selection.
    for resource in &mut p.resources {
        if let ResourceData::Model(model) = &mut resource.data {
            if model.model_path == "../../assets/models/cortex-characters/aletha-prism.psxmdl" {
                model.model_path =
                    "../../assets/models/cortex-characters/aletha-cleft.psxmdl".into();
            } else if model.model_path == "../../assets/models/cortex-characters/artigli.psxmdl" {
                model.model_path =
                    "../../assets/models/cortex-characters/artigli-cleft.psxmdl".into();
            }
        }
    }
    let court = &p.active_scene().world.grid().unwrap().rooms[2];
    for x in 6..=8 {
        let Some(cell) = court.sector(x, 0) else {
            return Err(format!("Missing north sill at {x},0"));
        };
        if cell.ground_floor().is_none() || cell.ground_ceiling().is_none() {
            return Err(format!("Incomplete north sill at {x},0"));
        }
    }
    build(&mut p, root)?;
    north::install(&mut p, root)?;
    basalt_gate(&mut p)?;
    let s = p.active_scene_mut();
    // Slot 1 sways 64 runtime units either side of centre. After the hand
    // offset the feet span X 976..1104 inside the 960..1120 shelf.
    use psxed_project::{InteractableKind, NodeKind};
    let hook = s.add_node(s.root, "Assay shelf / fracture", NodeKind::HookPoint);
    let grip = &mut s.node_mut(hook).unwrap().transform;
    grip.translation = [16832., 6384., -35088.];
    grip.rotation_degrees[1] = 180.;
    let record = s.add_node(s.root, "Assay shelf / balance", NodeKind::Entity);
    s.node_mut(record).unwrap().transform.translation = [16640., 4880., -34560.];
    s.add_node(
        record,
        "Night shift record",
        NodeKind::Interactable {
            kind: InteractableKind::Message {
                title: "ASSAY 07".into(),
                body: "We sealed the ore at dusk. By dawn it weighed twice as much.".into(),
            },
            prompt: "READ".into(),
            radius: 1104,
            enabled: true,
        },
    );
    let witness = s.add_node(s.root, "West fin / witness", NodeKind::Entity);
    s.node_mut(witness).unwrap().transform.translation = [9600., 3280., -36480.];
    s.add_node(
        witness,
        "Last weigh ticket",
        NodeKind::Interactable {
            kind: InteractableKind::Message {
                title: "ASSAY 08".into(),
                body: "We took the ore off the scale. It still weighed twelve men.".into(),
            },
            prompt: "READ".into(),
            radius: 880,
            enabled: true,
        },
    );
    p.save_to_path(root.join("project.ron"))
        .map_err(|e| e.to_string())
}
use psxed_project::{
    grid::{GridPlane, GridRoom, GridSector, GridSurface, PlaneUvMode},
    MaterialResource, ProjectDocument, ResourceData,
};
use std::path::Path;

fn build(p: &mut ProjectDocument, root: &Path) -> Result<(), String> {
    let add = |p: &mut ProjectDocument, name: &str, path: &str| {
        p.add_resource(
            name,
            ResourceData::Material(MaterialResource::opaque(Some(path.into()))),
        )
    };
    let rock = add(p, "Arch / basalt", "basalt.psxt");
    // Fractured vertical basalt with sparse crystalline seams. Wrap both
    // axes so a riser can cross the texture window without a hard join.
    let mut grain = Vec::new();
    let noise = |x: i32, y: i32| {
        let n = (x as u32).wrapping_mul(0x93429c41) ^ (y as u32).wrapping_mul(0x8e3779b1);
        (n ^ (n >> 13)) as i32 & 31
    };
    for y in 0..64i32 {
        for x in 0..64i32 {
            let t = y as f64 * std::f64::consts::TAU / 64.;
            let shift = (3. * t.sin() + 1.6 * (3. * t).sin() + (7. * t).cos()) as i32;
            let cut = (x + shift + noise(y / 4, 7) / 14).rem_euclid(64);
            let facet = noise(cut / 5, 0) / 6 + 3;
            let fleck = noise(x, y);
            let band = (y + x / 3).rem_euclid(16);
            let k = match cut {
                10 if y < 42 && y > 7 => {
                    if fleck > 14 {
                        15
                    } else {
                        13
                    }
                }
                9 | 11 if y < 46 && y > 4 => 11 + fleck / 12,
                12..=14 if y < 36 && y > 16 => 10,
                38 if y > 36 => 11 + fleck / 10,
                _ if band == 0 || cut % 11 == 0 => 2,
                _ if cut % 11 == 1 => 9,
                _ => (facet + fleck / 10 - 1).clamp(1, 9),
            };
            grain.push(k as u8);
        }
    }
    let palette = [
        [6, 11, 22],
        [16, 21, 33],
        [23, 30, 42],
        [30, 38, 52],
        [37, 45, 58],
        [44, 53, 68],
        [55, 64, 78],
        [65, 74, 88],
        [81, 89, 103],
        [98, 108, 119],
        [29, 63, 102],
        [23, 74, 148],
        [19, 104, 185],
        [27, 143, 229],
        [74, 191, 250],
        [167, 235, 255],
    ];
    let bytes =
        psxed_tex::encode_indexed_psxt(64, 64, psxed_tex::PsxtDepth::Bit4, &grain, &palette, false)
            .map_err(|e| e.to_string())?;
    std::fs::write(root.join("basalt.psxt"), bytes).map_err(|e| e.to_string())?;
    // A polished cross-section of the Arch. Keep index zero unused on
    // the moving surface. Prop palettes reserve it for transparency.
    let mut face = Vec::with_capacity(4096);
    for y in 0..64i32 {
        for x in 0..64i32 {
            let dx = (x * 2 - 63).abs() / 2;
            let dy = (y * 2 - 63).abs() / 2;
            let edge = 31 - dx.max(dy);
            let chip = noise(x / 2, y / 3);
            let vein = (x + y / 5 + (y / 11)).rem_euclid(13);
            let grain = if vein == 0 && chip < 16 {
                -1
            } else if chip > 28 {
                1
            } else {
                0
            };
            let facet = dx * 2 + dy;
            let c = match () {
                _ if edge == 0 || edge == 3 => 1,
                _ if edge == 1 => {
                    if x < 4 || y < 4 {
                        8
                    } else {
                        4
                    }
                }
                _ if edge == 2 => 3,
                _ if dx >= 25 && dy < 25 => {
                    if dx == 25 {
                        1
                    } else {
                        4 + grain
                    }
                }
                _ if dx == 24 && dy < 25 => {
                    if x < 32 {
                        6
                    } else {
                        3
                    }
                }
                _ if dy >= 24 && dx < 11 => {
                    if dy == 24 {
                        8
                    } else {
                        2
                    }
                }
                _ if dx == 0 && dy <= 21 => {
                    if dy < 10 {
                        15
                    } else {
                        13
                    }
                }
                _ if dx == 1 && dy <= 20 => 11,
                _ if (16..=17).contains(&facet) => {
                    if y < 32 {
                        12
                    } else {
                        9
                    }
                }
                _ if facet < 16 => {
                    if x < 32 {
                        6 + grain
                    } else {
                        3 + grain
                    }
                }
                _ if facet <= 20 => 1,
                _ if facet <= 22 => {
                    if y < 32 {
                        4
                    } else {
                        8
                    }
                }
                _ if facet <= 32 => {
                    if x < 32 {
                        4 + grain
                    } else {
                        5 + grain
                    }
                }
                _ if facet == 34 || facet == 35 => 2,
                _ if dy == 23 && dx < 6 => 10,
                _ if dx == 20 && dy < 10 => 7,
                _ => 3 + grain,
            };
            face.push(c as u8);
        }
    }
    let cut_palette = [
        [0, 0, 0],
        [5, 9, 16],
        [8, 13, 21],
        [10, 16, 26],
        [14, 21, 33],
        [19, 28, 42],
        [25, 36, 52],
        [33, 47, 64],
        [48, 66, 84],
        [49, 85, 112],
        [51, 104, 146],
        [28, 80, 126],
        [65, 151, 186],
        [84, 196, 228],
        [135, 225, 244],
        [187, 249, 255],
    ];
    let bytes = psxed_tex::encode_indexed_psxt(
        64,
        64,
        psxed_tex::PsxtDepth::Bit4,
        &face,
        &cut_palette,
        true,
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(root.join("counterweight.psxt"), bytes).map_err(|e| e.to_string())?;
    add(p, "Cleft / cut stone", "counterweight.psxt");
    // Keep this study inside the four-room pool while retaining the source clips.
    p.animation_track_budget_units = 34;
    let (colors, pixels) = skyline::paint();
    // The grid rebases each face at 64 texels. Four native tiles keep
    // the whole painted 128-square horizon and limit affine distortion.
    let mut tiles = Vec::new();
    for row in 0..2 {
        for col in 0..2 {
            let mut tile = Vec::with_capacity(4096);
            for y in row * 64..row * 64 + 64 {
                let start = y * 128 + col * 64;
                tile.extend_from_slice(&pixels[start..start + 64]);
            }
            let bytes = psxed_tex::encode_indexed_psxt(
                64,
                64,
                psxed_tex::PsxtDepth::Bit4,
                &tile,
                &colors,
                false,
            )
            .map_err(|e| e.to_string())?;
            let path = format!("dawn_{row}{col}.psxt");
            std::fs::write(root.join(&path), bytes).map_err(|e| e.to_string())?;
            tiles.push(add(p, &format!("Cleft / horizon {row}{col}"), &path));
        }
    }
    let world = p.active_scene_mut().world.grid_mut().unwrap();
    let court = &world.rooms[2];
    let mut r = GridRoom::new_derived("The cleft", 9, 14);
    r.origin = [7, -32];
    r.y_offset = court.y_offset;
    r.ambient = [61, 78, 108];
    r.defaults.wall_material = Some(rock);
    // The covered sill continues the exact three floor and soffit profiles.
    for x in 3..=5 {
        r.set_sector(x, 13, Some(court.sector(x + 3, 0).unwrap().clone()));
    }
    // A six-bay descent leads to the fissure. Both ends meet level treads.
    for z in 4..10 {
        let north = 576 - (10 - z as i32) * 384;
        for x in 3..=5 {
            let mut cell = court.sector(x + 3, 0).unwrap().clone();
            cell.set_ground_ceiling(None);
            cell.ground_floor_mut().unwrap().heights = [north, north, north + 384, north + 384];
            r.set_sector(x, z + 3, Some(cell));
        }
    }
    let base = 576 - 6 * 384;
    // Portal frames on the descent follow the pitch of the deck.
    for z in [8] {
        for x in 3..=5 {
            let mut rib = court
                .sector(x + 3, 0)
                .unwrap()
                .ground_ceiling()
                .unwrap()
                .clone();
            let (l, h) = if x == 3 {
                (1800, 2560)
            } else if x == 4 {
                (2560, 2560)
            } else {
                (2560, 1800)
            };
            let north = 576 - (10 - z as i32) * 384;
            rib.heights = [north + l, north + h, north + h + 384, north + l + 384];
            r.sector_mut(x, z + 3)
                .unwrap()
                .set_ground_ceiling(Some(rib));
        }
    }
    lining::join(&mut r)?;
    // The arch opens onto a ledge above the works.
    r.defaults.open_wall = 448;
    for z in 0..4 {
        for x in 0..9 {
            let mut f = GridSurface::flat(base, Some(rock));
            let mut c = None;
            let dx = (x as i32 - 4).abs();
            if (1..=2).contains(&z) {
                if (2..=4).contains(&x) {
                    // Lift the outer bay over the sightline up the west fin.
                    let h = base
                        + match (x, z) {
                            (2, _) => 3072,
                            (_, 2) => 2112,
                            _ => 2560,
                        };
                    c = Some(GridSurface::flat(h, Some(rock)));
                } else {
                    let a = [0, 4180, 2100, 1080, 384][dx as usize];
                    let b = [0, 4736, 880, 512, 96][dx as usize];
                    let (l, h) = if x < 4 { (b, a) } else { (a, b) };
                    let y = base + 256 + if z == 1 { -64 } else { 0 };
                    f.heights = [y + l, y + h, y + h - 64, y + l - 64];
                }
            } else if z == 3 && dx >= 2 {
                let rise = if x > 4 { 0 } else { (5 - dx) * 190 };
                f.heights = [base + rise, base + rise, base, base];
            }
            r.set_sector(x, z + 3, Some(GridSector::with_surfaces(Some(f), c)));
        }
    }
    // The two-sector shelf catches the complete swing of the fragment.
    // Descend east, turn north on level stone, then double back west.
    // A flat corner keeps the capsule supported as the slope changes axis.
    for z in [4, 5] {
        for (x, left, right) in [
            (5, 2560, 2560),
            (6, 2560, 2560),
            (7, 2560, 1920),
            (8, 1920, 1920),
        ] {
            r.sector_mut(x, z)
                .unwrap()
                .ground_floor_mut()
                .unwrap()
                .heights = [left, right, right, left].map(|y| base + y);
        }
    }
    r.sector_mut(8, 4)
        .unwrap()
        .ground_floor_mut()
        .unwrap()
        .heights = [1280, 1280, 1920, 1920].map(|y| base + y);
    for (x, heights) in [
        (8, [1280; 4]),
        (7, [640, 1280, 1280, 640]),
        (6, [0, 640, 640, 0]),
    ] {
        r.sector_mut(x, 3)
            .unwrap()
            .ground_floor_mut()
            .unwrap()
            .heights = heights.map(|y| base + y);
    }
    // The west fin curls around an open slot. Two flat corners let the
    // motor change axis without climbing a cross-slope. The return meets
    // the descent across the original level seam.
    for (x, z, rise) in [
        (2, 2, [480, 480, 0, 0]),
        (2, 1, [480; 4]),
        (1, 1, [960, 480, 480, 960]),
        (0, 1, [960; 4]),
        (0, 2, [960, 960, 1280, 1280]),
        (0, 3, [1280; 4]),
        (0, 4, [1280, 1280, 640, 640]),
        (0, 5, [640, 640, 0, 0]),
        (0, 6, [0; 4]),
        (1, 6, [0; 4]),
        (2, 6, [0; 4]),
    ] {
        let mut surface = GridSurface::flat(base, Some(rock));
        surface.heights = rise.map(|h| base + h);
        r.set_sector(x, z, Some(GridSector::with_surfaces(Some(surface), None)));
    }
    r.set_sector(1, 3, None);
    // Each fullbright skyline tile spans one panel on the back and side walls.
    for row in 0..2 {
        for col in 0..2 {
            let y = 1376 + 2944 - 5888 * row;
            let tile = Some(tiles[(row * 2 + col) as usize]);
            let mut front = GridPlane::new([9504 + 4544 * col, y, -32704], [4544, 5888]);
            front.material = tile;
            front.uv_mode = PlaneUvMode::Stretch;
            front.fullbright = true;
            r.planes.push(front);
            for (x, yaw) in [(7232, 90), (16320, -90)] {
                let z = -28608 - (col * 4096 - 2048) * (yaw / 90);
                let mut side = GridPlane::new([x, y, z], [4096, 5888]);
                side.rotation[0] = yaw;
                // Reflect the high trusses down the sides of the shaft.
                // Only the far wall carries the suspended ring.
                side.material = Some(tiles[col as usize]);
                side.uv.flip[1] = row == 1;
                side.uv_mode = PlaneUvMode::Stretch;
                side.fullbright = true;
                r.planes.push(side);
            }
        }
    }
    // The stone above the low passage is carried by three bays.
    for (z, bottom, top, yaw) in [(-26624, 2112, 2688, 0), (-28672, 2560, 2816, 180)] {
        for (center, width, bottom) in [(11264, 2048, bottom), (9728, 1024, 3072)] {
            let top = if center == 9728 { 3350 } else { top };
            let mut cap = GridPlane::new(
                [center, base + (top + bottom) / 2, z],
                [width, top - bottom],
            );
            cap.rotation[0] = yaw;
            cap.material = Some(rock);
            cap.uv_mode = PlaneUvMode::Stretch;
            cap.fullbright = false;
            r.planes.push(cap);
        }
    }
    world.rooms.push(r);
    spire::place(world, rock, base)?;
    use psxed_project::grid::{tree::edge_overrides::leaf_edge_key, LeafKey, WallEdge};
    // The outside parapet must clear the motor step limit, even on
    // the downhill end of the sloping panels. Keep the view over it.
    for (cell, side) in (7..=9)
        .map(|x| ([x, -31], WallEdge::North))
        .chain((-31..=-26).map(|z| ([7, z], WallEdge::West)))
    {
        let key = leaf_edge_key(LeafKey::sector(cell), side);
        world.rooms[3].edge_overrides.edit(key, |v| {
            v.top_delta = [704; 2];
        });
    }
    for x in 10..=12 {
        for (room, z, edge) in [(2, -18, WallEdge::North), (3, -19, WallEdge::South)] {
            let key = leaf_edge_key(LeafKey::sector([x, z]), edge);
            world.rooms[room].edge_overrides.edit(key, |v| {
                v.hidden = true;
                v.solid = Some(false);
            });
        }
    }
    // Validate the low passage and the walk from either end of the switchback.
    use psxed_project::grid::walk::{self, Spawn, WalkLimits};
    let path = [
        (2, [11, -17]),
        (3, [11, -19]),
        (3, [11, -22]),
        (3, [11, -26]),
        (3, [11, -28]),
        (3, [11, -29]),
        (3, [9, -29]),
        (3, [9, -30]),
        (3, [9, -31]),
        (3, [8, -31]),
        (3, [7, -31]),
        (3, [7, -30]),
        (3, [7, -29]),
        (3, [7, -28]),
        (3, [7, -27]),
        (3, [7, -26]),
        (3, [8, -26]),
        (3, [9, -26]),
        (3, [13, -29]),
        (3, [14, -29]),
        (3, [15, -29]),
        (3, [15, -28]),
        (3, [15, -27]),
        (3, [14, -27]),
        (3, [13, -27]),
        (3, [12, -27]),
    ];
    for (room, cell) in [path[0], path[5], path[12], path[path.len() - 1]] {
        let analysis = walk::analyse(world, &[Spawn { room, cell }], &WalkLimits::DEFAULT)
            .ok_or("missing cleft units")?;
        for (i, target) in path {
            let sample = analysis.rooms[i]
                .cell(target)
                .ok_or("missing cleft tread")?;
            if !analysis.reach_ran || !sample.standable || sample.unreachable {
                return Err(format!("cleft blocked from {cell:?} to {target:?}"));
            }
        }
    }
    let s = p.active_scene_mut();
    for (name, point, radius, intensity, color) in [
        (
            "Cleft / north reflection",
            [10944., 3850., -39040.],
            2.7,
            2.6,
            [104, 186, 224],
        ),
        (
            "Cleft / west vein",
            [9664., 4390., -36500.],
            2.4,
            2.2,
            [61, 170, 222],
        ),
        (
            "Cleft / reflected sky",
            [14720., 4900., -30400.],
            5.3,
            1.45,
            [103, 162, 233],
        ),
        (
            "Cleft / seam",
            [14720., 2990., -32800.],
            2.45,
            2.15,
            [38, 139, 255],
        ),
        (
            "Cleft / lip",
            [14720., 5620., -25300.],
            3.25,
            1.8,
            [97, 155, 211],
        ),
    ] {
        let id = s.add_node(
            s.root,
            name,
            psxed_project::NodeKind::PointLight {
                radius,
                intensity,
                color,
            },
        );
        s.node_mut(id).unwrap().transform.translation = point;
    }
    Ok(())
}

// The court's north portal spans X 800..1040 and Y 285..510 in runtime units.
// Drop the stone below the tread before a sprint reaches the threshold.
fn basalt_gate(p: &mut ProjectDocument) -> Result<(), String> {
    use psxed_project::{DoorDirection, DoorLock, DoorSlide, LogicNodeKind, NodeKind};
    let rock = p
        .resources
        .iter()
        .find(|r| r.name == "Cleft / cut stone")
        .ok_or("missing basalt")?
        .id;
    let s = p.active_scene_mut();
    let mut slab = s
        .nodes()
        .iter()
        .find(|n| n.name == "North seal panel")
        .ok_or("missing pressure door")?
        .kind
        .clone();
    let NodeKind::BoxProp {
        vertices,
        materials,
        ..
    } = &mut slab
    else {
        return Err("missing slab".into());
    };
    materials.fill(Some(rock));
    for v in vertices {
        v[0] = v[0].signum() * 1920;
        v[1] = if v[1] > 0 { 3600 } else { 0 };
    }
    let origin = [14720., 4560., -23040.];
    let id = s.add_node(s.root, "Cleft / counterweight", slab);
    s.node_mut(id).unwrap().transform.translation = origin;
    let door = LogicNodeKind::Door {
        box_prop: "Cleft / counterweight".into(),
        start_open: false,
        slide: Some(DoorSlide {
            direction: DoorDirection::Down,
            distance: 3648,
            ticks: 42,
        }),
        lock: DoorLock::Unlocked,
        refusal: String::new(),
    };
    let trigger = LogicNodeKind::TriggerVolume {
        // Start the reveal on the landing, clear of the first duel.
        size: [5760, 6400, 11840],
    };
    // Trigger volumes grow upward from the anchor. The approach begins
    // on the lower court floor, 720 editor units below the stone sill.
    for (name, kind, target, wait_ticks, y) in [
        ("Cleft / release", door, "", 0, origin[1]),
        ("Cleft / approach", trigger, "Cleft / release", -1, 3840.),
    ] {
        let id = s.add_node(
            s.root,
            name,
            NodeKind::Logic {
                kind,
                target: target.into(),
                killtarget: String::new(),
                master: String::new(),
                delay_ticks: 0,
                wait_ticks,
                enabled: true,
                persistent: false,
            },
        );
        s.node_mut(id).unwrap().transform.translation = [origin[0], y, origin[2]];
    }
    Ok(())
}
