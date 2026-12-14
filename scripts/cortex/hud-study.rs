// Offline HUD study. Pass a 320x240 closed-stance P6 capture and an output directory.
// Each pair shows the same health and energy in free aim and latch range.
use std::{env, fs, path::Path};
const INK: u32 = 0x030711;
const STEEL: u32 = 0x405468;
const ICE: u32 = 0xb6d9e9;
const WHITE: u32 = 0xefffff;
const TEAL: u32 = 0x56f3da;
const DEEP: u32 = 0x147d87;
struct Canvas(Vec<u8>);
impl Canvas {
    fn dot(&mut self, x: i32, y: i32, c: u32) {
        let p = ((y * 320 + x) * 3) as usize;
        self.0[p..p + 3].copy_from_slice(&c.to_be_bytes()[1..]);
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c)
            }
        }
    }
    fn gem(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for j in -r..=r {
            let k = r - j.abs();
            self.bar(x - k, y + j, k * 2 + 1, 1, c);
        }
    }
    fn mark(&mut self, x: i32, y: i32, lock: bool, style: i32) {
        if !lock {
            for s in [-1, 1] {
                self.bar(x + s * 6 - 2, y - 1, 5, 3, INK);
                self.bar(x + s * 6 - 1, y, 3, 1, ICE);
            }
            self.gem(x, y, 1, INK);
            self.dot(x, y, WHITE);
            return;
        }
        for stroke in [true, false] {
            for a in [-1, 1] {
                for b in [-1, 1] {
                    for i in 0..7 {
                        let (dx, dy) = match style {
                            0 => (i, 10 - i),
                            1 => (if i < 4 { 9 } else { 12 - i }, i),
                            _ => (
                                if i < 4 { 8 } else { 11 - i },
                                if i < 4 { i + 3 } else { 6 },
                            ),
                        };
                        let c = if stroke {
                            INK
                        } else if i < 3 {
                            WHITE
                        } else {
                            TEAL
                        };
                        self.gem(x + a * dx, y + b * dy, stroke as i32, c);
                        if style == 0 {
                            self.gem(x + a * dy, y + b * dx, stroke as i32, c)
                        }
                    }
                }
            }
        }
        self.gem(x, y, 3, INK);
        self.gem(x, y, 2, TEAL);
        self.gem(x, y, 1, INK);
    }
    fn study(&mut self, style: i32, lock: bool) {
        // The old collapsed indicator is confined to a black corner.
        self.bar(6, 9, 26, 26, 0x000008);
        match style {
            0 => {
                for j in 0..7 {
                    self.bar(21, 12 + j, 110 - j, 1, INK);
                    if (1..6).contains(&j) {
                        self.bar(22, 12 + j, 107 - j, 1, STEEL);
                        self.bar(
                            22,
                            12 + j,
                            85 - j,
                            1,
                            [INK, WHITE, ICE, ICE, 0x82a1bf, 0x587695][j as usize],
                        );
                    }
                }
                for i in 0..5 {
                    let x = 36 + i * 11;
                    self.gem(x, 23, 5, INK);
                    self.gem(x, 23, 3, if i < 3 { TEAL } else { STEEL });
                    self.gem(x, 24, 2, if i < 3 { DEEP } else { INK });
                }
                self.gem(20, 18, 13, INK);
                self.gem(20, 18, 11, ICE);
                self.gem(20, 18, 10, INK);
                for j in -8i32..=8 {
                    let w = (8 - j.abs()) * 2 / 3;
                    self.bar(20 - w, 18 + j, w + 1, 1, if j < 0 { WHITE } else { ICE });
                    self.bar(21, 18 + j, w, 1, if j < 0 { TEAL } else { DEEP });
                }
                self.bar(19, 30, 3, 6, INK);
                self.bar(20, 29, 1, 5, TEAL);
            }
            1 => {
                for i in 0..10 {
                    let y = 12 + 7 * i;
                    for j in 0..6 {
                        self.bar(10, y + j, 10, 1, INK);
                        self.bar(
                            11,
                            y + j,
                            8 - j / 2,
                            1,
                            if i < 2 {
                                STEEL
                            } else if j == 0 {
                                WHITE
                            } else {
                                ICE
                            },
                        );
                    }
                }
                for i in 0..5 {
                    let y = 14 + i * 10;
                    self.gem(26, y, 5, INK);
                    self.gem(26, y, 4, if i < 2 { STEEL } else { TEAL });
                    self.gem(26, y, 2, if i < 2 { INK } else { DEEP });
                }
                for j in 0..6 {
                    self.bar(11, 82 + j, 6 - j, 1, TEAL)
                }
            }
            _ => {
                for s in [-1, 1] {
                    for i in 0..5 {
                        for j in 0..5 {
                            let x = 160 + s * (13 + i * 12 + j) - 5;
                            self.bar(x - 1, 214 + j, 13, 1, INK);
                            self.bar(
                                x,
                                214 + j,
                                10,
                                1,
                                if i == 4 {
                                    STEEL
                                } else if j == 0 {
                                    WHITE
                                } else {
                                    ICE
                                },
                            );
                        }
                    }
                }
                for i in -2i32..=2 {
                    let y = 224 - i.abs() * 2;
                    self.gem(160 + i * 12, y, 5, INK);
                    self.gem(160 + i * 12, y, 3, if i.abs() < 2 { TEAL } else { STEEL });
                    self.gem(160 + i * 12, y, 1, if i.abs() < 2 { WHITE } else { INK });
                }
                self.gem(160, 214, 8, INK);
                self.gem(160, 214, 6, ICE);
                self.gem(160, 214, 5, INK);
                self.gem(160, 214, 3, TEAL);
            }
        }
        self.mark(160, 74, lock, style)
    }
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let input = fs::read(&args[1]).unwrap();
    let header = b"P6\n320 240\n255\n";
    let pixels = input.strip_prefix(header).unwrap();
    assert_eq!(pixels.len(), 320 * 240 * 3);
    for style in 0..3 {
        for lock in [false, true] {
            let mut c = Canvas(pixels.to_vec());
            c.study(style, lock);
            fs::write(
                Path::new(&args[2]).join(format!("hud-{style}-{}.ppm", lock as u8)),
                [&header[..], &c.0].concat(),
            )
            .unwrap();
        }
    }
}
