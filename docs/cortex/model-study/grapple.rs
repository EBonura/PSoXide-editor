//! Eight keys to the grip and six to absorb momentum. All translations are model-local.
//! The motor supplies the flight and turn. The last pose is the neutral grip.
use super::{pose, ROOT};
use psx_asset::Animation;
use std::fs;

/// Rotate from the folded source legs in bind space. Keep the two chains
/// independent so the feet can pass each other after the hips reverse.
fn legs(b: &mut [super::Bone; 26], long: f32, near: f32, toe: f32, fan: f32) {
    for (j, s, angle, straighten) in [(1, 1., long, 1.14), (4, -1., near, 0.95)] {
        let a = b[j].world([s * 2750., 1000., -5800.]);
        let k = b[j + 1].world([s * 2710., -11200., -5750.]);
        let p = b[j + 2].world([s * 2660., -23600., -6250.]);
        b[j + 2].around(p, 0, toe);
        for part in &mut b[j + 1..=j + 2] {
            part.around(k, 0, -angle * straighten);
        }
        for part in &mut b[j..=j + 2] {
            part.around(a, 0, angle);
            part.around(a, 2, s * fan);
        }
    }
}

/// Rebuild every aim and recoil sample from the master, even for a partial bake.
fn hang() -> Vec<u8> {
    let raw = fs::read(super::source(226)).unwrap();
    let src = Animation::from_bytes(&raw).unwrap();
    assert_eq!(src.frame_count(), 50);
    let mut out = raw[..20].to_vec();
    for f in 0..src.frame_count() {
        let mut b = pose(src, f);
        super::shape(&mut b, 226, f, src.frame_count());
        legs(&mut b, 102., 30., 32., 4.);
        for part in b {
            part.write(&mut out);
        }
    }
    let a = Animation::from_bytes(&out).unwrap();
    for f in 0..src.frame_count() {
        let mut original = pose(src, f);
        super::shape(&mut original, 226, f, src.frame_count());
        let mut expected = Vec::new();
        for part in &original[7..] {
            part.write(&mut expected);
        }
        let mut actual = Vec::new();
        for part in &pose(a, f)[7..] {
            part.write(&mut actual);
        }
        assert_eq!(actual, expected);
    }
    out
}
/// Pose the empty hands from the bind pose. Using the aim hold as a rigid
/// lever leaves a permanent crook in the elbow and a sideways wrist.
fn reach(b: &mut [super::Bone; 26], j: usize, s: f32, upper: [f32; 2], lower: [f32; 2]) {
    let shoulder = [s * 4800., 18500., -6100.];
    let elbow = [s * 9600., 10800., -6600.];
    let at = b[j].world(shoulder);
    let segment = |pivot: [f32; 3], dest: [f32; 3], [open, sweep]: [f32; 2]| {
        let mut part = super::Bone {
            m: [[4096., 0., 0.], [0., 4096., 0.], [0., 0., 4096.]],
            t: std::array::from_fn(|k| dest[k] - pivot[k]),
        };
        part.around(dest, 2, s * (open - 32.));
        part.around(dest, 0, sweep);
        part
    };
    b[j] = segment(shoulder, at, upper);
    let forearm = segment(elbow, b[j].world(elbow), lower);
    b[j + 1..j + 7].fill(forearm);
}
pub(super) fn bake() {
    let aim = fs::read(format!("{ROOT}/RangedAim.psxanim")).unwrap();
    let perch = hang();
    let ready = pose(Animation::from_bytes(&aim).unwrap(), 0);
    let grip = pose(Animation::from_bytes(&perch).unwrap(), 7);
    let master = fs::read(super::source(226)).unwrap();
    let mut folded = pose(Animation::from_bytes(&master).unwrap(), 7);
    super::shape(&mut folded, 226, 7, 50);
    let mut out = aim[..20].to_vec();
    out[14..16].copy_from_slice(&14u16.to_le_bytes());
    out[16..18].copy_from_slice(&10u16.to_le_bytes());
    for f in 0..8 {
        let mut b = if f < 5 {
            ready
        } else if f == 7 {
            grip
        } else {
            folded
        };
        if f <= 2 {
            // Load the ankles without moving either sole across the deck.
            let drop = [0., 6900., 8800.][f];
            for bone in &mut b {
                bone.t[1] -= drop;
            }
            for (leg, s) in [(1, 1.), (4, -1.)] {
                let a = b[leg].world([s * 2750., 1000., -5800.]);
                let k = b[leg + 1].world([s * 2710., -11200., -5750.]);
                let p = b[leg + 2].world([s * 2660., -23600., -6250.]);
                let target = [p[0], p[1] + drop, p[2]];
                let dir = |a: [f32; 3], b: [f32; 3]| (b[2] - a[2]).atan2(a[1] - b[1]);
                let len = |a: [f32; 3], b: [f32; 3]| (b[2] - a[2]).hypot(a[1] - b[1]);
                let (l, r, d) = (len(a, k), len(k, p), len(a, target));
                let bend = |x: f32, y: f32| {
                    ((x * x + d * d - y * y) / (2. * x * d))
                        .clamp(-1., 1.)
                        .acos()
                };
                let thigh = (dir(a, k) - dir(a, target) - bend(l, r)).to_degrees();
                let shin = (dir(k, p) - dir(a, target) + bend(r, l)).to_degrees();
                for bone in &mut b[leg + 1..=leg + 2] {
                    bone.around(k, 0, shin - thigh);
                }
                for bone in &mut b[leg..=leg + 2] {
                    bone.around(a, 0, thigh);
                }
                b[leg + 2] = ready[leg + 2];
            }
        } else if (5..7).contains(&f) {
            if f == 5 {
                legs(&mut b, 38., 89., 38., 11.);
            } else {
                legs(&mut b, 82., 52., 35., 7.);
            }
        } else if f < 5 {
            // The leading knee folds while the opposite toe trails the pull.
            for (leg, s, lift, bend) in [
                (1, 1., [63., 86.], [78., 108.]),
                (4, -1., [-33., -48.], [8., 18.]),
            ] {
                let a = b[leg].world([s * 2750., 1000., -5800.]);
                let k = b[leg + 1].world([s * 2710., -11200., -5750.]);
                let p = b[leg + 2].world([s * 2660., -23600., -6250.]);
                b[leg + 2].around(p, 0, [21., 28.][f - 3]);
                for bone in &mut b[leg + 1..=leg + 2] {
                    bone.around(k, 0, bend[f - 3]);
                }
                for bone in &mut b[leg..=leg + 2] {
                    bone.around(a, 0, -lift[f - 3]);
                }
            }
        }
        // Let the free hand pass over the head before the body turns under it.
        let pitch = [0., 22., 27., -9., -14., -12., -5., 0.][f];
        let waist = b[7].world([0., 9000., -5500.]);
        for bone in &mut b[7..] {
            bone.around(waist, 1, [0., -18., -29., -12., 12., 18., 7., 0.][f]);
            bone.around(waist, 0, pitch);
        }
        let throat = b[9].world([0., 21450., -6300.]);
        b[9].around(
            throat,
            0,
            -pitch * 0.7 - [0., 8., 15., 13., 7., 3., 1., 0.][f],
        );
        if (1..=4).contains(&f) {
            let i = f - 1;
            reach(
                &mut b,
                19,
                1.,
                [[38., -61.], [26., -115.], [15., -134.], [6., -155.]][i],
                [[-20., -119.], [-8., -142.], [5., -143.], [4., -156.]][i],
            );
            reach(
                &mut b,
                11,
                -1.,
                [[32., -32.], [55., 12.], [46., 43.], [29., 59.]][i],
                [[12., -69.], [49., -9.], [47., 30.], [26., 48.]][i],
            );
        } else if f == 5 || f == 6 {
            let ease = if f == 5 { 1. } else { 0.32 };
            for (j, s, sweep) in [(19, 1., -28.), (11, -1., 36.)] {
                let shoulder = b[j].world([s * 4800., 18500., -6100.]);
                for part in &mut b[j..j + 7] {
                    part.around(shoulder, 0, sweep * ease);
                    part.around(shoulder, 2, -9. * ease);
                }
            }
        }
        for bone in b {
            bone.write(&mut out);
        }
    }
    // Hips lead the scissor. The trailing toe and the projector lag behind,
    // then the elbow comes up to the sight line as the second swing decays.
    let wrist = grip[21].world([13776., 4384., -6336.]);
    for [roll, pitch, long, near, toe, fan, arm, twist] in [
        [24., -19., 74., 43., 27., 9., 39., -11.],
        [41., -23., 21., 97., 40., 13., 47., -23.],
        [29., -15., 15., 112., 43., 8., 44., -18.],
        [2., -4., 63., 75., 37., 3., 28., -5.],
        [-9., 4., 112., 22., 30., 6., 7., 5.],
        [0., 0., 102., 30., 32., 4., 0., 0.],
    ] {
        let mut b = folded;
        legs(&mut b, long, near, toe, fan);
        let shoulder = b[11].world([-4800., 18500., -6100.]);
        for part in &mut b[11..18] {
            part.around(shoulder, 0, arm);
            part.around(shoulder, 2, -arm * 0.54);
        }
        let waist = b[7].world([0., 9000., -5500.]);
        for part in &mut b[..7] {
            part.around(waist, 1, twist);
        }
        let neck = b[9].world([0., 21450., -6300.]);
        b[9].around(neck, 2, -roll * 0.68);
        b[9].around(neck, 0, -pitch * 0.45);
        for part in &mut b[..21] {
            part.around(wrist, 0, pitch);
            part.around(wrist, 2, roll);
        }
        for part in b {
            part.write(&mut out);
        }
    }
    let len = (out.len() - 12) as u32;
    out[8..12].copy_from_slice(&len.to_le_bytes());
    let check = Animation::from_bytes(&out).unwrap();
    let a = Animation::from_bytes(&aim).unwrap();
    let p = Animation::from_bytes(&perch).unwrap();
    // Protect the silhouette at game scale. In bind units the hand must
    // clear the head before departure, and the lower ankle must change sides.
    for f in 2..=4 {
        let b = pose(check, f);
        let hand = b[21].world([13776., 4384., -6336.]);
        let throat = b[9].world([0., 21450., -6300.]);
        assert!(hand[1] > throat[1] + 5000., "low reach at key {f}");
        for j in [12, 20] {
            assert_eq!(check.pose(f, j), check.pose(f, j + 1));
        }
    }
    for (f, sign) in [(7, 1.), (9, -1.), (13, 1.)] {
        let b = pose(check, f);
        let left = b[6].world([-2660., -23600., -6250.]);
        let right = b[3].world([2660., -23600., -6250.]);
        assert!(
            sign * (left[1] - right[1]) > 6500.,
            "leg separation at key {f}"
        );
    }
    for j in 0..26 {
        assert_eq!(check.pose(7, j), p.pose(7, j));
        assert_eq!(check.pose(13, j), p.pose(7, j));
    }
    for f in 7..14 {
        assert_eq!(check.pose(f, 21), p.pose(7, 21));
    }
    for f in 0..=2 {
        for j in [3, 6] {
            assert_eq!(check.pose(f, j), a.pose(0, j));
        }
    }
    fs::write(format!("{ROOT}/ArchPerch.psxanim"), perch).unwrap();
    fs::write(format!("{ROOT}/HookLaunch.psxanim"), out).unwrap();
}
