//! Host-side pose layering for the gallery's Aletha action set.
mod grapple;
#[allow(dead_code)]
#[path = "leap.rs"]
mod leap;
use leap::Bone;
use psx_asset::Animation;
use std::{fs, path::Path};
include!("actions.rs");
const ROOT: &str = "assets/models/cortex-characters/motion";
pub fn source(id: u16) -> String {
    let p = include_str!("motion.inputs")
        .lines()
        .filter_map(|l| l.split_once(" "))
        .find(|(s, _)| s.parse::<u16>().unwrap() == id)
        .unwrap()
        .1;
    format!("projects/cortex-gallery/{p}")
}
fn pose(a: Animation, f: u16) -> [Bone; 26] {
    std::array::from_fn(|i| {
        let p = a.pose(f, i as u16).unwrap();
        Bone {
            m: p.matrix.map(|v| v.map(f32::from)),
            t: [
                p.translation.x as f32,
                p.translation.y as f32,
                p.translation.z as f32,
            ],
        }
    })
}
fn bell(t: f32, peak: f32, width: f32) -> f32 {
    let d = ((t - peak) / width).clamp(-1., 1.);
    (1. - d * d).powi(2)
}
fn shape(b: &mut [Bone; 26], id: u16, f: u16, count: u16) {
    let t = f as f32 / (count - 1) as f32;
    let phase = std::f32::consts::TAU * t;
    let breath = phase.sin();
    let step = (phase + 0.35).cos();
    let tilt = match id {
        228 => t * t,
        199 => t.powi(5),
        _ => 0.,
    };
    let gait = match id {
        81 => 1.,
        82 | 83 => 0.65,
        _ => 0.,
    };
    let range = (215..=220).contains(&id);
    let impact = match id {
        87 => bell(t, 0.13, 0.16),
        54 => bell(t, 0.24, 0.33),
        378 => bell(t, 0.12, 0.14),
        39 => bell(t, 0.17, 0.2),
        _ => 0.,
    };
    let sweep = match id {
        84 | 85 => {
            let power = if id == 85 { 1.4 } else { 1. };
            power * (bell(t, 0.23, 0.125) - 0.75 * bell(t, 0.61, 0.1))
        }
        _ => 0.,
    };
    // Keep foot transforms exactly as delivered. Shift the pelvis over
    // the supporting leg and let the spine compensate above the waist.
    let lean = tilt * (1. + 0.1 * breath);
    let shift = lean * 1150. + gait * step * 350.;
    let roll = lean * 5. + gait * step * 2.5;
    let hip = b[0].world([0., 3000., -5900.]);
    b[0].around(hip, 2, roll);
    b[0].around(hip, 1, -lean * 6. - gait * phase.sin() * 3.);
    b[0].t[0] += shift;
    for j in [1, 4] {
        b[j].t[0] += shift * 0.46;
    }
    let waist = b[7].world([0., 9000., -5500.]);
    let pitch = match id {
        36 => 12. * bell(t, 0.4, 0.54),
        226 => -3. + breath,
        227 => -6. * bell(t, 0.46, 0.65),
        228 => 11. * bell(t, 0.32, 0.37),
        220 => -4. * bell(t, 0.22, 0.22),
        _ => 0.,
    };
    for bone in &mut b[7..] {
        bone.t[0] += shift * 0.65;
        bone.around(
            waist,
            2,
            lean * 3.6 - gait * step * 2.4 - 5. * impact + 2. * sweep,
        );
        bone.around(waist, 1, lean * 7. + gait * phase.sin() * 5. + sweep * 9.);
        bone.around(waist, 0, pitch - lean * (2. + breath) + impact * 8.);
    }
    let throat = b[9].world([0., 21450., -6300.]);
    b[9].around(throat, 2, -lean * 6. - step * gait + impact * 9.);
    b[9].around(
        throat,
        1,
        -lean * 11. - phase.sin() * gait * 4. - sweep * 8.,
    );
    b[9].around(
        throat,
        0,
        -lean * 3. - gait * 2. - pitch * 0.6 + impact * 12.,
    );
    for (j, s) in [(11, -1.), (19, 1.)] {
        let shoulder = b[j].world([s * 4800., 18400., -6300.]);
        let open = match id {
            226 => 5. + breath,
            227 => 14. + 10. * t,
            228 => 18. * (1. - t),
            36 => 9. * bell(t, 0.55, 0.54),
            _ => 0.,
        };
        let reach = match id {
            227 => s * 15.,
            228 => s * 13. * (1. - t),
            _ => 0.,
        };
        for bone in &mut b[j..j + 7] {
            bone.around(
                shoulder,
                2,
                s * (open + lean * (4. + s * 2.) + gait * 2. + impact * 8.),
            );
            bone.around(shoulder, 0, reach + s * (lean * 7. + gait * step * 6.));
        }
        let wrist = b[j + 2].world([s * 14040., 3810., -6300.]);
        for bone in &mut b[j + 2..j + 7] {
            bone.around(wrist, 2, s * (lean * 7. + gait * 3. + open * 0.35));
            bone.around(wrist, 1, s * (lean * 16. + gait * 9. + impact * 13.));
        }
    }
    // Retain the original aim and grip. Add a small independent sighting
    // tilt and absorb the shot through the neck after the muzzle impulse.
    if range {
        b[9].around(throat, 2, -4.);
        b[9].around(
            throat,
            0,
            if id == 220 {
                -5. * bell(t, 0.32, 0.23)
            } else {
                1.5
            },
        );
        if (216..=219).contains(&id) {
            b[0].around(hip, 2, 2.3 * step);
        }
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--grapple-only") {
        grapple::bake();
        return;
    }
    let idle = fs::read(source(45)).unwrap();
    let rest = Animation::from_bytes(&idle).unwrap();
    let template = fs::read("assets/models/cortex-characters/leap.psxanim").unwrap();
    fs::create_dir_all(ROOT).unwrap();
    for &(id, name) in ACTIONS {
        if matches!(id, 225 | 226) {
            continue;
        }
        let path = source(id);
        let raw = fs::read(&path).unwrap();
        let a = Animation::from_bytes(&raw).unwrap();
        assert_eq!(a.joint_count(), 26);
        let mut out = template[..20].to_vec();
        out[12..18].copy_from_slice(&raw[12..18]);
        // The two long unwindowed 60 Hz reactions fit one pose per PS1 gameplay frame.
        let step = if matches!(id, 54 | 378) {
            assert_eq!(u16::from_le_bytes([raw[16], raw[17]]), 60);
            out[16..18].copy_from_slice(&30u16.to_le_bytes());
            2u16
        } else {
            1
        };
        out[14..16].copy_from_slice(&(a.frame_count() / step).to_le_bytes());
        for f in (0..a.frame_count()).step_by(step as usize) {
            let mut b = pose(a, f);
            if matches!(id, 45 | 73..=80) {
                b = pose(rest, 0);
                stride(&mut b, id, f, a.frame_count());
            } else {
                shape(&mut b, id, f, a.frame_count());
            }
            for bone in b {
                bone.write(&mut out);
            }
        }
        let len = (out.len() - 12) as u32;
        out[8..12].copy_from_slice(&len.to_le_bytes());
        let check = Animation::from_bytes(&out).unwrap();
        assert_eq!(a.frame_count(), step * check.frame_count());
        if !matches!(id, 45 | 73..=80) {
            for f in (0..a.frame_count()).step_by(step as usize) {
                for j in [3, 6] {
                    assert_eq!(a.pose(f, j), check.pose(f / step, j));
                }
            }
        }
        fs::write(Path::new(ROOT).join(format!("{name}.psxanim")), &out).unwrap();
        println!("{name} {}", check.frame_count());
    }
    grapple::bake();
}

