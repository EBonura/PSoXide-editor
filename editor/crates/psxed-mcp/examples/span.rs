//! Optional crossing over the open return channel. The original Cleft stays playable.
#[path = "cleft/lining.rs"]
mod lining;
use psxed_project::{
    grid::{
        walk::{self, Spawn, WalkLimits},
        GridSector, GridSurface,
    },
    NodeKind, ProjectDocument,
};
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new("projects/cortex-span");
    let mut p = ProjectDocument::load_from_path("projects/cortex-cleft/project.ron")?;
    p.name = "Cortex Ignition / The return channel".into();
    let rock = p
        .resources
        .iter()
        .find(|r| r.name == "Arch / basalt")
        .ok_or("missing basalt")?
        .id;
    let deck = p
        .resources
        .iter()
        .find(|r| r.name == "Weigh House / deck")
        .ok_or("missing deck")?
        .id;
    let fitting = |name: &str| {
        p.resources
            .iter()
            .find(|r| r.name == name)
            .map(|r| r.id)
            .ok_or_else(|| format!("missing {name}"))
    };
    let runner = fitting("Weigh House / runner")?;
    let brace = fitting("Weigh House / upright")?;
    let vent = fitting("Weigh House / vent")?;
    let s = p.active_scene_mut();
    let court_hook = s
        .nodes()
        .iter()
        .find(|n| n.name == "Weigh House / broken crown")
        .ok_or("missing court hook")?
        .id;
    s.remove_node(court_hook);
    // The east walk and lift still lead to the old checkpoint. This is the
    // first fragment, held stationary above the far landing.
    for (name, point) in [
        ("Assay shelf / fracture", [14912., 7680., -36960.]),
        ("Assay shelf / balance", [14720., 5600., -37760.]),
        ("West fin / witness", [14720., 1600., -35200.]),
        ("Cleft / west vein", [14336., 2700., -34100.]),
        ("Cleft / north reflection", [14720., 6864., -36608.]),
        ("Cleft / reflected sky", [11360., 5300., -32800.]),
        ("Cleft / seam", [14720., 4480., -28928.]),
    ] {
        let id = s
            .nodes()
            .iter()
            .find(|n| n.name == name)
            .ok_or_else(|| format!("missing {name}"))?
            .id;
        let n = s.node_mut(id).unwrap();
        n.transform.translation = point;
        if name == "West fin / witness" {
            n.name = "Sediment trap / witness".into();
        }
    }
    let world = s.world.grid_mut().unwrap();
    let r = &mut world.rooms[3];
    assert_eq!(r.origin, [7, -32]);
    assert_eq!(r.y_offset, 3072);
    r.name = "Return channel".into();
    r.ambient = [51, 67, 91];
    r.defaults.open_wall = 720;
    // Keep the three sloping bays and their last load-bearing rib at the mouth.
    // The west truss rises to the dock. The east truss descends into the sump
    // so a fall anywhere in the channel always has a route out.
    let base = r.sector(4, 11).unwrap().ground_floor().unwrap().heights[0];
    let ramp_step = 320;
    let rise = 5 * ramp_step;
    for z in 0..=10 {
        for x in 0..9 {
            let (north, south, material) = match (x, z) {
                (_, 0..=1) | (0 | 8, _) => {
                    r.set_sector(x, z, None);
                    continue;
                }
                (_, 9..=10) => (base, base, deck),
                (1..=2 | 6..=7, 4..=8) => {
                    let step = if x <= 2 { ramp_step } else { -ramp_step };
                    let y = base + (9 - z as i32) * step;
                    (y, y - step, if x == 2 || x == 6 { runner } else { deck })
                }
                (1..=6, 2..=3) => (base + rise, base + rise, deck),
                _ => (base - rise, base - rise, rock),
            };
            let mut floor = GridSurface::flat(north, Some(material));
            floor.heights = [north, north, south, south];
            let mut sector = GridSector::with_surfaces(Some(floor), None);
            if z == 4 || z == 3 {
                sector.set_ground_wall_material(Some(if x == 4 { vent } else { brace }));
            }
            r.set_sector(x, z, Some(sector));
        }
    }
    lining::join(r)?;
    // Capsule step tolerance can mask a broken seam. Check both corners
    // at each joint on the way in, the climb, and the escape from the sump.
    let floor = |x, z| r.sector(x, z).unwrap().ground_floor().unwrap().heights;
    for (x, range) in [
        (3, 10..13),
        (4, 10..13),
        (5, 10..13),
        (1, 2..10),
        (2, 2..10),
        (6, 4..10),
        (7, 2..10),
    ] {
        for z in range {
            let north = floor(x, z);
            let south = floor(x, z + 1);
            assert_eq!(
                [north[3], north[2]],
                [south[0], south[1]],
                "step at {x},{z}"
            );
        }
    }
    // Take the old doorway out of the flight path. Reuse the four horizon
    // tiles and the basalt ridge mesh as the near edge of the monolith.
    r.planes.retain(|p| p.fullbright);
    for panel in &mut r.planes {
        panel.center[1] += 2912;
        if panel.rotation[0] != 0 {
            panel.size[0] = 6144;
            panel.center[0] = if panel.center[0] < 11000 { 7232 } else { 16320 };
            panel.center[2] = if panel.center[2] < -28608 {
                -29632
            } else {
                -23488
            };
        }
    }
    // Leave the flight axis dark. The two basalt tips frame the handhold
    // at different heights and stay outside the middle two deck panels.
    let ridge = &mut r.meshes[0];
    ridge.position = [9984, base + rise, -30464];
    ridge.scale = [304, 504, 80];
    let mut spur = ridge.clone();
    spur.position = [13568, base + rise, -30464];
    spur.scale = [272, 296, 80];
    let asset = &mut world.mesh_assets[usize::from(ridge.asset)];
    let psxed_project::grid::MeshKind::Imported(m) = &mut asset.kind else {
        return Err("expected the imported Cleft keystone".into());
    };
    // The former underside now sits at eye height. Give each slanted cheek
    // a full basalt tile, retaining the luminous hairline at the fold.
    for (face, uv) in [
        (0, [[62, 63], [62, 0], [0, 0], [0, 0]]),
        (2, [[1, 63], [63, 0], [1, 0], [1, 0]]),
        (3, [[0, 63], [63, 63], [56, 0], [56, 0]]),
        (5, [[0, 63], [63, 63], [7, 0], [7, 0]]),
    ] {
        m.faces[face].uv = uv;
    }
    psxed_project::grid::edit::meshes::place_mesh(world, 3, spur)
        .map_err(|e| format!("east spur: {e:?}"))?;
    // Both ends, both turns, every ramp and the bottom must be mutually
    // reachable on foot, including after an unplanned drop.
    for spawn in [[11, -19], [11, -30], [11, -26]] {
        let reach = walk::analyse(
            world,
            &[Spawn {
                room: 3,
                cell: spawn,
            }],
            &WalkLimits::DEFAULT,
        )
        .ok_or("grid units")?;
        for z in -30..=-22 {
            for x in 8..=14 {
                let cell = reach.rooms[3].cell([x, z]).ok_or("missing sector")?;
                if !reach.reach_ran || !cell.standable || cell.unreachable {
                    return Err(format!("no walk from {spawn:?} to {x},{z}").into());
                }
            }
        }
    }
    let hooks = s
        .nodes()
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::HookPoint))
        .count();
    assert_eq!(hooks, 1);
    let summary = psxed_mcp::grid::read::cook_check(&p, root);
    println!("{summary}");
    if !summary.starts_with("cook: OK") {
        return Err("channel cook failed".into());
    }
    p.save_to_path(root.join("project.ron"))?;
    Ok(())
}
