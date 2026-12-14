//! Build the alternate Weigh House encounter from the current Gallery.
use psxed_project::*;
use std::{fs, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let src = Path::new("projects/cortex-gallery");
    let root = Path::new("projects/cortex-sifter");
    let mut p = ProjectDocument::load_from_path(src.join("project.ron"))?;
    // Keep the full Gallery streaming radius. Share the Sorter recovery in this variant.
    for r in &mut p.resources {
        if let ResourceData::AnimationSet(set) = &mut r.data {
            if let Some(stun) = set
                .action_clips
                .iter()
                .find(|b| b.action == CharacterAnimationAction::Stun)
                .map(|b| b.clip)
            {
                for b in &mut set.action_clips {
                    if b.clip.raw() == 377 {
                        b.clip = stun;
                    }
                }
                set.clips.retain(|c| c.raw() != 377);
            }
        }
    }
    for folder in ["assets", "level_textures"] {
        if !root.join(folder).is_dir() {
            return Err(format!("missing shared Gallery directory {folder}").into());
        }
    }
    for f in fs::read_dir(src)? {
        let f = f?;
        if f.path().extension().is_some_and(|s| s == "psxt") {
            fs::copy(f.path(), root.join(f.file_name()))?;
        }
    }
    let skeleton = Some(
        p.add_resource(
            "Sifter",
            ResourceData::Skeleton(SkeletonResource {
                joint_count: 5,
                parents: vec![None, Some(0), Some(0), Some(0), Some(0)],
                signature: "psx-parent-v1:5:root,0,0,0,0".into(),
                note: String::new(),
                joint_names: ["Eye", "Left fin", "Right fin", "Left claw", "Right claw"]
                    .map(String::from)
                    .into(),
            }),
        ),
    );
    let ResourceData::Model(mut m) = p
        .resources
        .iter()
        .find(|r| r.id.raw() == 26)
        .unwrap()
        .data
        .clone()
    else {
        panic!("Gallery enemy model")
    };
    let base = "../../assets/models/cortex-characters/sifter";
    m.model_path = format!("{base}.psxmdl");
    m.source_path = None;
    m.skeleton = skeleton;
    m.attachments.clear();
    m.world_height = 292; // Half the scaled height puts lock aim 15 units above the pad.
    m.collision_radius = 180;
    let model = Some(p.add_resource("Sifter hull", ResourceData::Model(m)));
    let mut clip = |name: &str, role, looping| {
        p.add_resource(
            format!("Sifter / {name}"),
            ResourceData::AnimationClip(AnimationClipResource {
                psxanim_path: format!("{base}-{name}.psxanim"),
                skeleton,
                target_model: model,
                source: None,
                bake: Default::default(),
                role,
                looping,
                tags: vec![],
                calibration: Default::default(),
                pose_corrections: vec![],
            }),
        )
    };
    let hover = clip("hover", AnimationRole::Idle, true);
    let signal = clip("signal", AnimationRole::Generic, false);
    let stall = clip("stall", AnimationRole::Hit, false);
    let mut set = AnimationSetResource {
        skeleton,
        ..Default::default()
    };
    use CharacterAnimationAction as A;
    for (action, id) in [
        (A::Idle, hover),
        (A::Walk, hover),
        (A::Intro, signal),
        (A::HitReact, stall),
        (A::Stun, stall),
        (A::Knockdown, stall),
        (A::Death, stall),
    ] {
        set.set_action_clip(action, Some(id));
    }
    let animation_set = Some(p.add_resource("Sifter flight", ResourceData::AnimationSet(set)));
    let mut ch = CharacterResource {
        model,
        animation_set,
        spawn_role: CharacterSpawnRole::Enemy,
        radius: 180,
        height: 480,
        enemy_behavior: Some(EnemyBehaviorSettings {
            aggro_radius: 4608,
            patrol_offset: [0; 3],
            reaction_ticks: 60,
            soul_value: 12,
            signal_scout: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut combat = ch.combat_stats();
    combat.max_health = 45;
    combat.poise = 1;
    ch.combat = Some(combat);
    let ResourceData::Character(sorter) =
        &p.resources.iter().find(|r| r.id.raw() == 113).unwrap().data
    else {
        panic!("Gallery sorter")
    };
    let mut eye = sorter.combat_capsules[0].clone();
    eye.name = "Lens".into();
    eye.joint = 0;
    eye.capsule = JointCapsule {
        start: [0, -1400, 0],
        end: [0, 1600, 0],
        radius: 210,
    };
    ch.combat_capsules = vec![eye];
    let settings = Some(CharacterControllerSettings::from_character(&ch));
    let character = Some(p.add_resource("Sifter", ResourceData::Character(ch)));
    let scene = p.active_scene_mut();
    // Retain the elevated route and leave the arena centre clear.
    let crown = scene
        .nodes()
        .iter()
        .find(|n| n.name == "Weigh House / strike crown")
        .ok_or("missing strike crown")?
        .id;
    scene.remove_node(crown);
    let parent = scene.add_node(scene.root, "Weigh House / Sifter", NodeKind::Entity);
    scene.node_mut(parent).unwrap().transform.translation = [12640., 3840., -4608.];
    scene.add_node(
        parent,
        "Hull",
        NodeKind::ModelRenderer {
            model,
            material: None,
            visual_offset: [0; 3],
            visual_scale_q8: 420,
        },
    );
    scene.add_node(
        parent,
        "Flight",
        NodeKind::Animator {
            clip: Some(0),
            action_clips: vec![],
            autoplay: true,
            pose_frame: 0,
        },
    );
    scene.add_node(
        parent,
        "Scout",
        NodeKind::CharacterController {
            character,
            loadout: None,
            settings,
            player: false,
        },
    );
    let summary = psxed_mcp::grid::read::cook_check(&p, root);
    println!("{summary}");
    if !summary.starts_with("cook: OK") {
        return Err("Sifter cook failed".into());
    }
    p.save_to_path(root.join("project.ron"))?;
    Ok(())
}
