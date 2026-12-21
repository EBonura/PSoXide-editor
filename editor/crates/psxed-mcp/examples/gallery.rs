//! Service galleries above opposite sides of the Weigh House.
#[path = "cleft/north.rs"]
mod north;
use psxed_mcp::grid::make::{ladder, lift, LadderReq, LiftReq};
use psxed_project::{
    grid::{GridPlane, PlaneUvMode},
    ProjectDocument,
};
use std::path::Path;
include!("../../../../docs/cortex/model-study/actions.rs");

// All fittings share the same cold steel ramp. Keep the long axis of each
// strip at close to world texel density so a rung reads as a single bar.
fn fittings(root: &Path) -> Result<(), String> {
    let palette = [
        [5, 9, 15],
        [10, 16, 25],
        [16, 24, 36],
        [23, 33, 48],
        [31, 44, 61],
        [43, 57, 76],
        [56, 72, 92],
        [71, 89, 109],
        [90, 112, 135],
        [118, 139, 157],
        [155, 175, 190],
        [194, 211, 221],
        [15, 50, 61],
        [24, 96, 110],
        [57, 171, 180],
        [153, 249, 232],
    ];
    let write = |name: &str, w: u16, h: u16, paint: fn(i32, i32) -> u8| {
        let indices: Vec<_> = (0..i32::from(w) * i32::from(h))
            .map(|i| paint(i % i32::from(w), i / i32::from(w)))
            .collect();
        let bytes = psxed_tex::encode_indexed_psxt(
            w,
            h,
            psxed_tex::PsxtDepth::Bit4,
            &indices,
            &palette,
            false,
        )
        .map_err(|e| e.to_string())?;
        std::fs::write(root.join(name), bytes).map_err(|e| e.to_string())
    };
    fn worn(x: i32, y: i32, base: u8) -> u8 {
        let seed = (x as u32).wrapping_mul(0x879d1237) ^ (y as u32).wrapping_mul(0x92cf35bd);
        match (seed ^ (seed >> 13)) % 17 {
            0 => base + 1,
            1 | 2 => base - 1,
            _ => base,
        }
    }
    write("freight.psxt", 128, 128, |x, y| {
        let a = x.min(127 - x);
        let b = y.min(127 - y);
        let lip = if y < 64 { 9 } else { 5 };
        if a.min(b) < 5 {
            return [0, 1, lip, 5, 2][a.min(b) as usize];
        }
        // Recessed socket heads on four clipped corner pads.
        if a + b <= 34 {
            return match (a - 13).pow(2) + (b - 13).pow(2) {
                0..=3 => 1,
                4..=9 => {
                    if b < 13 {
                        9
                    } else {
                        5
                    }
                }
                10..=20 => 1,
                21..=26 => 7,
                _ if a + b >= 33 => 1,
                _ => worn(x, y, 5),
            };
        }
        if a < 15 {
            if (8..=12).contains(&a) && (39..=58).contains(&b) {
                return [12, 14, 15, 15, 13][(a - 8) as usize];
            }
            return [3, 1, 8, 6, 5, 5, 4, 3, 1, 0][(a - 5) as usize];
        }
        if b < 13 {
            if a < 34 || b == 5 || b >= 11 {
                return [2, 7, 5, 4, 4, 4, 1, 0][(b - 5) as usize];
            }
            return if (a + b) % 6 < 2 { 6 } else { 1 };
        }
        // Pressed steel perimeter follows the notched ribs of the hall.
        let cut = (a - 37).clamp(0, 10);
        let d = (a - 17).min(b - 16 - cut).min(a + b - 43);
        match d {
            ..=-2 => worn(x, y, 4),
            -1 => 7,
            0..=2 => 1,
            3 => lip,
            4 => 6,
            5 => 4,
            6 => 2,
            _ if a < 35 => [1, 7, 5, 4, 4, 3][(b % 6) as usize],
            _ if a < 38 => [1, 2, 7][(a - 35) as usize],
            _ if b < 35 => 3,
            _ if b >= 62 => 2,
            _ => {
                let base = if (x + y) % 8 == 0 && (x - y).rem_euclid(12) < 6 {
                    7
                } else {
                    5
                };
                worn(x, y, base)
            }
        }
    })?;
    write("skirt.psxt", 128, 16, |x, y| {
        let a = x.min(127 - x);
        match y {
            0 | 15 => 1,
            1 => 9,
            2 => 6,
            3 | 12 => 3,
            13 => 7,
            14 => 4,
            _ if a < 9 => {
                if a == 7 {
                    1
                } else {
                    5
                }
            }
            _ if a > 42 && (6..=9).contains(&y) => [13, 15, 15, 14][(y - 6) as usize],
            _ if a > 39 => 1,
            _ => [2, 6, 4, 3, 1, 1][(a % 6) as usize],
        }
    })?;
    write("rail.psxt", 64, 64, |x, y| {
        let (x, y) = (x / 4, y * 2);
        let b = y.min(127 - y);
        let a = x.min(15 - x);
        if a == 0 {
            return 1;
        }
        if b < 3 {
            return [2, 9, 4][b as usize];
        }
        if (4..=11).contains(&(y % 16)) {
            if a >= 6 && b < 15 {
                return 15;
            }
            if a >= 6 {
                return 2;
            }
            return [1, 6, 4, 8, 7, 5, 3, 2][a as usize];
        }
        [1, 8, 6, 4, 2, 1, 4, 3, 3, 4, 1, 2, 4, 5, 7, 1][x as usize]
    })?;
    write("rung.psxt", 64, 64, |x, y| {
        let y = y / 8;
        let a = x.min(63 - x);
        if a < 6 {
            return [2, 8, 5, 4, 2, 1][a as usize];
        }
        if y == 3 && a % 4 == 0 {
            return 4;
        }
        [2, 10, 8, 7, 6, 4, 3, 1][y as usize]
    })
}

