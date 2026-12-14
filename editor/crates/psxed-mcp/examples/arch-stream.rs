//! In-memory streaming study. Run from the editor root with
//! cargo run -p psxed-mcp --example arch-stream -- 8
//! Size 0 keeps the original room. Every size uses the same flood radii.
//! The source projects are never saved.
use psxed_project::{
    grid::{derive, faces, GridRoom, GridWorld, WallMode},
    ProjectDocument,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

type Cell = [i32; 2];

// Group both sides of a height discontinuity. A derived wall needs both
// sectors in one room even if its owner is invisible from the host.
fn partition(src: &GridRoom, size: i32) -> Result<Vec<GridRoom>, String> {
    if size <= 0
        || !src.is_uniform()
        || !src.planes.is_empty()
        || !src.meshes.is_empty()
        || src.wall_mode != WallMode::Derived
        || src.defaults.open_wall != 0
    {
        return Err("expected an outdoor, whole-sector, derived grid and positive size".into());
    }
    let mut links = BTreeMap::<Cell, Vec<Cell>>::new();
    for (x, z, sector) in src.iter() {
        let c = src.world_cell(x, z);
        links.entry(c).or_default();
        if !sector.is_single_span() || sector.ground_ceiling().is_some() {
            for d in [[0, 1], [1, 0], [-1, 0], [0, -1]] {
                let n = [c[0] + d[0], c[1] + d[1]];
                if src.local(n).and_then(|[x, z]| src.sector(x, z)).is_some() {
                    links.entry(c).or_default().push(n);
                    links.entry(n).or_default().push(c);
                }
            }
        }
        for w in derive::cell_walls(src, c) {
            for m in derive::run_members(src, &w) {
                links.entry(c).or_default().push(m.host);
                links.entry(m.host).or_default().push(c);
            }
            if w.owner != c {
                links.entry(c).or_default().push(w.owner);
                links.entry(w.owner).or_default().push(c);
            }
        }
    }
    let mut groups = BTreeMap::<Cell, BTreeSet<Cell>>::new();
    while let Some((&start, _)) = links.first_key_value() {
        let mut stack = vec![start];
        let bin = groups.entry(start.map(|v| v.div_euclid(size))).or_default();
        while let Some(c) = stack.pop() {
            if let Some(next) = links.remove(&c) {
                bin.insert(c);
                stack.extend(next);
            }
        }
    }
    // Isolated scenery has no portal from the walked terrain. Preserve
    // its original residency by keeping it with the main rock formation.
    let main = *groups
        .iter()
        .max_by_key(|(_, g)| g.len())
        .ok_or("empty room")?
        .0;
    let main_cell = *groups[&main].first().unwrap();
    let mut reached = BTreeSet::new();
    let mut stack = vec![main_cell];
    while let Some([x, z]) = stack.pop() {
        if !reached.insert([x, z]) {
            continue;
        }
        for n in [[x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]] {
            if src.local(n).and_then(|[a, b]| src.sector(a, b)).is_some() {
                stack.push(n);
            }
        }
    }
    let mut scenery = Vec::new();
    for cells in groups.values_mut() {
        cells.retain(|c| {
            if reached.contains(c) {
                true
            } else {
                scenery.push(*c);
                false
            }
        });
    }
    groups.get_mut(&main).unwrap().extend(scenery);
    groups.retain(|_, g| !g.is_empty());
    let mut out = Vec::new();
    for (bin, cells) in groups {
        let mut r = src.clone();
        r.name = format!("{} {},{}", src.name, bin[0], bin[1]);
        for (key, _) in src.leaves() {
            if !cells.contains(&key.cell()) {
                r.remove_leaf(key);
            }
        }
        r.trim_empty();
        let keys: BTreeSet<_> = cells
            .iter()
            .flat_map(|&c| psxed_project::grid::WallEdge::ALL.map(move |e| derive::edge_key(c, e)))
            .collect();
        r.edge_overrides.retain(|k| keys.contains(k));
        out.push(r);
    }
    Ok(out)
}

// Compare the grid before the light bake, including UVs, material, facing,
// band boundaries, and invisible blocking walls. Room numbers may change.
fn verify(before: &GridWorld, after: &GridWorld, idx: usize) -> Result<usize, String> {
    let src = &before.rooms[idx];
    let mut checked = 0;
    let mut seen = BTreeSet::new();
    for (i, r) in after.rooms.iter().enumerate().skip(idx) {
        if r.band_sets != src.band_sets {
            return Err("changed band sets".into());
        }
        for (x, z, s) in r.iter() {
            let c = r.world_cell(x, z);
            let [u, v] = src.local(c).ok_or("cell outside original")?;
            if !seen.insert(c)
                || src.sector(u, v) != Some(s)
                || derive::cell_walls(src, c) != derive::cell_walls(r, c)
            {
                return Err(format!("sector or derived collision changed at {c:?}"));
            }
            let (mut old, mut new) = (vec![], vec![]);
            faces::cell_faces(before, idx, u, v, &mut old);
            faces::cell_faces(after, i, x, z, &mut new);
            for f in &mut new {
                f.room = idx;
            }
            if old != new {
                return Err(format!(
                    "face mismatch at {c:?} ({} vs {})",
                    old.len(),
                    new.len()
                ));
            }
            checked += old.len();
        }
    }
    if seen.len() != src.sector_count() {
        return Err("lost sectors".into());
    }
    for (key, value) in src.edge_overrides.iter() {
        if !after.rooms[idx..]
            .iter()
            .any(|r| r.edge_overrides.get(key) == Some(value))
        {
            return Err(format!("lost override {key:?}"));
        }
    }
    let units = psxed_project::grid::cook::RuntimeUnits::new(after.scale)?;
    let graph = psxed_project::grid::cook::portals::derive(after, &units)?;
    for start in idx..graph.len() {
        let reachable = psxed_project::grid::cook::portals::ring(&graph, start, graph.len());
        if (idx..graph.len()).any(|i| !reachable.contains(&i)) {
            return Err(format!("disconnected arch partition from room {start}"));
        }
    }
    Ok(checked)
}

fn main() -> Result<(), String> {
    let root = Path::new("projects/arch-mesh-study");
    let mut project =
        ProjectDocument::load_from_path(root.join("project.ron")).map_err(|e| e.to_string())?;
    let world = project
        .active_scene_mut()
        .world
        .grid_mut()
        .ok_or("no grid")?;
    let before = world.clone();
    let idx = world.rooms.len().checked_sub(1).ok_or("empty world")?;
    let src = &before.rooms[idx];
    if src.name != "Arch foot" {
        return Err("expected Arch foot last".into());
    }
    let size = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "8".into())
        .parse::<i32>()
        .map_err(|e| e.to_string())?;
    if size != 0 {
        let parts = partition(src, size)?;
        world.rooms.truncate(idx);
        world.rooms.extend(parts);
    }
    let checked = verify(&before, world, idx)?;
    println!("size {size}: {} arch rooms, {} sectors, {checked} faces, {} overrides, {} band sets verified",
        world.rooms.len()-idx,src.sector_count(),src.edge_overrides.len(),src.band_sets.len());
    world.stream.flood.on = true;
    world.stream.flood.near_radius = 12;
    world.stream.flood.res_radius = 13;
    let report = psxed_mcp::grid::read::cook_check(&project, root);
    println!("{report}");
    if !report.starts_with("cook: OK") {
        return Err("cook failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_arch_keeps_its_surfaces_and_stays_connected() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../projects/arch-mesh-study/project.ron");
        let doc = ProjectDocument::load_from_path(path).unwrap();
        let original = doc.active_scene().world.grid().unwrap();
        let index = original.rooms.len() - 1;
        let arch = &original.rooms[index];
        assert_eq!(arch.name, "Arch foot");
        assert!(!arch.edge_overrides.is_empty() && !arch.band_sets.is_empty());
        let mut split = original.clone();
        split.rooms.truncate(index);
        split.rooms.extend(partition(arch, 12).unwrap());
        assert!(split.rooms.len() > original.rooms.len());
        assert_eq!(
            verify(original, &split, index).unwrap(),
            verify(original, original, index).unwrap()
        );
        split.rooms[index].band_sets.clear();
        assert!(verify(original, &split, index).is_err());
    }
}
