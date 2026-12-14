//! Introductory encounter. Requires the local bay capture changes.
//! Use the SDK overlay described in docs/grid/mcp-guide.md.
use psxed_project::{
    grid::{
        edit::verbs::{
            bay_corridor::rib_corridor,
            capture::{repeat_bay, Along, BayTemplate},
            style::Roles,
        },
        walk::{self, Spawn, WalkLimits},
        GridRoom, GridSector, GridSurface,
    },
    MaterialResource, NodeKind, ProjectDocument, ResourceData, ResourceId,
};
use std::path::Path;
fn mat(id: u16) -> Option<ResourceId> {
    Some(ron::from_str(&format!("({id})")).unwrap())
}
fn pos(x: f32, y: f32, z: f32) -> [f32; 3] {
    [1280. * x, 1.25 * y, 1280. * z]
}

// The two flanks open into observation galleries beyond the combat floor.
// The wall kicks follow the shape of the corners, pulling the roof inward
// as the floor turns up. Keep the centre flat for a missed first attack.
fn chamber() -> GridRoom {
    let mut room = GridRoom::new_derived("The weigh house", 14, 22);
    room.defaults.wall_material = mat(236);
    room.ambient = [29, 36, 49];
    for x in 0i32..14 {
        for z in 3i32..16 {
            let dx = (2 * x - 13).abs();
            let dz = (z - 9).abs() * 2;
            if dx + dz > 20 {
                continue;
            }
            let side = dx >= 11 && dz <= 6;
            let beam = matches!(z, 5 | 9 | 13);
            let section = |u: i32, v: i32| {
                let d = (u - 7).abs();
                let a = (2 * v - 19).abs();
                let haunch = (d - 5).max(0);
                let toe = if side {
                    2048 + haunch * 512
                } else if a >= 11 && d > 2 {
                    (a - 11) * 352
                } else {
                    haunch * 944
                };
                let roof = if side {
                    8192
                } else if beam {
                    [4992, 4992, 5376, 5376, 5376, 4288, 3200, 3072][d as usize]
                } else {
                    7680 - d * 256 - haunch * 768
                };
                (toe, roof)
            };
            let corners =
                [(x, z), (x + 1, z), (x + 1, z + 1), (x, z + 1)].map(|(u, v)| section(u, v));
            let strip = if dx >= 11 {
                239
            } else if dx == 9 || dz == 10 {
                238
            } else if matches!(x, 5 | 8) {
                358
            } else {
                237
            };
            let mut floor = GridSurface::flat(0, mat(strip));
            floor.heights = corners.map(|p| p.0);
            let mut ceiling = GridSurface::flat(0, mat(if beam { 238 } else { 236 }));
            ceiling.heights = corners.map(|p| p.1);
            let mut sector = GridSector::with_surfaces(Some(floor), Some(ceiling));
            sector.set_ground_wall_material(mat(if beam { 242 } else { 236 }));
            room.set_sector(x as usize, z as usize, Some(sector));
        }
    }
    room
}
fn main() -> Result<(), String> {
    let root = Path::new("projects/cortex-exchange");
    let mut p = ProjectDocument::load_from_path("projects/rib-room-h/project.ron")
        .map_err(|e| e.to_string())?;
    p.name = "Cortex Ignition / The weigh house".into();
    let mut ink = MaterialResource::opaque(Some("level_textures/intake_gauge.psxt".into()));
    ink.tint = [205, 240, 250];
    p.add_resource("Intake / gauge", ResourceData::Material(ink));
    let saved = std::fs::read_to_string("projects/cortex-intake/styles/Pressure gauge.bay.ron")
        .map_err(|e| e.to_string())?;
    let bay: BayTemplate = ron::from_str(&saved).map_err(|e| e.to_string())?;
    let roles = Roles::graybox(&p);
    let gauge = bay.bound_to(&p, roles);
    let passage = rib_corridor().bound_to(&p, roles);
    let eye = [8960, 2410, 19968];
    let aim = [8960, 1280, 9600];
    let (yaw, pitch) = psxed_mcp::shot::heading_toward(eye, aim)?;
    p.editor_camera.orbit_target = aim;
    p.editor_camera.orbit_radius = 10429;
    p.editor_camera.orbit_yaw_q12 = yaw;
    p.editor_camera.orbit_pitch_q12 = pitch;
    let s = p.active_scene_mut();
    let nodes: Vec<_> = s
        .nodes()
        .iter()
        .filter(|n| n.parent == Some(s.root))
        .map(|n| (n.id, n.name.clone()))
        .collect();
    for (id, name) in nodes {
        let place = match name.as_str() {
            "Aletha (Player)" => pos(7., 0., 19.4),
            "Tunnel checkpoint" => pos(8., 0., 18.5),
            "Duel Light Enemy" => {
                let children = s.node(id).unwrap().children.clone();
                for child in children {
                    if let NodeKind::CharacterController {
                        settings: Some(settings),
                        ..
                    } = &mut s.node_mut(child).unwrap().kind
                    {
                        let ai = settings.enemy.as_mut().ok_or("missing light behaviour")?;
                        ai.training = false;
                        ai.aggro_radius = 6144;
                        ai.reaction_ticks = 96;
                        ai.attack_cooldown_ticks = 80;
                        ai.patrol_offset = [0, 0, 0];
                        let stats = settings.combat.as_mut().ok_or("missing health settings")?;
                        stats.max_health = 120;
                    }
                }
                s.node_mut(id).unwrap().name = "Weigh house / first sorter".into();
                pos(7., 0., 7.5)
            }
            _ => {
                s.remove_node(id);
                continue;
            }
        };
        s.node_mut(id).unwrap().transform.translation = place;
    }
    let w = s.world.grid_mut().ok_or("no grid")?;
    w.rooms = vec![chamber()];
    w.mesh_assets.clear();
    repeat_bay(w, 0, &passage, [4, 16], Along::Z, 2, 0).map_err(|e| e.describe())?;
    repeat_bay(w, 0, &gauge, [6, 0], Along::Z, 1, 0).map_err(|e| e.describe())?;
    if !w.rooms[0]
        .band_sets
        .iter()
        .any(|s| s.name == "Gauge / horizon")
    {
        return Err("Missing gauge bands. Build with the local SDK capture module.".into());
    }
    let stops = [[7, 19], [7, 15], [4, 9], [9, 9], [7, 7], [7, 4]];
    for cell in stops {
        let a = walk::analyse(w, &[Spawn { room: 0, cell }], &WalkLimits::DEFAULT)
            .ok_or("invalid scale")?;
        for to in stops {
            let t = a.rooms[0].cell(to).ok_or("missing floor")?;
            if !a.reach_ran || !t.standable || t.unreachable {
                return Err(format!("{cell:?} to {to:?} fails"));
            }
        }
    }
    let mut lamp = |x, y, z, color, intensity, radius| {
        let id = s.add_node(
            s.root,
            "Recess",
            NodeKind::PointLight {
                color,
                intensity,
                radius,
            },
        );
        s.node_mut(id).unwrap().transform.translation = pos(x, y, z);
    };
    for z in [17., 20.] {
        for x in [5.5, 8.5] {
            lamp(x, 520., z, [203, 222, 253], 1.6, 2.8);
            lamp(x, 2870., z, [153, 190, 226], 1.6, 2.2);
        }
    }
    for z in [5.5, 9.5, 13.5] {
        for x in [2.5, 11.5] {
            lamp(x, 550., z, [165, 205, 245], 1.7, 3.4);
            lamp(x, 3392., z + 1., [155, 193, 240], 2., 4.);
        }
    }
    lamp(7., 3000., 8., [196, 214, 239], 1.8, 5.7);
    lamp(7.5, 1800., 1., [38, 162, 255], 3.4, 3.5);
    lamp(7., 1150., 14., [162, 196, 240], 0.95, 3.3);
    let report = psxed_mcp::grid::read::cook_check(&p, root);
    println!("{report}");
    if !report.starts_with("cook: OK") {
        return Err("cook failed".into());
    }
    p.save_to_path(root.join("project.ron"))
        .map_err(|e| e.to_string())
}