fn main() -> Result<(), String> {
    let mut p = ProjectDocument::load_from_path("projects/cortex-link/project.ron")
        .map_err(|e| e.to_string())?;
    let root = Path::new("projects/cortex-gallery");
    fittings(root)?;
    // Preserve the original resource IDs and action frame ranges.
    for resource in &mut p.resources {
        if let psxed_project::ResourceData::AnimationClip(clip) = &mut resource.data {
            match clip.psxanim_path.as_str() {
                "assets/animations/fall_land_v1/fall.psxanim" => {
                    clip.psxanim_path = "../../assets/models/cortex-characters/leap.psxanim".into()
                }
                "assets/animations/fall_land_v1/land.psxanim" => {
                    clip.psxanim_path =
                        "../../assets/models/cortex-characters/settle.psxanim".into()
                }
                _ => {}
            }
        }
        if let psxed_project::ResourceData::Material(mat) = &mut resource.data {
            if resource.name == "Aletha Crystal" {
                mat.psxt_path =
                    Some("../../assets/models/cortex-characters/aletha-prism.psxt".into());
            }
        }
        let psxed_project::ResourceData::Model(model) = &mut resource.data else {
            continue;
        };
        match model.model_path.as_str() {
            "assets/models/aletha_closed_458/aletha_mirror_458.psxmdl" => {
                model.model_path =
                    "../../assets/models/cortex-characters/aletha-cleft.psxmdl".into();
            }
            "assets/models/light_body_v1/light.psxmdl" => {
                model.model_path =
                    "../../assets/models/cortex-characters/artigli-cleft.psxmdl".into();
                model.texture_path =
                    Some("../../assets/models/cortex-characters/finishes/graphite.psxt".into());
            }
            _ => {}
        }
    }
    p.add_resource(
        "Freight tread",
        psxed_project::ResourceData::Material(psxed_project::MaterialResource::opaque(Some(
            "freight.psxt".into(),
        ))),
    );
    p.name = "Cortex Ignition / Service galleries".into();
    let mut fitting = |name: &str, file: &str| {
        p.add_resource(
            name,
            psxed_project::ResourceData::Material(psxed_project::MaterialResource::opaque(Some(
                file.into(),
            ))),
        )
    };
    fitting("Freight skirt", "skirt.psxt");
    let rail = fitting("Ladder rail", "rail.psxt");
    let rung = fitting("Ladder rung", "rung.psxt");
    cold_intake(p.active_scene_mut())?;
    let world = p.active_scene_mut().world.grid_mut().unwrap();
    // Keep the ground-level lamp and the large load-bearing faces. The thin
    // edges of the pressings are already painted into their indexed tiles.
    for room in &mut world.rooms {
        for set in &mut room.band_sets {
            match set.name.as_str() {
                "Service" | "Flange" | "Sample" => {
                    set.merge_bands(3, 4);
                    set.merge_bands(3, 2);
                    set.merge_bands(0, 1);
                }
                "Ram" => {
                    set.merge_bands(3, 4);
                    set.merge_bands(3, 2);
                    set.merge_bands(1, 0);
                    set.merge_bands(0, 1);
                }
                "Portal / cut silver" => {
                    set.merge_bands(1, 2);
                    set.merge_bands(1, 0);
                }
                "Portal / foot" => {
                    set.merge_bands(2, 3);
                    set.merge_bands(1, 0);
                }
                "Gauge / horizon" => {
                    set.merge_bands(4, 3);
                    set.merge_bands(0, 1);
                }
                _ => {}
            }
            if set.bands.len() == 2 && (set.bands[0] == set.bands[1] || set.name == "Portal / foot")
            {
                set.merge_bands(0, 1);
            }
        }
    }
    let court = &mut world.rooms[2];
    // Flat landings with a continuous gallery above each side aisle.
    for x in [0, 1, 12, 13] {
        for z in 6..=12 {
            court
                .sector_mut(x, z)
                .unwrap()
                .ground_floor_mut()
                .unwrap()
                .heights = [2048; 4];
        }
    }
    // Recess the slab into its own sector so its tread never competes
    // for the same ordering-table depth as the static floor.
    court
        .sector_mut(11, 9)
        .unwrap()
        .ground_floor_mut()
        .unwrap()
        .heights = [-192; 4];
    // Bolt the ladder to the inside of the west retaining wall.
    let mut plane = |y, z, w, h, m| {
        let mut face = GridPlane::new([6272, y, z], [w, h]);
        face.rotation = [90, 0, 0];
        face.material = Some(m);
        face.uv_mode = PlaneUvMode::Stretch;
        face.camera_pass = Some(true);
        court.planes.push(face);
    };
    for z in [-9024, -8384] {
        plane(1024, z, 112, 2048, rail);
    }
    for i in 0..8 {
        plane(128 + i * 256, -8704, 544, 80, rung);
    }
    ladder(
        &mut p,
        &LadderReq {
            scene: None,
            name: "Press access".into(),
            position: [8320, 3840, -10880],
            rise: 2560,
            dismount: 1280,
            direction: "west".into(),
            ticks: 96,
        },
    )?;
    lift(
        &mut p,
        &LiftReq {
            scene: None,
            name: "Return lift".into(),
            position: [19840, 3840, -10880],
            rise: 2560,
            width: 1280,
            depth: 1280,
            thickness: 192,
            ticks: 120,
            material: Some("Freight tread".into()),
            side_material: Some("Freight skirt".into()),
        },
    )?;
    release_gate(&mut p, root)?;
    gauge_walk(p.active_scene_mut())?;
    // The fractured crown hangs above the east walk. The crystal is
    // 96 runtime units above the authored point. Leave room for the hand
    // offset so dropping lands inside the gallery, clear of the lift.
    let scene = p.active_scene_mut();
    let hook = scene.add_node(
        scene.root,
        "Weigh House / broken crown",
        psxed_project::NodeKind::HookPoint,
    );
    let grip = &mut scene.node_mut(hook).unwrap().transform;
    grip.translation = [21952., 7664., -12800.];
    grip.rotation_degrees[1] = 90.;
    // Half a sector north of the crown's centre line on the fixed east walk.
    // Rest is opt-in. Leave enough room to use the lift independently.
    let relay = scene.add_node(scene.root, "Crown relay", psxed_project::NodeKind::Entity);
    scene.node_mut(relay).unwrap().transform.translation = [21120., 6400., -13440.];
    scene.add_node(
        relay,
        "Checkpoint",
        psxed_project::NodeKind::Interactable {
            kind: psxed_project::InteractableKind::Checkpoint {
                checkpoint_id: "weigh_house_crown".into(),
                title: "CROWN RELAY".into(),
                body: "East gallery synchronized.".into(),
            },
            prompt: "REST".into(),
            radius: 800,
            enabled: true,
        },
    );
    // The second fragment hangs over the far edge of the central medallion.
    // Its hand offset leaves the descending blade facing the approach.
    let spur = scene.add_node(
        scene.root,
        "Weigh House / strike crown",
        psxed_project::NodeKind::HookPoint,
    );
    let spur_grip = &mut scene.node_mut(spur).unwrap().transform;
    spur_grip.translation = [14272., 5680., -14512.];
    spur_grip.rotation_degrees[1] = 180.;
    // PRISM_MOTION
    // Short, deliberate transitions. Keep the resource and the placed
    // controller in sync so replacing the player keeps the same timing.
    let player = scene
        .nodes()
        .iter()
        .find(|n| {
            matches!(
                n.kind,
                psxed_project::NodeKind::CharacterController { player: true, .. }
            )
        })
        .ok_or("missing player")?
        .id;
    if let psxed_project::NodeKind::CharacterController {
        settings: Some(s), ..
    } = &mut scene.node_mut(player).unwrap().kind
    {
        s.stance_swap_duration_ticks = 18;
        s.stance_swap_cooldown_ticks = 120;
    }
    // Keep stable IDs for the gameplay windows, replace Aletha's motion library.
    let hook = p
        .resources
        .iter()
        .find(|r| r.id.raw() == 225)
        .ok_or("missing hook clip")?
        .id;
    for resource in &mut p.resources {
        let id = resource.id.raw();
        if id == 62 {
            let psxed_project::ResourceData::Character(aletha) = &mut resource.data else {
                return Err("missing Aletha".into());
            };
            aletha.stance_swap_duration_ticks = 18;
            aletha.stance_swap_cooldown_ticks = 120;
        }
        if id == 113 {
            let psxed_project::ResourceData::Character(sorter) = &mut resource.data else {
                return Err("missing Sorter character".into());
            };
            // The leading claw circles outside a target pressed against the
            // Sorter. Follow the two rigid arm sections back to the elbow.
            // All three volumes share the same swing window and hit latch.
            let swipe = sorter
                .combat_capsules
                .iter()
                .find(|c| c.name == "Claw / Single Strike")
                .ok_or("missing Sorter swipe")?
                .clone();
            for (joint, name, start, end, radius) in [
                (7, "Elbow", [3680, 12256, 256], [11120, 12256, 256], 64),
                (8, "Wrist", [11680, 12320, 320], [17760, 12320, 320], 56),
            ] {
                sorter
                    .combat_capsules
                    .push(psxed_project::CharacterCombatCapsule {
                        name: format!("{name} / Single Strike"),
                        joint,
                        capsule: psxed_project::JointCapsule { start, end, radius },
                        ..swipe.clone()
                    });
            }
        }
        if let Some((_, name)) = ACTIONS.iter().find(|(key, _)| u64::from(*key) == id) {
            let psxed_project::ResourceData::AnimationClip(clip) = &mut resource.data else {
                return Err(format!("expected clip {id}"));
            };
            clip.psxanim_path =
                format!("../../assets/models/cortex-characters/motion/{name}.psxanim");
            resource.name = format!("Aletha / {name}");
        }
        if id == 61 {
            let psxed_project::ResourceData::AnimationSet(set) = &mut resource.data else {
                return Err("missing Aletha set".into());
            };
            for binding in &mut set.action_clips {
                // Keep the blade, trail, and hit volume on the same source frames.
                // At 30 Hz the cut now lands on tick 11 and ends after tick 22.
                if binding.action == psxed_project::CharacterAnimationAction::LightAttack {
                    let cut = binding.options.as_mut().ok_or("missing light timing")?;
                    cut.speed_q8 = 544;
                    cut.frame_end = 48;
                }
                if binding.action == psxed_project::CharacterAnimationAction::HookLaunch {
                    binding.clip = hook;
                    if let Some(opts) = &mut binding.options {
                        opts.speed_q8 = 256;
                        opts.in_place = false;
                    }
                }
            }
            set.clips.retain(|key| key.raw() == 199);
        }
        if id == 27 {
            resource.name = "Aletha / Prism".into();
        }
    }
    p.resources
        .retain(|r| !matches!(r.id.raw(),43|49..=53|55..=59|88|89|200|201));
    north::install(&mut p, root)?;
    let summary = psxed_mcp::grid::read::cook_check(&p, root);
    println!("{summary}");
    if !summary.starts_with("cook: OK") {
        return Err("gallery cook failed".into());
    }
    p.save_to_path(root.join("project.ron"))
        .map_err(|e| e.to_string())
}
// Recess the observation slit beyond the turn. Each stepped reveal is a
// solid sill and soffit, so the cyan glass sits well behind the traffic lane.
fn cold_intake(scene: &mut psxed_project::Scene) -> Result<(), String> {
    use psxed_project::{
        grid::{tree::edge_overrides::leaf_edge_key, LeafKey, WallEdge},
        NodeKind,
    };
    for (name, pos, color, intensity, radius) in [
        (
            "Sight glass",
            [22400., 6080., 36000.],
            [65, 219, 232],
            1.55,
            2.15,
        ),
        (
            "Left jamb",
            [21200., 4720., 40960.],
            [106, 173, 255],
            1.15,
            1.8,
        ),
        (
            "Right jamb",
            [23600., 4720., 40960.],
            [106, 173, 255],
            1.15,
            1.8,
        ),
    ] {
        let id = scene.add_node(
            scene.root,
            name,
            NodeKind::PointLight {
                color,
                intensity,
                radius,
            },
        );
        scene.node_mut(id).unwrap().transform.translation = pos;
    }
    let room = &mut scene.world.grid_mut().unwrap().rooms[0];
    for x in 16..=18 {
        for z in 27..=28 {
            let mut s = room.sector(8, 4).unwrap().clone();
            let inset = [1264, 752][z - 27] + if x == 17 { 0 } else { 96 };
            s.ground_floor_mut().unwrap().heights = [3072 + inset; 4];
            s.ground_ceiling_mut().unwrap().heights = [6784 - inset; 4];
            assert!(room.set_sector(x - 9, z - 26, Some(s)).is_none());
            let key = leaf_edge_key(LeafKey::sector([x as i32, z as i32]), WallEdge::North);
            room.edge_overrides
                .edit(key, |v| v.band_set = Some(if z == 27 { 6 } else { 4 }));
        }
    }
    // Borrow complete bays from the authored Rib hall. The intake and
    // hall share resource IDs, including the replacement metal pressings.
    let source = ProjectDocument::load_from_path("projects/rib-room-h/project.ron")
        .map_err(|e| e.to_string())?;
    let hall = source
        .active_scene()
        .world
        .grid()
        .unwrap()
        .rooms
        .iter()
        .find(|r| r.name == "Rib hall")
        .ok_or("Rib hall missing")?;
    room.ambient = hall.ambient;
    room.grow_to_include(10, 12);
    let old: Vec<_> = room
        .leaves()
        .filter(|(k, _)| k.z >= 128)
        .map(|(k, _)| k)
        .collect();
    for key in old {
        room.remove_leaf(key);
    }
    room.edge_overrides.retain(|k| k.z < 128);
    room.defaults.bands = None;
    // The hall opens sideways here. End the wall feet before the turn.
    let plain = room.sector(8, 4).unwrap().clone();
    for z in 29..=31 {
        for x in 12..=15 {
            *room
                .sector_mut(x - 9, z - 26)
                .unwrap()
                .ground_floor_mut()
                .unwrap() = plain.ground_floor().unwrap().clone();
        }
    }
    for x in [0, 2] {
        for z in 0..3 {
            let h = [3072, 3584, 3584, 3072];
            room.sector_mut(x, z)
                .unwrap()
                .ground_floor_mut()
                .unwrap()
                .heights = if x == 0 {
                [h[z], 3072, 3072, h[z + 1]]
            } else {
                [3072, h[z], h[z + 1], 3072]
            };
        }
    }
    for (mut key, s) in hall.leaves().filter(|(k, _)| k.z < 28) {
        let mut sector = s.clone();
        key.x += 56;
        key.z += 128;
        for h in &mut sector.ground_floor_mut().unwrap().heights {
            *h += 3072;
        }
        for h in &mut sector.ground_ceiling_mut().unwrap().heights {
            *h += 3072;
        }
        room.insert_leaf(key, sector)
            .map_err(|e| format!("{e:?}"))?;
    }
    for (k, v) in hall.edge_overrides.iter().filter(|(k, _)| k.z < 28) {
        let mut key = *k;
        key.x += 56;
        key.z += 128;
        room.edge_overrides.edit(key, |e| *e = v.clone());
    }
    repeat_profile(scene, hall)?;
    spillway_frames(scene, hall)?;
    let old: Vec<_> = scene
        .nodes()
        .iter()
        .filter(|n| n.name == "Recess" && n.transform.translation[2] >= 40960.)
        .map(|n| n.id)
        .collect();
    for id in old {
        scene.remove_node(id);
    }
    // Rake cold light across the west turn and the blind end of the return.
    // Reuse the two recesses so the gallery keeps its original light count.
    for (z, position, intensity, radius) in [
        (30720., [10880., 5248., 31040.], 1.32, 4.85),
        (35840., [12960., 5312.5, 38912.], 1.42, 4.7),
    ] {
        let id = scene
            .nodes()
            .iter()
            .find(|n| n.name == "Recess" && n.transform.translation == [12800., 5312.5, z])
            .ok_or("missing crosscut recess light")?
            .id;
        let light = scene.node_mut(id).unwrap();
        light.transform.translation = position;
        light.kind = NodeKind::PointLight {
            color: [173, 211, 255],
            intensity,
            radius,
        };
    }
    for n in source
        .active_scene()
        .nodes()
        .iter()
        .filter(|n| n.name.starts_with("Rib wash ") && n.transform.translation[2] < 8960.)
    {
        let id = scene.add_node(scene.root, n.name.clone(), n.kind.clone());
        let [x, y, z] = n.transform.translation;
        scene.node_mut(id).unwrap().transform.translation = [x + 17920., y + 3840., z + 40960.];
    }
    Ok(())
}

