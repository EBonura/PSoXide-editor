//! West gallery → transfer elbow → inspection slit. The room stays open
//! through the original west jamb. A shared grid lets the sampler, camera
//! and player follow the same sloping coves as the original rib hall.
use super::mat;
use psxed_project::grid::{
    bands::{Anchor, BandSet, MAX_BAND_SETS},
    tree::edge_overrides::leaf_edge_key,
    walk::{self, Spawn, WalkLimits},
    Axis, EdgeKey, GridRoom, GridSector, GridSplit, GridSurface, GridWorld, LeafKey, WallEdge,
};

const DECK: i32 = 3584;
const SOFFIT: i32 = 7168;

fn insert(room: &mut GridRoom, k: LeafKey, s: GridSector) -> Result<(), String> {
    if room
        .insert_leaf(k, s)
        .map_err(|e| format!("gallery {k:?}: {e:?}"))?
        .is_some()
    {
        return Err(format!("gallery overlaps a leaf at {k:?}"));
    }
    Ok(())
}

// The gallery's last three sectors are a complete rib bay with half-sector
// flanges. Repeat it west, then transpose its profile onto the north run.
// Coordinates below are world clicks, including the wall addresses.
fn bay(room: &mut GridRoom, north: bool) -> Result<(), String> {
    let map = |x: i32, z: i32| {
        if north {
            (78 * 4 + z - 4 * 4, 4 + x - 87 * 4)
        } else {
            (x - 3 * 4, z)
        }
    };
    let cells: Vec<_> = room
        .leaves()
        .filter(|(k, _)| (348..360).contains(&k.x) && (16..40).contains(&k.z))
        .map(|(k, s)| (k, s.clone()))
        .collect();
    if cells.is_empty() {
        return Err("missing gallery rib bay".into());
    }
    for (mut key, mut sector) in cells {
        (key.x, key.z) = map(key.x, key.z);
        if north {
            // Reflect across NW–SE. The diagonal itself stays the same.
            let transpose = |s: &mut GridSurface| s.heights.swap(1, 3);
            if let Some(s) = sector.ground_floor_mut() {
                transpose(s);
            }
            if let Some(s) = sector.ground_ceiling_mut() {
                transpose(s);
            }
        }
        insert(room, key, sector)?;
    }
    let edges: Vec<_> = room
        .edge_overrides
        .iter()
        .filter(|(k, _)| (348..360).contains(&k.x) && (16..=40).contains(&k.z))
        .map(|(k, e)| (*k, e.clone()))
        .collect();
    for (k, e) in edges {
        let (x, z) = map(k.x, k.z);
        let axis = match (north, k.axis) {
            (true, Axis::X) => Axis::Z,
            (true, Axis::Z) => Axis::X,
            _ => k.axis,
        };
        room.edge_overrides
            .edit(EdgeKey { x, z, axis, ..k }, |v| *v = e);
    }
    Ok(())
}

