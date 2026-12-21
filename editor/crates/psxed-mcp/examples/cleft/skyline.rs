//! The suspended foundry. Paint once across the tile cuts, in host space.
//! The front wall stretches each texel vertically by 5888 / 4544.
//! The low passage frames roughly x=40..83, y=72..101.
pub fn paint() -> ([[u8; 3]; 16], Vec<u8>) {
    let palette = [
        [4, 8, 16],
        [7, 15, 27],
        [10, 24, 39],
        [15, 35, 53],
        [21, 48, 69],
        [29, 63, 86],
        [40, 80, 103],
        [55, 98, 121],
        [75, 119, 141],
        [98, 142, 161],
        [126, 168, 184],
        [157, 193, 201],
        [190, 216, 219],
        [228, 241, 235],
        [51, 176, 205],
        [142, 249, 248],
    ];
    let mut pixels = Vec::with_capacity(128 * 128);
    for y in 0..128i32 {
        for x in 0..128i32 {
            let dx = x - 60;
            let dy = y - 84;
            let radius = (dx as f32).hypot(dy as f32 * 1.296);
            let grain = (x * 37 + y * 71 + x * y * 13) % 17;
            let fog = 13.8 - radius * 0.15 - (dy.max(0) as f32) * 0.31;
            let mut c = (fog + (grain as f32) * 0.035).clamp(1., 13.) as i32;
            // Distant stacks dissolve into the light beneath the rails.
            for (left, width, top) in [
                (7, 16, 44),
                (24, 6, 63),
                (31, 5, 71),
                (36, 7, 76),
                (47, 3, 89),
                (66, 4, 90),
                (75, 6, 74),
                (82, 11, 57),
                (94, 4, 69),
                (97, 18, 41),
            ] {
                let u = x - left;
                if (0..width).contains(&u) && y >= top + if u == 0 { 2 } else { 0 } {
                    c = (c - 2 + i32::from(u == width - 1)).max(1);
                }
            }
            // Broken iron annulus with a backlit inner lip.
            if (13.5..17.8).contains(&radius)
                && !(dx > 8 && (-8..=-5).contains(&dy))
                && !(dx < -9 && (3..=4).contains(&dy))
            {
                c = if radius < 14.4 {
                    8
                } else if radius > 16.7 {
                    5
                } else {
                    2
                };
                if dx.abs() <= 2 || dy == 0 || (dx.abs() * 3 - dy.abs() * 4).abs() <= 2 {
                    c = 4;
                }
            }
            // Tension stays and the tapering mass suspended at their centre.
            let a = dx.abs();
            if a == 4 + (57 - y) / 2 && (19..57).contains(&y) {
                c = c.min(3);
            }
            if (37..=89).contains(&y) && a <= ((y - 37) / 4).min(4).min((89 - y) / 3) {
                c = if dx > 0 { 3 } else { 1 };
                if a == 4 && dx > 0 {
                    c = 7;
                }
                if y == 66 || y == 70 {
                    c = 0;
                }
                if y >= 74 && dx == 0 {
                    c = 14;
                }
            }
            if dx == 0 && (90..=102).contains(&y) {
                c = 15;
            }
            // Sloping conveyors, braced underside and pairs of catenaries.
            let side = if dx < 0 { -1 } else { 1 };
            let span = a - 14;
            if span >= 0 {
                let deck = 87 + side * 2 - span * 2 / 5;
                if y == deck || y == deck + 2 || (y == deck + 1 && span % 4 == 0) {
                    c = 2;
                }
                if y == deck - 1 && span % 11 == 3 {
                    c = 15;
                }
                let wire = 82 + side * 2 - span * span / 42;
                if y == wire || y == wire - 4 || (y > wire && y < deck && span % 8 == 1) {
                    c = c.min(4);
                }
            }
            // Overhead truss with two suspended service lines.
            let crown = 19 - a / 5;
            if (crown..=crown + 3).contains(&y)
                || y == crown + 6
                || (a % 7 == 0 && y > crown && y < crown + 6)
            {
                c = 0;
            }
            if y == crown + 4 && a % 14 < 2 {
                c = 6;
            }
            if a < 25
                && (y == 32 - a * a / 54
                    || y == 34 - a * a / 54
                    || (a == 7 && (23..38).contains(&y)))
            {
                c = 1;
            }
            // Near hoists. Stepped housings, recessed shafts and inspection lights.
            for (left, width, top) in [
                (12, 15, 30),
                (30, 7, 59),
                (85, 10, 48),
                (102, 17, 25),
                (39, 7, 94),
                (73, 6, 92),
                (82, 13, 83),
            ] {
                let u = x - left;
                let v = y - top;
                if (-12..0).contains(&v) && (u == 2 || (u == width - 2 && v >= -6)) {
                    c = 2;
                }
                if v == -12 && u == 2 {
                    c = 10;
                }
                if v >= 0 && (-2..width + 2).contains(&u) && (v == 0 || v == 3) {
                    c = 1;
                }
                if v >= 0 && (0..width).contains(&u) {
                    let face = if dx < 0 { width - 1 - u } else { u };
                    c = match face {
                        0 => 5,
                        1 => 3,
                        3 => 2,
                        _ => 1,
                    };
                    if v % 17 <= 1 || v == 5 {
                        c = 0;
                    }
                    if v % 17 == 2 && face < 4 {
                        c = 4;
                    }
                    if v % 17 == 4 && (1..=2).contains(&face) {
                        c = if v < 30 { 14 } else { 6 };
                    }
                    if v > 40 {
                        c = c.min(3);
                    }
                }
            }
            let edge = x.min(127 - x);
            if edge < 10 || y < 8 {
                c = c.min(edge / 2).min(y / 2);
            }
            if y >= 102 {
                c = c.min((127 - y) / 4);
            }
            pixels.push(c as u8);
        }
    }
    (palette, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizon_wraps_at_the_room_corners() {
        let (palette, pixels) = paint();
        assert_eq!(pixels.len(), 128 * 128);
        assert!(pixels.iter().all(|&i| (i as usize) < palette.len()));
        for row in pixels.chunks_exact(128) {
            assert_eq!(row[0], row[127]);
        }
    }
}
