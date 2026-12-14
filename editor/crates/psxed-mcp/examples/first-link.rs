//! Join two authored modules without altering either source scene.
#[path = "link/press.rs"]
mod press;
use psxed_project::{
    grid::walk::{self, Spawn, WalkLimits},
    NodeId, NodeKind, ProjectDocument, Scene,
};
use std::path::Path;

fn copy_tree(src: &Scene, dst: &mut Scene, node: NodeId, parent: NodeId) -> NodeId {
    let n = src.node(node).unwrap();
    let id = dst.add_node(parent, n.name.clone(), n.kind.clone());
    dst.node_mut(id).unwrap().transform = n.transform.clone();
    for &child in &n.children {
        copy_tree(src, dst, child, id);
    }
    id
}

fn main() -> Result<(), String> {
    let root = Path::new("projects/cortex-link");
    let load = |name: &str| {
        ProjectDocument::load_from_path(format!("projects/cortex-{name}/project.ron"))
            .map_err(|e| e.to_string())
    };
    let mut p = load("intake")?;
    let court = load("exchange")?;
    p.name = "Cortex Ignition / Counterflow to the Weigh House".into();
    let gauge = |doc: &ProjectDocument| {
        doc.resources
            .iter()
            .find(|r| r.name == "Intake / gauge")
            .map(|r| r.id)
            .ok_or("missing gauge")
    };
    let old = gauge(&court)?;
    let new = gauge(&p)?;
    let src = court.active_scene();
    let dst = p.active_scene_mut();
    let sample = dst
        .nodes()
        .iter()
        .find(|n| n.name == "Sample")
        .ok_or("missing sample light")?
        .id;
    dst.remove_node(sample);
    for n in src.nodes().iter().filter(|n| n.parent == Some(src.root)) {
        if matches!(n.kind, NodeKind::PointLight { .. }) || n.name == "Weigh house / first sorter" {
            let id = copy_tree(src, dst, n.id, dst.root);
            let t = &mut dst.node_mut(id).unwrap().transform.translation;
            for (a, d) in t.iter_mut().zip([5120., 3840., -23040.]) {
                *a += d;
            }
        }
    }
    // Fully roofed interior. No exterior atlas has a sightline here.
    if let NodeKind::World { sky, .. } = &mut dst.node_mut(dst.root).unwrap().kind {
        sky.mode = psxed_project::SkyMode::Off;
        sky.lower_color = [3, 5, 9];
    }
    let world = dst.world.grid_mut().ok_or("missing grid")?;
    let hall = &mut world.rooms[0];
    let keys: Vec<_> = hall
        .leaves()
        .filter(|(k, _)| k.z < 16)
        .map(|(k, _)| k)
        .collect();
    for k in keys {
        hall.remove_leaf(k);
    }
    hall.edge_overrides.retain(|k| k.z >= 16);
    hall.trim_empty();
    let mut room = src.world.grid().unwrap().rooms[0].clone();
    for band in room.band_sets.iter_mut().flat_map(|s| &mut s.bands) {
        if band.material == Some(old) {
            band.material = Some(new);
        }
    }
    // The portal builder samples whole sectors. Keep the rib shoulders
    // subdivided inside the tunnel and give the seam a full-width sill.
    for z in [18, 21] {
        for x in 4..10 {
            if z == 18 && !matches!(x, 6 | 7) {
                continue;
            }
            let mut sector = room.sector(x, z - 1).unwrap().clone();
            if z == 18 {
                sector.ground_ceiling_mut().unwrap().heights = [2816; 4];
            }
            for key in room
                .leaves_in_cell(x, z)
                .into_iter()
                .map(|(k, _)| k)
                .collect::<Vec<_>>()
            {
                room.remove_leaf(key);
            }
            room.set_sector(x, z, Some(sector));
        }
    }
    assert!(room.translate([4, -18]));
    room.y_offset = 3072;
    world.stream.flood.on = true;
    world.stream.flood.near_radius = 12;
    world.stream.flood.res_radius = 13;
    world.stream.active_radius = 6;
    world.stream.lead_radius = 2;
    let hall = world.rooms.remove(0);
    let cuts = [4, 26, 39];
    for pair in cuts.windows(2).rev() {
        let mut part = hall.clone();
        if pair[0] < 26 {
            part.defaults.bands = None;
        }
        part.name = format!("Counterflow {}–{}", pair[0], pair[1]);
        let keys: Vec<_> = part
            .leaves()
            .filter(|(k, _)| !(pair[0]..pair[1]).contains(&k.cell()[1]))
            .map(|(k, _)| k)
            .collect();
        for k in keys {
            part.remove_leaf(k);
        }
        part.edge_overrides
            .retain(|k| (pair[0] * 4..=pair[1] * 4).contains(&k.z));
        part.trim_empty();
        world.rooms.push(part);
    }
    world.rooms.push(room);
    use psxed_project::grid::{tree::edge_overrides::leaf_edge_key, LeafKey, WallEdge};
    for (i, &boundary) in cuts[..cuts.len() - 1].iter().rev().enumerate() {
        let xs = match boundary {
            4 => 9..13,
            26 => 10..11,
            _ => 0..21,
        };
        for x in xs {
            for (idx, z, edge) in [
                (i, boundary, WallEdge::North),
                (i + 1, boundary - 1, WallEdge::South),
            ] {
                let key = leaf_edge_key(LeafKey::sector([x, z]), edge);
                world.rooms[idx].edge_overrides.edit(key, |v| {
                    v.hidden = true;
                    v.solid = Some(false);
                });
            }
        }
    }
    let stops = [
        [17, 37],
        [10, 24],
        [3, 15],
        [10, 15],
        [17, 15],
        [10, 4],
        [10, 3],
        [11, -11],
    ]
    .map(|cell| {
        let i = world
            .rooms
            .iter()
            .position(|r| r.local(cell).is_some())
            .unwrap();
        (i, cell)
    });
    for (room, cell) in stops {
        let a = walk::analyse(world, &[Spawn { room, cell }], &WalkLimits::DEFAULT)
            .ok_or("invalid scale")?;
        for (i, to) in stops {
            let t = a.rooms[i]
                .cell(to)
                .ok_or_else(|| format!("no floor {to:?}"))?;
            if !a.reach_ran || !t.standable || t.unreachable {
                return Err(format!("{cell:?} to {to:?} fails"));
            }
        }
    }
    println!("{} walk checks passed", stops.len().pow(2));
    press::finish(&mut p, root)?;
    let report = psxed_mcp::grid::read::cook_check(&p, root);
    println!("{report}");
    if !report.starts_with("cook: OK") {
        return Err("cook failed".into());
    }
    p.save_to_path(root.join("project.ron"))
        .map_err(|e| e.to_string())
}
