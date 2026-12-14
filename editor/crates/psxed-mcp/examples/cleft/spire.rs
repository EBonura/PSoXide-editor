//! The south nose of the vault extends over the walkable underpass.
//! Its lowest point is flush with the sector ceiling.
use psxed_project::{
    grid::{
        edit::meshes::{add_asset, place_mesh},
        mesh::ImportedFace,
        GridMesh, GridWorld, ImportedMesh, MeshAsset, MeshKind,
    },
    ResourceId,
};

fn crown() -> ImportedMesh {
    // The central ridge folds toward the camera on the south approach.
    // Back and end faces keep their silhouette from the elevated shelf.
    let mut mesh = ImportedMesh {
        slot_names: vec!["Basalt".into()],
        points: vec![
            [0, 0, 560],
            [-674, 1120, 256],
            [-72, 1120, 736],
            [72, 1120, 736],
            [674, 1120, 256],
            [0, 4224, -96],
            [-674, 1120, -768],
            [674, 1120, -768],
            [0, 0, -768],
        ],
        ..ImportedMesh::default()
    };
    let mut facet = |v, uv: [[u8; 2]; 3]| {
        mesh.faces.push(ImportedFace {
            v,
            n: 3,
            slot: 0,
            uv: [uv[0], uv[1], uv[2], uv[2]],
        });
    };
    facet([0, 2, 1, 0], [[26, 51], [29, 30], [16, 32]]);
    // Pin the narrow ridge to one luminous texel across both facets.
    facet([0, 3, 2, 0], [[7, 21]; 3]);
    facet([0, 4, 3, 0], [[10, 32], [16, 32], [12, 26]]);
    facet([1, 2, 5, 0], [[62, 43], [24, 43], [39, 0]]);
    facet([2, 3, 5, 0], [[7, 21]; 3]);
    facet([3, 4, 5, 0], [[1, 63], [18, 63], [9, 0]]);
    facet([4, 7, 5, 0], [[22, 63], [62, 63], [31, 0]]);
    facet([7, 6, 5, 0], [[0, 63], [63, 63], [16, 0]]);
    facet([6, 1, 5, 0], [[60, 63], [0, 63], [42, 0]]);
    facet([0, 7, 4, 0], [[30, 63], [0, 26], [63, 26]]);
    facet([0, 1, 6, 0], [[30, 63], [0, 26], [63, 26]]);
    facet([0, 6, 8, 0], [[63, 63], [0, 0], [0, 63]]);
    facet([0, 8, 7, 0], [[63, 63], [0, 63], [0, 0]]);
    facet([8, 6, 7, 0], [[31, 63], [2, 30], [62, 30]]);
    mesh
}

pub fn place(world: &mut GridWorld, rock: ResourceId, base: i32) -> Result<(), String> {
    let asset = add_asset(
        world,
        MeshAsset::new("Cleft / keystone", MeshKind::Imported(crown())),
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut mesh = GridMesh::new(0, asset, [11616, base + 2112, -26624]);
    mesh.materials = vec![Some(rock)];
    mesh.collide = false;
    mesh.fullbright = true;
    place_mesh(world, 3, mesh).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn keystone_is_closed_from_both_approaches() {
        let mesh = crown();
        let mut edges = BTreeSet::new();
        for face in &mesh.faces {
            assert_eq!(face.n, 3);
            for i in 0..3 {
                let (a, b) = (face.v[i], face.v[(i + 1) % 3]);
                assert_ne!(a, b);
                assert!(edges.insert((a, b)), "duplicate directed edge {a} to {b}");
            }
        }
        for &(a, b) in &edges {
            assert!(edges.contains(&(b, a)), "open edge {a} to {b}");
        }
        assert_eq!(mesh.bounds().0[1], 0);
        assert!(mesh.build().unwrap().proxies.is_empty());
    }
}
