//! Export the two authored grid studies for the offline route viewer.
use base64::{engine::general_purpose::STANDARD, Engine};
use psxed_project::{grid::faces, NodeKind, ProjectDocument, ResourceData};
use serde_json::json;
use std::{collections::BTreeMap, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut studies = vec![];
    for name in ["cortex-sorting", "arch-mesh-study", "cortex-intake"] {
        let root = Path::new("projects").join(name);
        let p = ProjectDocument::load_from_path(root.join("project.ron"))?;
        let s = p.active_scene();
        let w = s.world.grid().ok_or("missing grid")?;
        let mut textures = BTreeMap::new();
        let mut polygons = vec![];
        for f in faces::all_faces(w) {
            if name == "arch-mesh-study" && f.room + 1 != w.rooms.len() {
                continue;
            }
            let mut key = "".to_string();
            if let Some(ResourceData::Material(m)) =
                f.material.and_then(|i| p.resource(i)).map(|r| &r.data)
            {
                if let Some(path) = &m.psxt_path {
                    key = path.to_string();
                    if !textures.contains_key(&key) {
                        textures.insert(
                            key.clone(),
                            STANDARD.encode(std::fs::read(root.join(path))?),
                        );
                    }
                }
            }
            polygons.push(json!([key, f.points, f.texels, f.normal, f.unlit]));
        }
        let lights: Vec<_> = s
            .nodes()
            .iter()
            .filter_map(|n| match &n.kind {
                NodeKind::PointLight {
                    color,
                    radius,
                    intensity,
                    ..
                } => Some(json!([n.transform.translation, color, radius, intensity])),
                _ => None,
            })
            .collect();
        studies.push(json!([polygons, textures, lights]));
    }
    println!("{}", serde_json::to_string(&studies)?);
    Ok(())
}
