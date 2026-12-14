//! Shared threshold between Counterflow and the Weigh House.
use psxed_project::{MaterialResource, ProjectDocument, ResourceData};
use std::path::Path;
#[path = "seal.rs"]
mod seal;

pub(super) fn install(p: &mut ProjectDocument, root: &Path) -> Result<(), String> {
    let (palette, pixels) = seal::paint();
    let bytes =
        psxed_tex::encode_indexed_psxt(64, 64, psxed_tex::PsxtDepth::Bit4, &pixels, &palette, true)
            .map_err(|e| e.to_string())?;
    std::fs::write(root.join("seal.psxt"), bytes).map_err(|e| e.to_string())?;
    // A Cleft fork inherits the three linked nodes from Gallery. Preserve
    // edited trigger bounds and any changed material bindings on the panel.
    let count = ["North seal panel", "North seal", "North approach"]
        .iter()
        .filter(|&&name| p.active_scene().nodes().iter().any(|n| n.name == name))
        .count();
    match count {
        3 => return Ok(()),
        0 => (),
        _ => return Err("Incomplete North seal assembly".into()),
    }
    let seal = p.add_resource(
        "Weigh House / suspension",
        ResourceData::Material(MaterialResource::opaque(Some("seal.psxt".into()))),
    );
    north_seal(p.active_scene_mut(), seal)
}

fn north_seal(s: &mut psxed_project::Scene, seal: psxed_project::ResourceId) -> Result<(), String> {
    use psxed_project::{DoorDirection, DoorLock, DoorSlide, LogicNodeKind, NodeKind};
    let mut slab = s
        .nodes()
        .iter()
        .find(|n| n.name == "East sluice box")
        .ok_or("missing sluice material")?
        .kind
        .clone();
    let NodeKind::BoxProp {
        vertices,
        erosion,
        materials,
        ..
    } = &mut slab
    else {
        return Err("missing sluice slab".into());
    };
    for v in vertices {
        if v[1] > 0 {
            v[1] = 3520;
        }
    }
    // Only the broad faces carry the mark. Keep the sliding edges steel.
    materials[0] = Some(seal);
    materials[2] = Some(seal);
    erosion.detail = 2;
    let origin = [13440., 3840., 5120.];
    let id = s.add_node(s.root, "North seal panel", slab);
    s.node_mut(id).unwrap().transform.translation = origin;
    let door = LogicNodeKind::Door {
        box_prop: "North seal panel".into(),
        start_open: false,
        slide: Some(DoorSlide {
            direction: DoorDirection::Up,
            distance: 3520,
            ticks: 42,
        }),
        lock: DoorLock::Unlocked,
        refusal: String::new(),
    };
    let trigger = LogicNodeKind::TriggerVolume {
        size: [4480, 4800, 5760],
    };
    for (name, kind, target, wait_ticks, y) in [
        ("North seal", door, "", 0, 3840.),
        ("North approach", trigger, "North seal", -1, 3584.),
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
