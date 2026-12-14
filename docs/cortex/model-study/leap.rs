//! Bake Aletha's short leap and landing in the original bind space.
//! The motor provides all travel. This only shapes the articulated pose.
use psx_asset::Animation;
use std::fs;
type Vec3 = [f32; 3];
#[derive(Clone, Copy)]
pub(crate) struct Bone {
    pub(crate) m: [Vec3; 3],
    pub(crate) t: Vec3,
}
fn rotate(mut v: Vec3, axis: usize, degrees: f32) -> Vec3 {
    let (s, c) = degrees.to_radians().sin_cos();
    let a = (axis + 1) % 3;
    let b = (axis + 2) % 3;
    (v[a], v[b]) = (v[a] * c - v[b] * s, v[a] * s + v[b] * c);
    v
}
impl Bone {
    pub(crate) fn world(self, at: Vec3) -> Vec3 {
        std::array::from_fn(|j| {
            self.t[j] + (0..3).map(|k| self.m[k][j] * at[k]).sum::<f32>() / 4096.
        })
    }
    pub(crate) fn around(&mut self, pivot: Vec3, axis: usize, angle: f32) {
        for v in &mut self.m {
            *v = rotate(*v, axis, angle);
        }
        let p = rotate(std::array::from_fn(|j| self.t[j] - pivot[j]), axis, angle);
        self.t = std::array::from_fn(|j| p[j] + pivot[j]);
    }
    pub(crate) fn write(self, bytes: &mut Vec<u8>) {
        for v in self.m.into_iter().flatten() {
            bytes.extend((v.round() as i16).to_le_bytes());
        }
        for v in self.t {
            bytes.extend((v.round() as i32).to_le_bytes());
        }
    }
}
fn main() {
    let raw =
        fs::read("projects/cortex-gallery/assets/animations/fall_land_v1/land.psxanim").unwrap();
    let a = Animation::from_bytes(&raw).unwrap();
    assert_eq!((a.frame_count(), a.joint_count()), (13, 26));
    for (name, frames, rate) in [("leap", 8u16, 10u16), ("settle", 13, 30)] {
        let mut buf = raw[..20].to_vec();
        buf[14..16].copy_from_slice(&frames.to_le_bytes());
        buf[16..18].copy_from_slice(&rate.to_le_bytes());
        for f in 0..frames {
            let leap = name == "leap";
            let mut bones: [Bone; 26] = std::array::from_fn(|i| {
                let p = a.pose(if leap { 10 } else { f }, i as u16).unwrap();
                Bone {
                    m: p.matrix.map(|v| v.map(f32::from)),
                    t: [
                        p.translation.x as f32,
                        p.translation.y as f32,
                        p.translation.z as f32,
                    ],
                }
            });
            // The closed hand mesh tapers across the wrist. Continue the
            // forearm axis through the knuckles during unarmed flight.
            for (arm, side) in [(12, -1.), (20, 1.)] {
                bones[arm + 1] = bones[arm];
                let elbow = bones[arm].world([side * 9600., 10800., -6600.]);
                for b in &mut bones[arm..arm + 6] {
                    let flex = if leap {
                        0.
                    } else {
                        [0., 6., 16., 29., 34., 31., 23., 14., 8., 4., 2., 0., 0.][f as usize]
                    };
                    b.around(elbow, 0, -61. - flex);
                }
            }
            if !leap {
                let sweep = [
                    65., 59., 48., 42., 40., 41., 45., 49., 52., 54., 55., 55., 55.,
                ][f as usize];
                for (arm, side) in [(11, -1.), (19, 1.)] {
                    let pivot = bones[arm].world([side * 4700., 17400., -6300.]);
                    for b in &mut bones[arm..arm + 7] {
                        b.around(pivot, 0, sweep);
                        b.around(
                            pivot,
                            2,
                            side * [11., 12., 14., 15., 15., 14., 12., 9., 6., 4., 2., 1., 0.]
                                [f as usize],
                        );
                    }
                }
            }
            if leap {
                // Knee drive, extension, float and reach. Each angle acts on
                // a whole descendant chain, from the toes back to the hip.
                let [lead, bend, trail, fold, toe, sweep, open]: [f32; 7] = [
                    [18., 30., -6., 10., 18., 14., 8.],
                    [44., 53., -17., 16., 25., 22., 12.],
                    [58., 65., -19., 23., 28., 28., 17.],
                    [54., 68., -16., 27., 29., 33., 22.],
                    [42., 61., -12., 24., 27., 34., 24.],
                    [25., 44., -9., 19., 23., 31., 22.],
                    [11., 24., -5., 14., 15., 25., 17.],
                    [3., 10., -2., 7., 8., 17., 12.],
                ][f as usize];
                for (leg, hip, knee, side) in [(1, lead, bend, 1.), (4, trail, fold, -1.)] {
                    bones[leg + 2].around([side * 3100., -23600., -3900.], 0, hip - knee + toe);
                    for b in &mut bones[leg + 1..=leg + 2] {
                        b.around([side * 3100., -11300., -2600.], 0, knee);
                    }
                    for b in &mut bones[leg..=leg + 2] {
                        b.around([side * 3000., -3000., -5100.], 0, -hip);
                    }
                }
                for (arm, side) in [(11, -1.), (19, 1.)] {
                    let pivot = bones[arm].world([side * 4700., 17400., -6300.]);
                    for b in &mut bones[arm..arm + 7] {
                        b.around(pivot, 0, 48. + sweep + side * 12.);
                        b.around(pivot, 2, side * open);
                    }
                }
                bones[9].around([0., 17900., -6500.], 0, -6.);
            }
            for b in bones {
                b.write(&mut buf);
            }
        }
        let len = (buf.len() - 12) as u32;
        buf[8..12].copy_from_slice(&len.to_le_bytes());
        let check = Animation::from_bytes(&buf).unwrap();
        assert_eq!(check.frame_count(), frames);
        fs::write(
            format!("assets/models/cortex-characters/{name}.psxanim"),
            buf,
        )
        .unwrap();
    }
}
