//! Cast iron inspection seal. Echo the suspended mass in the Cleft skyline.
//! Index zero stays transparent in the prop palette and unused in the panel.
pub fn paint() -> ([[u8; 3]; 16], Vec<u8>) {
    let palette = [
        [0, 0, 0],
        [5, 9, 15],
        [10, 17, 26],
        [15, 25, 36],
        [22, 34, 48],
        [31, 46, 62],
        [42, 59, 76],
        [55, 74, 92],
        [73, 93, 111],
        [94, 118, 131],
        [129, 155, 167],
        [176, 201, 205],
        [22, 75, 96],
        [46, 140, 161],
        [111, 212, 222],
        [207, 253, 248],
    ];
    let mut pixels = Vec::with_capacity(4096);
    for y in 0..64 {
        for x in 0..64 {
            pixels.push(texel(x, y));
        }
    }
    (palette, pixels)
}

fn texel(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    let dx = x - 32;
    let dy = y - 33;
    let u = dx.abs();
    let v = dy.abs();
    let patina = ((x * 23 + y * 41 + x * y * 3) ^ (y * 29 + x / 4)) & 31;
    let steel =
        |tone: i32| (tone + i32::from(patina > 28) - i32::from(patina < 4)).clamp(1, 11) as u8;
    // Narrow slide tracks with dark breaks where the guide shoes end.
    if a < 6 {
        return steel([1, 6, 3, 1, 8, 4][a as usize] - if b == 12 || b == 22 { 3 } else { 0 });
    }
    if b < 4 {
        return steel([1, 6, 4, 2][b as usize]);
    }
    let cut = (a - 7).min(b - 6).min(a + b - 21);
    if cut < 0 {
        if a == 10 && b == 9 {
            return 10;
        }
        if (a - 10).abs() + (b - 9).abs() <= 1 {
            return 1;
        }
        return steel(if a + b == 18 { 7 } else { 4 });
    }
    if cut < 3 {
        return steel([1, 8, 3][cut as usize]);
    }
    let rim = dx * dx + dy * dy;
    let lit = dx + dy < 0;
    if rim > 21 * 21 {
        // Recessed thrust ribs and the vertical parting line of the mould.
        if u == 0 || v == 0 {
            return 1;
        }
        if u == 1 || v == 1 {
            return 7;
        }
        if u + v == 33 {
            return 2;
        }
        return steel(if u + v < 33 { 5 } else { 4 });
    }
    if rim > 19 * 19 {
        return steel(if rim > 20 * 20 {
            1
        } else if lit {
            9
        } else {
            4
        });
    }
    if rim > 16 * 16 {
        if u <= 1 || v <= 1 || (u - v).abs() < 2 {
            return 2;
        }
        return steel(if lit { 5 } else { 7 });
    }
    if rim > 14 * 14 {
        if u <= 2 || (v == 0 && dx > 0) {
            return 1;
        }
        return if rim > 15 * 15 {
            12
        } else if lit {
            14
        } else {
            13
        };
    }
    // An undercut, faceted spindle divides the light well. Two thin collars
    // interrupt the taper, matching the cuts on the far suspension.
    let width = ((y - 17) / 2).min(4).min((41 - y) / 2);
    if u <= width {
        if y == 26 || y == 29 {
            return 1;
        }
        if dx == 0 && y >= 33 {
            return 14;
        }
        return if dx > 0 {
            if u == width {
                11
            } else {
                5
            }
        } else {
            1
        };
    }
    if dx == 0 && y >= 41 {
        return 15;
    }
    if v <= 1 && u >= 7 {
        return if dy == -1 { 9 } else { 1 };
    }
    if rim > 12 * 12 {
        return 1;
    }
    steel((11 - rim / 18).max(3))
}

#[cfg(test)]
mod tests {
    #[test]
    fn seal_keeps_the_prop_opaque_and_the_filament_intact() {
        let (_, pixels) = super::paint();
        assert_eq!(pixels.len(), 4096);
        assert!(pixels.iter().all(|p| (1..16).contains(p)));
        for y in 34..=46 {
            assert!(pixels[y * 64 + 32] >= 14);
        }
    }
}