// Carry the half-sector Rib hall section across the inclined spine.
// These five sectors are the clear width between two existing abutments.
// Only the bottom and top faces follow the ramp. The cutouts, toe slopes,
// and UVs of the steel frame come directly from the source.
fn repeat_profile(
    scene: &mut psxed_project::Scene,
    hall: &psxed_project::grid::GridRoom,
) -> Result<(), String> {
    use psxed_project::NodeKind;
    let world = scene.world.grid_mut().unwrap();
    let spine = &mut world.rooms[1];
    spine.ambient = hall.ambient;
    // Ease both full-width side runs into the landings. Share the same
    // boundary sample across consecutive rows, including the low point.
    let profile = [3072, 2880, 2496, 2048, 1536, 1024, 576, 192, 0];
    let at = |z: usize| profile[8 - z.abs_diff(15)];
    for x in (2..=4).chain(16..=18) {
        for z in 7..23 {
            let (a, b) = (at(z), at(z + 1));
            spine
                .sector_mut(x, z - 4)
                .unwrap()
                .ground_floor_mut()
                .unwrap()
                .heights = [a, a, b, b];
        }
        for z in 6..23 {
            let edge = |row: usize| {
                spine
                    .sector(x, row - 4)
                    .unwrap()
                    .ground_floor()
                    .unwrap()
                    .heights
            };
            assert_eq!(edge(z)[2..], edge(z + 1)[..2], "side path {x} row {z}");
        }
    }
    for z in [7, 11, 15, 19] {
        // Solid buttresses carry the bridge ribs down to the processing
        // floor. The central bays are fitted after the slopes are in place.
        for x in [6, 7, 13, 14] {
            for r in [z, z + 1] {
                assert!(spine.take_sector(x, (r - 4) as usize).is_some());
            }
        }
        let row = z * 4;
        let before: Vec<_> = spine
            .leaves()
            .filter(|(k, _)| (32..52).contains(&k.x) && (row..row + 4).contains(&k.z))
            .map(|(k, _)| k)
            .collect();
        for k in before {
            spine.remove_leaf(k);
        }
        spine
            .edge_overrides
            .retain(|k| !(32 < k.x && k.x < 52 && (row..=row + 4).contains(&k.z)));
        for (mut key, s) in hall
            .leaves()
            .filter(|(k, _)| (2..22).contains(&k.x) && (8..12).contains(&k.z))
        {
            let mut sector = s.clone();
            key.x += 30;
            key.z += row - 8;
            let base =
                [key.z, key.z, key.z + 2, key.z + 2].map(|u| 3072 + 32 * (32 - (u - 60).abs()));
            let floor = sector.ground_floor_mut().unwrap();
            for (h, b) in floor.heights.iter_mut().zip(base) {
                *h += b;
            }
            for (h, b) in sector
                .ground_ceiling_mut()
                .unwrap()
                .heights
                .iter_mut()
                .zip(base)
            {
                *h += b;
            }
            spine
                .insert_leaf(key, sector)
                .map_err(|e| format!("{e:?}"))?;
        }
        for (k, v) in hall
            .edge_overrides
            .iter()
            .filter(|(k, _)| (2..=22).contains(&k.x) && (8..12).contains(&k.z))
        {
            let mut key = *k;
            key.x += 30;
            key.z += row - 8;
            spine.edge_overrides.edit(key, |e| *e = v.clone());
        }
    }
    // Double the width of the original crown over the two arena galleries.
    let court = &mut world.rooms[2];
    for z in [-5, -13] {
        for x in 6..16 {
            let (_, r) = hall.leaf_at([2 + (x - 6) * 2, 8]).ok_or("missing crown")?;
            let target = court
                .sector_mut((x - 4) as usize, (z + 18) as usize)
                .ok_or("gallery gap")?;
            let top = target.ground_ceiling_mut().unwrap();
            top.heights = r.ground_ceiling().unwrap().heights.map(|v| v * 2 - 512);
            top.tri_a.material = r.ground_ceiling().unwrap().tri_a.material;
        }
    }
    let ids: Vec<_> = scene
        .nodes()
        .iter()
        .filter(|n| {
            matches!(
                n.name.as_str(),
                "Knee" | "Portal / step" | "Portal / return" | "Bridge"
            )
        })
        .map(|n| n.id)
        .collect();
    for id in ids {
        let n = scene.node_mut(id).unwrap();
        if let NodeKind::PointLight {
            intensity,
            radius,
            color,
        } = &mut n.kind
        {
            match n.name.as_str() {
                "Knee" => {
                    *intensity = 0.72;
                    *radius = 2.3;
                }
                "Portal / step" => {
                    *intensity = 1.55;
                    *color = [141, 191, 255];
                }
                "Portal / return" => {
                    *intensity = 0.76;
                    *radius = 2.45;
                }
                _ => {
                    *intensity = 0.44;
                    *radius = 2.6;
                }
            }
        }
    }
    Ok(())
}

