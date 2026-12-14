//! Measure local joint motion from the same PSXA reader as the runtime.
use psxed_project::{ProjectDocument, ResourceData};
use serde_json::json;
use std::path::Path;

type Basis = [[f64; 3]; 3];

fn relative(parent: Basis, child: Basis) -> Basis {
    // Column-major rotations. The parent's inverse is its transpose.
    child.map(|v| parent.map(|p| p[0] * v[0] + p[1] * v[1] + p[2] * v[2]))
}

fn degrees(a: Basis, b: Basis) -> f64 {
    // Chord length remains well behaved for near-identical quantized poses.
    let square: f64 = a
        .iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).powi(2))
        .sum();
    2.0 * (square / 8.0).sqrt().min(1.0).asin().to_degrees()
}

fn rounded(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// Inspect a resource-bound clip without modifying the document or cooking a level.
pub fn inspect(
    doc: &ProjectDocument,
    root: &Path,
    id: u64,
    stride: bool,
) -> Result<String, String> {
    let resource = doc
        .resources
        .iter()
        .find(|r| r.id.raw() == id)
        .ok_or("unknown clip")?;
    let ResourceData::AnimationClip(clip) = &resource.data else {
        return Err("expected Animation Clip".into());
    };
    let skel = clip
        .skeleton
        .and_then(|s| doc.resource(s))
        .ok_or("clip has no skeleton")?;
    let ResourceData::Skeleton(rig) = &skel.data else {
        return Err("missing Skeleton resource".into());
    };
    let mut path = psxed_project::model_import::resolve_path(&clip.psxanim_path, Some(root));
    if stride {
        let replacement = match id {
            73 if path.ends_with("cortex-characters/motion/Walk.psxanim") => "flow.psxanim",
            74 if path.ends_with("cortex-characters/motion/WalkWindup.psxanim") => "poise.psxanim",
            77 if path.ends_with("cortex-characters/motion/Run.psxanim") => "drive.psxanim",
            _ => {
                return Err(
                    "Stride only replaces Gallery travel (73), walk (74) and sprint (77)".into(),
                )
            }
        };
        path = path
            .parent()
            .and_then(Path::parent)
            .ok_or("missing clip directory")?
            .join(replacement);
    }
    let looping = stride || clip.looping;
    let name = if stride && id == 74 {
        "Aletha / Poise"
    } else {
        resource.name.as_str()
    };
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let anim = psx_asset::Animation::from_bytes(&bytes)
        .map_err(|e| format!("invalid animation: {e:?}"))?;
    let count = usize::from(anim.joint_count());
    if count != rig.parents.len()
        || anim.joint_count() != rig.joint_count
        || anim.frame_count() == 0
    {
        return Err("clip and skeleton joint counts or parent table do not match".into());
    }
    let basis = |frame, joint| {
        anim.pose(frame, joint)
            .map(|p| p.matrix.map(|col| col.map(|x| f64::from(x) / 4096.0)))
            .ok_or_else(|| format!("missing sample at frame {frame}, joint {joint}"))
    };
    let mut joints = Vec::with_capacity(count);
    for joint in 0..anim.joint_count() {
        let index = usize::from(joint);
        let parent = rig.parents[index];
        let local = |frame| -> Result<Basis, String> {
            let m = basis(frame, joint)?;
            match parent {
                Some(p) => Ok(relative(basis(frame, p)?, m)),
                None => Ok(m),
            }
        };
        let first = local(0)?;
        let mut prev = first;
        let (mut total, mut peak, mut step_frame, mut excursion) = (0.0, 0.0, 0, 0.0_f64);
        for frame in 1..anim.frame_count() {
            let current = local(frame)?;
            let step = degrees(prev, current);
            if step > peak {
                peak = step;
                step_frame = frame;
            }
            total += step;
            excursion = excursion.max(degrees(first, current));
            prev = current;
        }
        joints.push(
            json!({"joint":joint,"name":rig.joint_names.get(index),"parent":parent,
            "travel_deg":rounded(total),"max_from_start_deg":rounded(excursion),
            "max_step_deg":rounded(peak),"step_ends_at":step_frame,
            "endpoint_gap_deg":looping.then(||rounded(degrees(prev,first)))}),
        );
    }
    Ok(json!({"clip":id,"name":name,"asset":path.file_name().and_then(|p|p.to_str()),
        "frames":anim.frame_count(),"source_hz":anim.sample_rate_hz(),"looping":looping,
        "scope":"Source rotations relative to skeleton parent. Root uses model space. Endpoint gap compares last stored pose with first. Runtime blends and procedural rotations excluded.",
        "joints":joints}).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carried_wrist_has_no_local_swing() {
        let id = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
        let turn = [[0., 1., 0.], [-1., 0., 0.], [0., 0., 1.]];
        assert_eq!(degrees(id, relative(turn, turn)), 0.);
        assert!((degrees(id, relative(turn, id)) - 90.).abs() < 1e-8);
    }
}