pub fn connect(world: &mut GridWorld, hall: usize) -> Result<(), String> {
    let mut room = world.rooms.get(hall).ok_or("missing sorting hall")?.clone();
    let surface_material = |x, z| {
        room.leaf_at([x * 4, z * 4])
            .and_then(|(_, s)| s.ground_floor())
            .and_then(|s| s.tri_a.material)
            .ok_or("missing gallery material")
    };
    let panel = surface_material(88, 4)?;
    let deck = surface_material(88, 6)?;
    let steel = mat(358).ok_or("missing lip steel")?;
    room.grow_to_include(
        i64::from(78 - room.origin[0]),
        i64::from(-1 - room.origin[1]),
    );
    bay(&mut room, false)?;
    bay(&mut room, true)?;

    // Match the stub's 1024 rise and 1280 ceiling rake around the bend.
    // The diagonal in the inside corner leaves the full four-sector lane.
    for x in 78..84 {
        for z in 4..10 {
            let profile = [(x, z), (x + 1, z), (x + 1, z + 1), (x, z + 1)]
                .map(|(u, v)| i32::from(u == 78 || v == 10 || (u == 84 && v == 4)));
            let cove = profile.contains(&1);
            let mut floor = GridSurface::flat(DECK, Some(if cove { panel } else { deck }));
            let mut ceiling = GridSurface::flat(SOFFIT, Some(panel));
            floor.heights = profile.map(|h| DECK + 1024 * h);
            ceiling.heights = profile.map(|h| SOFFIT - 1280 * h);
            if x == 78 && z == 9 {
                floor.split = GridSplit::NeSw;
                ceiling.split = GridSplit::NeSw;
            }
            insert(
                &mut room,
                LeafKey::sector([x, z]),
                GridSector::with_surfaces(Some(floor), Some(ceiling)),
            )?;
        }
    }
    // A low observation slit is cut into the bulkhead. Two stepped reveals
    // surround a recessed industrial sill. There is no separate prop mesh.
    for x in 79..83 {
        for z in -1..=0 {
            let reveal = if z == 0 { 0 } else { 256 };
            let side = if x == 79 || x == 82 { 256 } else { 0 };
            let mut s = GridSector::with_surfaces(
                Some(GridSurface::flat(DECK + 1024 + side + reveal, Some(steel))),
                Some(GridSurface::flat(
                    SOFFIT - 1024 - side - reveal,
                    Some(panel),
                )),
            );
            s.set_ground_wall_material(Some(if z == 0 { steel } else { panel }));
            insert(&mut room, LeafKey::sector([x, z]), s)?;
        }
    }
    // The slit shares the bay's lip steel and lamp stock. The recessed
    // light is at one absolute height across all four sections, including
    // the two short ends. A single trim rule frames both sill and lintel.
    if room.band_sets.len() + 2 > MAX_BAND_SETS {
        return Err("no wall bands available for the inspection slit".into());
    }
    let rim_index = room.band_sets.len() as u8;
    let mut rim = BandSet::single("Inspection / steel jamb", Some(steel));
    rim.insert_line(0, Anchor::Bottom(128));
    rim.insert_line(1, Anchor::Top(128));
    rim.set_band_material(1, mat(239));
    let mut strip = BandSet::single("Inspection / signal line", mat(238));
    for (i, y) in [5184, 5312, 5440, 5568].into_iter().enumerate() {
        strip.insert_line(i, Anchor::Abs(y));
    }
    strip.set_band_material(1, Some(steel));
    strip.set_band_material(2, mat(243));
    strip.set_band_material(3, Some(steel));
    room.band_sets.extend([rim, strip]);
    // The jamb uses half-sector leaves, the back uses whole sectors.
    // Derive their true lengths so the cooker picks up both sets of cuts.
    let edges: Vec<_> = room
        .leaves()
        .filter(|(k, _)| (316..332).contains(&k.x) && (k.z == 4 || k.z == -4))
        .map(|(k, _)| {
            (
                leaf_edge_key(k, WallEdge::North),
                rim_index + u8::from(k.z < 0),
            )
        })
        .collect();
    for (key, band) in edges {
        room.edge_overrides.edit(key, |v| v.band_set = Some(band));
    }
    let old = std::mem::replace(&mut world.rooms[hall], room);
    if let Err(e) = check_route(world, hall) {
        world.rooms[hall] = old;
        return Err(e);
    }
    Ok(())
}

fn check_route(world: &GridWorld, hall: usize) -> Result<(), String> {
    for start in [[89, 6], [81, 2]] {
        let analysis = walk::analyse(
            world,
            &[Spawn {
                room: hall,
                cell: start,
            }],
            &WalkLimits::DEFAULT,
        )
        .ok_or("invalid gallery walk scale")?;
        for cell in (80..=89).map(|x| [x, 6]).chain((1..=6).map(|z| [81, z])) {
            let status = analysis.rooms[hall]
                .cell(cell)
                .ok_or_else(|| format!("missing floor at {cell:?}"))?;
            if !analysis.reach_ran || !status.standable || status.unreachable {
                return Err(format!(
                    "gallery from {start:?} fails at {cell:?}: {status:?}"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use psxed_project::ProjectDocument;
    use std::path::Path;

    // Check the serialized result after shaping the press bed and removing
    // the disconnected kit rooms. This is a grid reachability check, before
    // testing the five-point character footprint and camera on the guest.
    #[test]
    fn sorting_station_route_is_reachable_in_both_directions() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../projects/cortex-sorting/project.ron");
        let project =
            ProjectDocument::load_from_path(path).expect("run the sorting-hall example first");
        let world = project.active_scene().world.grid().expect("sorting grid");
        let spawns = walk::player_spawns(&project, world);
        assert_eq!(spawns.len(), 1);
        assert_eq!(spawns[0].room, 0);
        assert_eq!(spawns[0].cell, [101, 9]);
        let hall = &world.rooms[0];
        let issues = psxed_project::grid::tree::normalize::check(hall);
        assert!(issues.is_empty(), "unbalanced grid: {issues:?}");
        let stops = [
            ("wake", spawns[0].cell),
            ("stairs", [99, 11]),
            ("sprint", [101, 6]),
            ("dash", [91, 7]),
            ("slit", [81, 2]),
        ];
        for (from, cell) in stops {
            let a = walk::analyse(world, &[Spawn { room: 0, cell }], &WalkLimits::DEFAULT)
                .expect("valid world scale");
            assert!(a.reach_ran, "invalid spawn at {from}");
            for (to, target) in stops {
                let status = a.rooms[0].cell(target).expect("station floor");
                assert!(
                    status.standable && !status.unreachable,
                    "{from} to {to} at {target:?}: {status:?}"
                );
            }
        }
        check_route(world, 0).expect("open west passage");
    }
}