// The spillway meets the original turn head-on. The eastern return is
// separated from the entry apron until the gap below the second press.
fn release_gate(p: &mut ProjectDocument, root: &Path) -> Result<(), String> {
    sluice_texture(root)?;
    let lamp = p
        .resources
        .iter()
        .find(|r| r.name == "SF / Rib foot lamp")
        .ok_or("missing rib light")?
        .id;
    let steel = p
        .resources
        .iter()
        .find(|r| r.name == "Weigh House / upright")
        .ok_or("missing steel")?
        .id;
    let deck = p
        .resources
        .iter()
        .find(|r| r.name == "Weigh House / deck")
        .ok_or("missing deck")?
        .id;
    use psxed_project::grid::{
        edit::verbs::{
            doorway_door::{doorway_with_door, DoorwayDoor, Lever},
            opening::{OpeningKind, OpeningParams, OpeningProfile},
        },
        WallEdge,
    };
    use psxed_project::{DoorDirection, DoorLock, DoorSide, NodeKind, SwitchBehavior};
    let material = p.add_resource(
        "East sluice",
        psxed_project::ResourceData::Material(psxed_project::MaterialResource::opaque(Some(
            "sluice.psxt".into(),
        ))),
    );
    let scene = p.active_scene_mut();
    let mut world = scene.world.grid().unwrap().clone();
    let entry = &mut world.rooms[0];
    let plain = entry.sector(8, 4).unwrap().clone();
    for x in 16..=18 {
        for z in 26..=28 {
            let mut s = plain.clone();
            s.ground_floor_mut().unwrap().heights = [3072; 4];
            s.ground_ceiling_mut().unwrap().heights = [6208; 4];
            entry.set_sector(x - 9, z - 26, Some(s));
        }
    }
    let spine = &mut world.rooms[1];
    // The bridge lands on solid abutments at both high ends. Leave the
    // two low bays on either side of the central pier open at ramp grade.
    for x in [5, 6, 7, 13, 14, 15] {
        for z in (7..=12).chain(19..=22) {
            spine.take_sector(x, z - 4);
        }
        let lane = if x < 8 { 4 } else { 16 };
        for z in [13, 14, 17, 18] {
            let h = spine
                .sector(lane, z - 4)
                .unwrap()
                .ground_floor()
                .unwrap()
                .heights;
            spine
                .sector_mut(x, z - 4)
                .ok_or("missing side bay")?
                .ground_floor_mut()
                .unwrap()
                .heights = h;
        }
    }
    for z in 23..=25 {
        assert!(spine.take_sector(15, z - 4).is_some());
    }
    // Crosscut below the crest. Match the upper tread to both landings,
    // and blend the flat lower floor into each ramp at the mouths.
    let north = spine.sector(10, 8).unwrap().ground_floor().unwrap().heights[2];
    let south = spine
        .leaf_at([42, 60])
        .unwrap()
        .1
        .ground_floor()
        .unwrap()
        .heights[0];
    assert_eq!(
        (north, south),
        (3840, 4096),
        "deck no longer matches its landings"
    );
    for z in [13, 14] {
        let lower = spine
            .sector(16, z - 4)
            .unwrap()
            .ground_floor()
            .unwrap()
            .clone();
        for x in 5..=15 {
            let cell = spine.sector_mut(x, z - 4).unwrap();
            let mut tread = lower.clone();
            for i in 0..4 {
                if !((x == 5 && (i == 0 || i == 3)) || (x == 15 && (i == 1 || i == 2))) {
                    tread.heights[i] = 192;
                }
            }
            *cell.ground_floor_mut().unwrap() = tread;
            if !(8..=12).contains(&x) {
                let top = if x == 6 || x == 14 { 3072 } else { 3520 };
                cell.ground_ceiling_mut().unwrap().heights = if z == 13 {
                    [top - 640, top - 640, top, top]
                } else {
                    [top, top, top - 640, top - 640]
                };
            }
        }
    }
    use psxed_project::grid::{
        edit::meshes::{add_asset, place_mesh, solve_span},
        GridMesh, MeshAsset, MeshKind, SpanSpec,
    };
    for (name, x, width, h, depth, top) in [
        ("Crosscut deck", 10752, 5120, 0, 512, Some(deck)),
        ("Crosscut west curb", 8320, 256, 768, 768, Some(steel)),
        ("Crosscut east curb", 13184, 256, 768, 768, Some(steel)),
    ] {
        let pose = solve_span(
            [x, north + h, 13 * 1024],
            [x, south + h, 15 * 1024],
            SpanSpec {
                width,
                thickness: depth,
                length: 2048,
                rise: 0,
            },
        )
        .map_err(|e| format!("{e:?}"))?;
        let asset = add_asset(&mut world, MeshAsset::new(name, MeshKind::Span(pose.spec)))
            .map_err(|e| format!("{e:?}"))?;
        let mut mesh = GridMesh::new(0, asset, pose.position);
        mesh.rotation = [pose.yaw, 0, 0];
        mesh.materials = vec![top, Some(steel), Some(steel)];
        place_mesh(&mut world, 1, mesh).map_err(|e| format!("{e:?}"))?;
    }
    for x in [8704, 10752, 12800] {
        let mut face = GridPlane::new([x, 1792, 13 * 1024 + 64], [768, 192]);
        face.material = Some(lamp);
        face.uv_mode = PlaneUvMode::Stretch;
        face.fullbright = true;
        face.double_sided = true;
        face.camera_pass = Some(true);
        world.rooms[1].planes.push(face);
    }
    let out = doorway_with_door(
        &mut world,
        scene,
        &DoorwayDoor {
            opening: OpeningParams {
                profile: OpeningProfile::Rectangular,
                room: 0,
                cell: [17, 26],
                side: WallEdge::North,
                from: 64,
                to: 76,
                kind: OpeningKind::Door,
                top: 2560,
                material: Some(steel),
            },
            name: "East sluice".into(),
            material: Some(material),
            direction: DoorDirection::Up,
            ticks: 75,
            lock: DoorLock::OneWay {
                refuse_from: DoorSide::South,
            },
            refusal: "RELEASE FROM LOWER GALLERY".into(),
            persistent: true,
            lever: Some(Lever {
                cell: [17, 25],
                prompt: "RELEASE".into(),
                radius: 1600,
                behavior: SwitchBehavior::OneShot,
            }),
        },
    )
    .map_err(|e| e.describe())?;
    // Portal bounds follow sector clearance. Match the lintel to the slab.
    for x in 7..=9 {
        world.rooms[0]
            .sector_mut(x, 0)
            .ok_or("missing lintel")?
            .ground_ceiling_mut()
            .unwrap()
            .heights = [5632; 4];
    }
    // The sluice is three sectors wide. Keep the original hall's two feet,
    // shoulders and central notch, omitting only the flat spacer panels.
    let source = ProjectDocument::load_from_path("projects/rib-room-h/project.ron")
        .map_err(|e| e.to_string())?;
    let hall = source
        .active_scene()
        .world
        .grid()
        .unwrap()
        .rooms
        .iter()
        .find(|r| r.name == "Rib hall")
        .ok_or("missing rib hall")?;
    for (room, local_x, local_z, row_start) in [(0, 7, 1, 108), (1, 16, 20, 96)] {
        let entry = &mut world.rooms[room];
        for x in local_x..local_x + 3 {
            entry.take_sector(x, local_z).ok_or("missing sill row")?;
        }
        for (col, sx) in [2, 8, 10, 12, 14, 20].into_iter().enumerate() {
            for row in 0..2 {
                let (_, s) = hall.leaf_at([sx, 8]).ok_or("missing rib section")?;
                let mut rib = s.clone();
                rib.ground_ceiling_mut().unwrap().heights =
                    s.ground_ceiling().unwrap().heights.map(|h| 3072 + h - 512);
                rib.ground_floor_mut().unwrap().heights =
                    s.ground_floor().unwrap().heights.map(|h| 3072 + h);
                let key =
                    psxed_project::grid::LeafKey::new(3, 64 + 2 * col as i32, row_start + row * 2)
                        .unwrap();
                entry.insert_leaf(key, rib).map_err(|e| format!("{e:?}"))?;
            }
        }
    }
    // Subdivide the slab without disturbing its seal. The smaller faces
    // keep the cyan strip straight when seen at a grazing angle.
    if let NodeKind::BoxProp { erosion, .. } = &mut scene.node_mut(out.slab).unwrap().kind {
        erosion.detail = 4;
        erosion.directions[0].enabled = true;
        erosion.directions[0].amount = 0;
    }
    // Centre the use point on the slab so either approach can test the latch.
    let pos = scene.node(out.slab).unwrap().transform.translation;
    scene
        .node_mut(out.lever.unwrap())
        .unwrap()
        .transform
        .translation = pos;
    scene.node_mut(out.door).unwrap().transform.translation = pos;
    // Reuse the old ramp light at the lower gallery landing.
    let landing = scene
        .nodes()
        .iter()
        .find(|n| {
            n.name == "Ramp"
                && n.transform.translation[0] == 22400.0
                && n.transform.translation[2] == 30720.0
        })
        .ok_or("missing landing light")?
        .id;
    let light = scene.node_mut(landing).unwrap();
    light.name = "Sluice returning light".into();
    light.kind = NodeKind::PointLight {
        color: [87, 139, 210],
        intensity: 0.88,
        radius: 3.25,
    };
    *scene.world.grid_mut().unwrap() = world;
    for (name, pos) in [
        ("Crosscut wash", [13440., 1650., 17800.]),
        ("Crosscut west", [9650., 1260., 17920.]),
        ("Crosscut east", [17230., 1260., 17920.]),
        ("Bridge west", [10880., 6450., 17920.]),
        ("Bridge east", [16000., 6450., 17920.]),
        ("Latch", [22400., 5400., 34100.]),
        ("Spillway", [22400., 5400., 31100.]),
    ] {
        let id = scene.add_node(
            scene.root,
            name,
            NodeKind::PointLight {
                color: if name.starts_with("Bridge") {
                    [104, 157, 226]
                } else {
                    [72, 188, 232]
                },
                intensity: if name.starts_with("Bridge") {
                    1.28
                } else if name.starts_with("Crosscut") {
                    2.35
                } else {
                    1.6
                },
                radius: if name.starts_with("Bridge") {
                    3.35
                } else if name.starts_with("Crosscut") {
                    3.0
                } else {
                    2.2
                },
            },
        );
        scene.node_mut(id).unwrap().transform.translation = pos;
    }
    Ok(())
}

