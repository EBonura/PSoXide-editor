//! Typed traversal edits. Distances share the inspector's editor units.
use super::{side_of, world_of};
use psxed_project::{LogicNodeKind, NodeKind, ProjectDocument, Scene, BOX_PROP_FACE_COUNT};
use schemars::JsonSchema;
use serde::Deserialize;

/// A two-way vertical route between a floor and a ledge.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct LadderReq {
    /// Scene index.
    pub scene: Option<usize>,
    /// Unique logic node name.
    pub name: String,
    /// Foot of the ladder in editor units.
    pub position: [i32; 3],
    /// Height in editor units.
    pub rise: u16,
    /// Horizontal distance onto the upper landing.
    pub dismount: u16,
    /// north, south, east or west
    pub direction: String,
    /// Full traversal time at 60 Hz.
    pub ticks: u16,
}
/// A moving deck and its controller.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct LiftReq {
    /// Scene index.
    pub scene: Option<usize>,
    /// Unique logic node name.
    pub name: String,
    /// Lower stop, top centre of the deck in editor units.
    pub position: [i32; 3],
    /// Distance between stops in editor units.
    pub rise: u16,
    /// Deck extent along X.
    pub width: u16,
    /// Deck extent along Z.
    pub depth: u16,
    /// Deck thickness below the foot plane.
    pub thickness: u16,
    /// Travel time at 60 Hz.
    pub ticks: u16,
    /// Material resource name for the deck.
    pub material: Option<String>,
    /// Optional strip material for the four vertical faces. Defaults to the deck.
    pub side_material: Option<String>,
}
fn check(scene: &Scene, name: &str, at: [i32; 3], rise: u16, ticks: u16) -> Result<(), String> {
    if name.trim().is_empty() || name.trim() != name || scene.nodes().iter().any(|n| n.name == name)
    {
        return Err("use a unique nonempty node name without outer whitespace".into());
    }
    if rise < 16 || ticks == 0 || at.iter().any(|v| v.unsigned_abs() > 491_520) {
        return Err("check position, rise (at least 16) and travel ticks (at least 1)".into());
    }
    Ok(())
}
fn place(scene: &mut Scene, name: &str, position: [i32; 3], kind: LogicNodeKind) {
    let id = scene.add_node(
        scene.root,
        name,
        NodeKind::Logic {
            kind,
            target: String::new(),
            killtarget: String::new(),
            master: String::new(),
            delay_ticks: 0,
            wait_ticks: 0,
            enabled: true,
            persistent: false,
        },
    );
    scene.node_mut(id).unwrap().transform.translation = position.map(|v| v as f32);
}
/// Add both endpoints as one editable logic node.
pub fn ladder(p: &mut ProjectDocument, r: &LadderReq) -> Result<String, String> {
    let i = world_of(p, r.scene)?;
    let s = &mut p.scenes[i];
    check(s, &r.name, r.position, r.rise, r.ticks)?;
    if r.dismount < 16 {
        return Err("dismount must be at least 16 editor units".into());
    }
    place(
        s,
        &r.name,
        r.position,
        LogicNodeKind::Ladder {
            height: r.rise,
            dismount: r.dismount,
            direction: side_of(&r.direction)?,
            ticks: r.ticks,
        },
    );
    Ok(format!(
        "Placed ladder {} rising {} toward {}",
        r.name, r.rise, r.direction
    ))
}
/// Create a deck with a matching collision volume and link its lift.
pub fn lift(p: &mut ProjectDocument, r: &LiftReq) -> Result<String, String> {
    let i = world_of(p, r.scene)?;
    let named = |name: &str| {
        p.resources
            .iter()
            .find(|res| {
                res.name == name && matches!(res.data, psxed_project::ResourceData::Material(_))
            })
            .map(|res| res.id)
    };
    let material = match r.material.as_deref() {
        Some(name) => named(name),
        None => named("Weigh House / deck")
            .or_else(|| named("SF / Grey plate"))
            .or_else(|| super::roles(p).accent),
    }
    .ok_or("provide an existing deck material name")?;
    let side = match r.side_material.as_deref() {
        Some(name) => named(name).ok_or("provide an existing lift side material name")?,
        None => material,
    };
    // Front, right, back, left, top, bottom in BOX_PROP_FACE_NAMES order.
    let mut materials = [Some(material); BOX_PROP_FACE_COUNT];
    materials[..4].fill(Some(side));
    let s = &mut p.scenes[i];
    check(s, &r.name, r.position, r.rise, r.ticks)?;
    let deck = format!("{} deck", r.name);
    check(s, &deck, r.position, r.rise, r.ticks)?;
    if r.width < 32
        || r.depth < 32
        || !r.width.is_multiple_of(2)
        || !r.depth.is_multiple_of(2)
        || !(16..=32767).contains(&r.thickness)
    {
        return Err("use even deck dimensions of at least 32 and thickness 16..32767".into());
    }
    let (x, z, h) = (
        (r.width / 2) as i16,
        (r.depth / 2) as i16,
        r.thickness as i16,
    );
    let vertices = [
        [-x, 0, -z],
        [x, 0, -z],
        [x, 0, z],
        [-x, 0, z],
        [-x, h, -z],
        [x, h, -z],
        [x, h, z],
        [-x, h, z],
    ];
    let mut base = r.position;
    base[1] -= i32::from(h);
    let id = s.add_node(
        s.root,
        &deck,
        NodeKind::BoxProp {
            materials,
            uvs: [psxed_project::UvTransform::IDENTITY; BOX_PROP_FACE_COUNT],
            vertices,
            collision_enabled: true,
            break_flags: 0,
            erosion: Default::default(),
        },
    );
    s.node_mut(id).unwrap().transform.translation = base.map(|v| v as f32);
    place(
        s,
        &r.name,
        base,
        LogicNodeKind::Lift {
            box_prop: deck,
            distance: r.rise,
            ticks: r.ticks,
        },
    );
    Ok(format!(
        "Placed lift {} with solid deck and {} ticks of travel",
        r.name, r.ticks
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::test_support::new_grid_project;
    #[test]
    fn lift_is_one_edit_and_invalid_dimensions_leave_no_orphans() {
        let mut p = new_grid_project();
        let material = p
            .resources
            .iter()
            .find(|r| matches!(r.data, psxed_project::ResourceData::Material(_)))
            .unwrap()
            .name
            .clone();
        let mut req = LiftReq {
            scene: None,
            name: "Goods".into(),
            position: [1280, 0, 1280],
            rise: 1280,
            width: 1,
            depth: 1280,
            thickness: 160,
            ticks: 90,
            material: Some(material),
            side_material: None,
        };
        let before = p.active_scene().nodes().len();
        assert!(lift(&mut p, &req).is_err());
        assert_eq!(p.active_scene().nodes().len(), before);
        req.width = 1280;
        req.side_material = Some("Missing edge".into());
        assert!(lift(&mut p, &req).is_err());
        assert_eq!(p.active_scene().nodes().len(), before);
        let side = p.add_resource(
            "Edge",
            psxed_project::ResourceData::Material(psxed_project::MaterialResource::opaque(None)),
        );
        req.side_material = Some("Edge".into());
        lift(&mut p, &req).unwrap();
        assert!(lift(&mut p, &req).is_err());
        assert_eq!(p.active_scene().nodes().len(), before + 2);
        let node = p
            .active_scene()
            .nodes()
            .iter()
            .find(|n| n.name == "Goods deck")
            .unwrap();
        assert_eq!(node.transform.translation, [1280., -160., 1280.]);
        if let NodeKind::BoxProp { materials, .. } = &node.kind {
            assert_eq!(materials[..4], [Some(side); 4]);
            assert_eq!(materials[4], materials[5]);
            assert_ne!(materials[4], Some(side));
        }
        assert!(matches!(
            node.kind,
            NodeKind::BoxProp {
                collision_enabled: true,
                ..
            }
        ));
    }
    #[test]
    fn ladder_requires_horizontal_dismount() {
        let mut p = new_grid_project();
        let mut req = LadderReq {
            scene: None,
            name: "Service".into(),
            position: [0, 0, 0],
            rise: 1280,
            dismount: 1280,
            direction: "up".into(),
            ticks: 90,
        };
        assert!(ladder(&mut p, &req).is_err());
        req.direction = "east".into();
        ladder(&mut p, &req).unwrap();
        let node = p
            .active_scene()
            .nodes()
            .iter()
            .find(|n| n.name == "Service")
            .unwrap();
        assert!(matches!(
            node.kind,
            NodeKind::Logic {
                kind: LogicNodeKind::Ladder {
                    direction: psxed_project::DoorSide::East,
                    ..
                },
                ..
            }
        ));
    }
}