// Contact, compression, passing, lift. Values are ankle Z, clearance,
// pitch, and body height relative to the standing pose, in bind units.
fn stride(b: &mut [Bone; 26], id: u16, f: u16, count: u16) {
    let running = matches!(id, 77..=80);
    let start = matches!(id, 74 | 79);
    let end = matches!(id, 75 | 76 | 78 | 80);
    let t = f as f32 / (count - 1) as f32;
    let amp = if start {
        t
    } else if end {
        1. - t
    } else if id == 45 {
        0.
    } else {
        1.
    };
    let w = amp * amp * (3. - 2. * amp);
    let phase = if start {
        0.5 * (t - 1.)
    } else if end {
        t * 0.5 + if matches!(id, 76 | 78) { 0.5 } else { 0. }
    } else {
        f as f32 / count as f32
    };
    let cyc = std::f32::consts::TAU * phase;
    let lift = if running { 1200. } else { 400. };
    let bob = (-820. - lift * (cyc * 2. - 1.3).cos()) * w;
    let sway = (if running { 530. } else { 900. }) * cyc.sin() * w + 1540. * (1. - w);
    let breath = ((f as f32 - 84.) * std::f32::consts::TAU / 86.).sin() * (1. - w);
    for bone in b.iter_mut() {
        bone.t[0] += sway;
        bone.t[1] += bob;
    }
    let hip = b[0].world([0., 3300., -5900.]);
    b[0].around(hip, 2, 6. * (1. - w) + 3.5 * cyc.sin() * w);
    b[0].around(hip, 1, -5. * (1. - w) - 6. * cyc.cos() * w);
    let waist = b[7].world([0., 8700., -5300.]);
    let pitch = if running { 13. } else { 3. };
    for bone in &mut b[7..] {
        bone.around(waist, 2, 4. * (1. - w) - 3. * cyc.sin() * w);
        bone.around(waist, 1, 7. * (1. - w) + 8. * cyc.cos() * w);
        bone.around(waist, 0, pitch * w - 2. * (1. - w) - breath);
    }
    let neck = b[9].world([0., 21100., -6000.]);
    b[9].around(neck, 0, -3. - pitch * w * 0.65);
    b[9].around(neck, 1, -10. * (1. - w) - 6. * cyc.cos() * w);
    b[9].around(neck, 2, -6. * (1. - w) + 2. * cyc.sin() * w);
    for (leg, arm, s) in [(1, 19, 1.), (4, 11, -1.)] {
        let p = (phase + if s < 0. { 0.5 } else { 0. }).rem_euclid(1.);
        let keys = if running {
            [
                [8200., 0., -5.],
                [2900., 0., 0.],
                [-3200., 0., 4.],
                [-8100., 2400., 27.],
                [-9400., 6700., 52.],
                [-5100., 8200., 52.],
                [1900., 6000., 25.],
                [7500., 2600., 4.],
            ]
        } else {
            [
                [5200., 0., -5.],
                [2900., 0., 0.],
                [400., 0., 0.],
                [-2300., 0., 0.],
                [-4900., 0., 6.],
                [-5100., 1700., 22.],
                [-900., 2300., 12.],
                [3600., 1150., 0.],
            ]
        };
        let k = (p * 8.) as usize % 8;
        let blend = (p * 8.).fract();
        let [z, h, toe]: [f32; 3] =
            std::array::from_fn(|i| (keys[k][i] + (keys[(k + 1) % 8][i] - keys[k][i]) * blend) * w);
        let a = b[leg].world([s * 2750., 1000., -5800.]);
        let knee = b[leg + 1].world([s * 2710., -11200., -5750.]);
        let foot = b[leg + 2].world([s * 2660., -23600., -6250.]);
        let dz = z - w * (foot[2] + 5600.);
        let target = [
            (1. - w) * (s * 1410. + 760.) + w * s * 1670.,
            foot[1] - bob + h,
            foot[2] + dz + (1. - w) * (-s * 3000. - 5600. - foot[2]),
        ];
        let dir = |u: [f32; 3], v: [f32; 3]| (v[2] - u[2]).atan2(u[1] - v[1]).to_degrees();
        let len = |u: [f32; 3], v: [f32; 3]| (v[2] - u[2]).hypot(u[1] - v[1]);
        let (l, r, d) = (len(a, knee), len(knee, foot), len(a, target));
        let bend = ((l * l + d * d - r * r) / (2. * l * d))
            .clamp(-1., 1.)
            .acos()
            .to_degrees();
        let upper = dir(a, target) + bend;
        let lower = dir(a, target)
            - ((r * r + d * d - l * l) / (2. * r * d))
                .clamp(-1., 1.)
                .acos()
                .to_degrees();
        let dx = (target[0] - foot[0]) / (a[1] - foot[1]);
        b[leg].around(a, 0, dir(a, knee) - upper);
        b[leg].around(a, 2, dx.to_degrees());
        b[leg + 1].around(knee, 0, dir(knee, foot) - lower);
        let mid = b[leg].world([s * 2710., -11200., -5750.]);
        for j in 0..3 {
            b[leg + 1].t[j] += mid[j] - knee[j];
            b[leg + 2].t[j] += target[j] - foot[j];
        }
        b[leg + 1].around(mid, 2, dx.to_degrees());
        b[leg + 2].around(target, 0, toe);
        let pivot = b[arm].world([s * 4800., 18500., -6100.]);
        for bone in &mut b[arm..arm + 7] {
            bone.around(
                pivot,
                0,
                s * (if running { 30. } else { 15. }) * cyc.cos() * w
                    + s * (4. + breath) * (1. - w),
            );
            bone.around(pivot, 2, s * (2. + s * 1.5 + breath));
        }
        let elbow = b[arm + 1].world([s * 9600., 10800., -6600.]);
        for bone in &mut b[arm + 1..arm + 7] {
            bone.around(elbow, 0, -w * if running { 42. } else { 7. });
        }
        let wrist = b[arm + 2].world([s * 14040., 3810., -6300.]);
        for bone in &mut b[arm + 2..arm + 7] {
            bone.around(wrist, 1, s * (14. + breath * 3.));
            bone.around(wrist, 2, s * (6. + breath * 2.));
        }
    }
}