// Keep palette zero unused so streamed props can share a cutout CLUT.
fn sluice_texture(root: &Path) -> Result<(), String> {
    let palette = [
        [0, 0, 0],
        [4, 8, 12],
        [8, 13, 20],
        [13, 21, 29],
        [18, 29, 39],
        [25, 37, 49],
        [33, 47, 60],
        [43, 59, 74],
        [55, 73, 89],
        [69, 89, 104],
        [92, 114, 127],
        [134, 153, 163],
        [15, 54, 63],
        [26, 104, 111],
        [67, 185, 183],
        [177, 249, 231],
    ];
    fn grain(x: i32, y: i32) -> i32 {
        let mut h = (x as u32).wrapping_mul(0xa0761d65) ^ (y as u32).wrapping_mul(0x9e3779b9);
        h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
        (h >> 28) as i32 - 8
    }
    let texel = |x: i32, y: i32| -> u8 {
        let a = x.min(255 - x);
        let b = y.min(255 - y);
        let light = if y < 128 { 1 } else { -1 };
        let g = grain(x, y);
        let steel = |tone: i32| -> u8 {
            let brush = grain(x / 9, y) / 2 + grain(x, y / 51) / 2 + grain(x / 5, y / 13) / 3;
            let sheen = (48 - (x - 94 + y / 4).abs()).max(0) / 4;
            ((tone * 16 + g + brush + sheen + 4) / 16).clamp(1, 11) as u8
        };
        if a < 16 {
            return steel(
                [1, 1, 3, 7, 5, 4, 2, 1, 2, 3, 5, 8, 6, 4, 2, 1][a as usize]
                    + if y % 43 < 2 { -3 } else { 0 },
            );
        }
        if b < 9 {
            return steel([1, 2, 1, 5, 4, 3, 2, 1, 1][b as usize]);
        }
        // Paired cast shoes, with a lower step in the middle of the crown.
        let k = 127 - b;
        if k < 13 && a >= 60 + k / 2 {
            if k < 2 && (78..=126).contains(&a) && a != 88 {
                return if k == 0 { 15 } else { 14 };
            }
            if k <= 5 && a >= 74 {
                return if k < 3 { 13 } else { 12 };
            }
            return steel(
                [4, 3, 2, 1, 1, 2, 1, 1, 6 - light, 4, 3, 3, 2][k as usize]
                    + if a < 71 { 2 } else { 0 },
            );
        }
        let crown = (42 - a).max(0) + (a - 82).clamp(0, 19);
        let d = (b - 15 - crown)
            .min(a - 21)
            .min(114 - b + (63 - a).clamp(0, 9));
        if d < 0 {
            return steel(if d == -1 {
                2
            } else if d == -2 {
                6 - light
            } else if d < -7 {
                3
            } else {
                1
            });
        }
        if d < 6 {
            return steel(
                [8 + light, 6 + light, 5 + light, 4, 2, 7][d as usize] + if g == 7 { 2 } else { 0 },
            );
        }
        for (u, v) in [
            (31, 50),
            (31, 111),
            (54, 25),
            (78, 25),
            (111, 45),
            (112, 105),
            (49, 97),
        ] {
            let r = (a - u).pow(2) + (b - v).pow(2);
            if r <= 6 {
                return steel(if r <= 1 {
                    1
                } else if b > v {
                    8
                } else {
                    3
                });
            }
        }
        if a < 42 {
            if (57..=103).contains(&b) && (30..=35).contains(&a) {
                return steel(if b % 5 == 0 { 5 } else { 1 });
            }
            return steel(if a == 40 {
                1
            } else if a == 41 {
                7
            } else {
                5
            });
        }
        let inset = (a - 47)
            .min(b - 33 - (57 - a).max(0) - (a - 76).clamp(0, 24))
            .min(96 - b + (a - 70).clamp(0, 6));
        if inset >= 0 && a < 119 {
            if inset < 4 {
                return steel([2, 1, 3, 6 - light][inset as usize]);
            }
            let recess = (a - 62)
                .min(b - 49 - (a - 69).clamp(0, 25))
                .min(90 - b)
                .min(110 - a);
            if (0..=1).contains(&recess) {
                return steel(if recess == 0 { 3 } else { 6 });
            }
            return steel(4 + (b - 44) / 29);
        }
        if a >= 119 {
            return steel([8, 5, 4, 3, 2, 1, 5, 3, 1][(a - 119) as usize]);
        }
        steel(6)
    };
    let indices = (0..16384)
        .map(|i| {
            let x = i % 128 * 2;
            let y = i / 128 * 2;
            let samples = [
                texel(x, y),
                texel(x + 1, y),
                texel(x, y + 1),
                texel(x + 1, y + 1),
            ];
            let peak = *samples.iter().max().unwrap();
            if peak >= 12 {
                peak
            } else {
                (samples.iter().sum::<u8>() + 1 + ((x ^ y) & 2) as u8) / 4
            }
        })
        .collect::<Vec<_>>();
    let bytes = psxed_tex::encode_indexed_psxt(
        128,
        128,
        psxed_tex::PsxtDepth::Bit4,
        &indices,
        &palette,
        true,
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(root.join("sluice.psxt"), bytes).map_err(|e| e.to_string())
}
// Mark the two high approaches to the lower crossing with a matching
// section from Rib Hall. Mirror the depth of the pressing on the return
// climb so the lit face always looks down toward the low passage.
fn spillway_frames(
    scene: &mut psxed_project::Scene,
    hall: &psxed_project::grid::GridRoom,
) -> Result<(), String> {
    use psxed_project::{
        grid::{tree::edge_overrides::leaf_edge_key, LeafKey, WallEdge},
        NodeKind,
    };
    for (x, z, uphill, old_light_z) in [(16, 9, false, 12800.), (2, 20, true, 25600.)] {
        let ramp = &mut scene.world.grid_mut().unwrap().rooms[1];
        let mut grade = None;
        for lane in x..x + 3 {
            let panel = ramp.take_sector(lane, z - 4).ok_or("missing ramp tread")?;
            let [n, ne, se, s] = panel.ground_floor().ok_or("missing ramp grade")?.heights;
            let h = [n, (n + s) / 2, s];
            assert_eq!([n, s], [ne, se], "spillway has crossfall");
            assert_eq!(*grade.get_or_insert(h), h, "spillway grade mismatch");
        }
        let grade = grade.unwrap();
        // Keep the sloped toes, both shoulders and the two-piece notch.
        // The central four half-columns follow the exact existing tread.
        for (col, sx) in [2, 8, 10, 12, 14, 20].into_iter().enumerate() {
            for row in 0..2 {
                let src_row = if uphill { 1 - row } else { row };
                let (src, sample) = hall
                    .leaf_at([sx, 8 + 2 * src_row as i32])
                    .ok_or("missing spillway profile")?;
                let mut section = sample.clone();
                let key = LeafKey::new(
                    3,
                    4 * x as i32 + 2 * col as i32,
                    4 * z as i32 + 2 * row as i32,
                )
                .ok_or("invalid spillway key")?;
                let a = grade[row];
                let b = grade[row + 1];
                for (i, base) in [a, a, b, b].into_iter().enumerate() {
                    let f = &mut section.ground_floor_mut().unwrap().heights[i];
                    if (1..5).contains(&col) {
                        assert_eq!(*f, 0, "ridge in spillway walking lane");
                    }
                    *f += base;
                    section.ground_ceiling_mut().unwrap().heights[i] += base;
                }
                ramp.insert_leaf(key, section)
                    .map_err(|e| format!("{e:?}"))?;
                // Carry over the lamp at each toe and the original flange UVs.
                for edge in [WallEdge::North, WallEdge::West, WallEdge::East] {
                    let src_key = leaf_edge_key(src, edge);
                    if let Some(finish) = hall.edge_overrides.get(&src_key) {
                        let side = if uphill && edge == WallEdge::North {
                            WallEdge::South
                        } else {
                            edge
                        };
                        ramp.edge_overrides
                            .edit(leaf_edge_key(key, side), |v| *v = finish.clone());
                    }
                }
            }
        }
        let cx = (x as f32 + 1.5) * 1280.;
        let id = scene
            .nodes()
            .iter()
            .find(|n| {
                n.name == "Ramp"
                    && n.transform.translation[0] == cx
                    && n.transform.translation[2] == old_light_z
            })
            .ok_or("missing spillway light")?
            .id;
        let light = scene.node_mut(id).unwrap();
        light.name = if uphill {
            "West return rib"
        } else {
            "East descent rib"
        }
        .into();
        let lip = if uphill { 0.75 } else { 0.25 };
        light.transform.translation =
            [cx, grade[1] as f32 * 1.25 + 1450., (z as f32 + lip) * 1280.];
        light.kind = NodeKind::PointLight {
            color: [130, 192, 255],
            intensity: 1.65,
            radius: 2.65,
        };
    }
    Ok(())
}

// The light slit at the end of the bridge is an opening into the shell.
// Behind it the walk turns west, climbs over the corner buttress, then
// returns south on the gallery side of the wall above the ladder.
fn gauge_walk(scene: &mut psxed_project::Scene) -> Result<(), String> {
    use psxed_project::{
        grid::walk::{self, Spawn, WalkLimits},
        NodeKind,
    };
    let world = scene.world.grid_mut().ok_or("missing gauge room")?;
    // Restore the wall and collision where the original east lane crossed
    // the seam. Both rooms had an explicit open edge here.
    for room in &mut world.rooms[1..=2] {
        room.edge_overrides.retain(|k| {
            !(k.x == 48 && k.z == 16 && k.len == 4 && k.axis == psxed_project::grid::Axis::X)
        });
    }
    for (x, left, right) in [(9, 5120, 5888), (10, 5888, 5888), (11, 5888, 5120)] {
        let cell = world.rooms[1]
            .sector_mut(x, 0)
            .ok_or("missing north landing")?;
        let top = cell.ground_ceiling_mut().ok_or("missing north lintel")?;
        top.heights[0] = left;
        top.heights[1] = right;
    }
    let court = &mut world.rooms[2];
    // At the landing, frame the Weigh House with a three-sector throat.
    // Keep the floor level across the seam and flare the soffit into the
    // existing six-sector rib corridor. The cook derives the smaller portal.
    for x in [4, 8, 9] {
        court.take_sector(x, 21).ok_or("missing entrance jamb")?;
    }
    for (x, left, right) in [(5, 2048, 2816), (6, 2816, 2816), (7, 2816, 2048)] {
        let cell = court.sector_mut(x, 21).ok_or("missing entrance tread")?;
        let ceiling = cell.ground_ceiling_mut().ok_or("missing entrance soffit")?;
        ceiling.heights = [left, right, 3584, 3584];
    }
    // Keep the gauge's authored wall bands and the exact horizontal joint
    // in the cyan strip. Cut the sill down to the walk and lift its visor.
    for x in 6..=8 {
        for (z, n, s) in [(3, 160, 0), (2, 576, 160), (1, 576, 576), (0, 576, 576)] {
            let cell = court.sector_mut(x, z).ok_or("missing gauge throat")?;
            cell.ground_floor_mut().unwrap().heights = [n, n, s, s];
            if z <= 2 {
                let top = match z {
                    0 => 3456,
                    1 => 3712,
                    _ => 4352,
                };
                let left = if x == 6 { 384 } else { 0 };
                let right = if x == 8 { 384 } else { 0 };
                cell.ground_ceiling_mut().unwrap().heights =
                    [top - left, top - right, top - right, top - left];
            }
        }
    }
    // Copy the walkway's World UVs rather than fitting a long panel
    // through the bend. The full-width landing keeps the turn level.
    let plain = court.sector(7, 3).unwrap().clone();
    let edge = court.sector(5, 4).unwrap().clone();
    for x in 1..=5 {
        let rise = [2048, 2048, 2048, 1536, 1024, 576];
        let (west, east) = (rise[x - 1], rise[x]);
        if x >= 3 {
            // An observation slot follows the incline. Its raised sill keeps
            // the gallery separate from the court while the orbit can swing
            // into the reveal. Flare both edges towards the arena.
            let mut reveal = edge.clone();
            reveal.ground_floor_mut().unwrap().heights =
                [west + 960, east + 960, east + 768, west + 768];
            reveal.ground_ceiling_mut().unwrap().heights =
                [west + 2112, east + 2112, east + 2304, west + 2304];
            court.set_sector(x, 2, Some(reveal));
        }
        for z in 0..=if x < 3 { 5 } else { 1 } {
            let mut cell = if z == 0 || x == 1 {
                edge.clone()
            } else {
                plain.clone()
            };
            cell.ground_floor_mut().unwrap().heights = [west, east, east, west];
            let roof = cell.ground_ceiling_mut().unwrap();
            let crown = if z == 3 { 2688 } else { 3200 };
            let (l, r) = match x {
                1 => (448, 0),
                2 => (0, 448),
                _ => (0, 0),
            };
            let (a, b) = if x > 2 && z == 0 {
                (384, 0)
            } else if x > 2 {
                (0, 384)
            } else {
                (0, 0)
            };
            roof.heights = [
                west + crown - l - a,
                east + crown - r - a,
                east + crown - r - b,
                west + crown - l - b,
            ];
            court.set_sector(x, z, Some(cell));
        }
    }
    // Preserve traversal both ways even if the ladder is never used.
    let stops = [[11, -14], [11, -18], [8, -18], [5, -17], [5, -14], [5, -10]];
    for cell in [stops[0], stops[5]] {
        let check = walk::analyse(world, &[Spawn { room: 2, cell }], &WalkLimits::DEFAULT)
            .ok_or("invalid gauge walk units")?;
        for to in stops {
            let p = check.rooms[2].cell(to).ok_or("missing gauge walk floor")?;
            if !check.reach_ran || p.unreachable || !p.standable {
                return Err(format!("gauge walk blocked {cell:?} to {to:?}"));
            }
        }
    }
    for (name, point, color) in [
        (
            "Gauge / inside lip",
            [11520., 6420., -21520.],
            [76, 169, 241],
        ),
        (
            "Gauge / west bend",
            [8180., 7850., -21800.],
            [138, 193, 251],
        ),
        (
            "Gauge / gallery return",
            [7720., 7700., -17400.],
            [81, 151, 221],
        ),
    ] {
        let lamp = scene.add_node(
            scene.root,
            name,
            NodeKind::PointLight {
                color,
                intensity: 2.65,
                radius: 3.25,
            },
        );
        scene.node_mut(lamp).unwrap().transform.translation = point;
    }
    Ok(())
}
