//! Original indexed station tiles. Coordinates are native texels. All wear
//! is deterministic so a palette change doesn't change the scratches.
use psxed_project::{MaterialResource, ProjectDocument, ResourceData, ResourceId};
use std::{fs, path::Path};

type Palette = [[u8; 3]; 16];
const STEEL: Palette = [
    [8, 12, 18],
    [16, 21, 29],
    [24, 31, 41],
    [34, 42, 53],
    [46, 55, 66],
    [58, 69, 80],
    [73, 85, 97],
    [90, 101, 111],
    [111, 123, 131],
    [137, 150, 156],
    [175, 184, 184],
    [216, 218, 199],
    [93, 49, 29],
    [153, 78, 32],
    [213, 135, 55],
    [245, 190, 92],
];
const STONE: Palette = [
    [6, 10, 19],
    [12, 19, 30],
    [19, 30, 45],
    [29, 42, 56],
    [45, 56, 66],
    [66, 79, 92],
    [95, 110, 124],
    [137, 157, 169],
    [181, 197, 200],
    [24, 51, 98],
    [20, 79, 151],
    [12, 127, 216],
    [32, 174, 249],
    [76, 221, 255],
    [161, 244, 255],
    [240, 255, 255],
];

fn hash(x: i32, y: i32) -> i32 {
    let a = (x as u32).wrapping_mul(0x92d68ca3) ^ (y as u32).wrapping_mul(0x4af39529);
    let b = (a ^ (a >> 15)).wrapping_mul(0x45d9f3b);
    ((b ^ (b >> 16)) & 255) as i32
}
fn grain(x: i32, y: i32, t: u8) -> u8 {
    match hash(x, y) {
        0..=12 => t.saturating_sub(1),
        250..=255 => t + 1,
        _ => t,
    }
}
fn bolt(x: i32, y: i32) -> Option<u8> {
    match x * x + y * y {
        0..=1 => Some(if y < 0 { 9 } else { 4 }),
        2..=5 => Some(if y > 1 { 7 } else { 0 }),
        _ => None,
    }
}

// Double row of rollers with cut-back ends. The thin reflected edge
// is broken where the bearing meets each roller.
fn rollers(x: i32, y: i32) -> u8 {
    let d = x.min(63 - x);
    let r = y % 16;
    if d < 5 {
        return match d {
            0 => 1,
            1 => 8,
            2 | 3 if r == 8 => 1,
            _ => 4,
        };
    }
    if d < 9 {
        return if (3..13).contains(&r) {
            [1, 5, 6, 3][(d - 5) as usize]
        } else {
            0
        };
    }
    if d == 9 || d == 10 {
        return 1;
    }
    if d == 31 {
        return 2;
    }
    let c = [0, 1, 3, 4, 6, 7, 6, 5, 4, 4, 3, 3, 3, 2, 1, 1][r as usize];
    grain(x, y, if d == 11 || d == 30 { c / 2 } else { c })
}

// Cold enamel plates. The clipped corners expose the lip underneath.
fn casing(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    if let Some(p) = bolt(a - 7, b - 7) {
        return p;
    }
    let edge = a.min(b).min(a + b - 6);
    if edge <= 0 {
        return 1;
    }
    if edge == 1 {
        return if y < 3 || x < 3 { 9 } else { 3 };
    }
    if (26..38).contains(&x) && b < 5 {
        return if b == 4 { 7 } else { 2 };
    }
    if (16..48).contains(&x) && (45..55).contains(&y) {
        return match y % 4 {
            1 => 2,
            2 => 1,
            3 => 7,
            _ => 5,
        };
    }
    let c = if edge < 4 {
        6
    } else if (13..18).contains(&x) && b > 3 {
        if hash(x, y) < 18 {
            5
        } else {
            13
        }
    } else {
        5
    };
    if edge < 6 && hash(x / 2, y) > 233 {
        8
    } else {
        grain(x, y, c)
    }
}

// Wide enamel chevrons leave a dark joint between repeated press shoes.
fn guard(x: i32, y: i32) -> u8 {
    let y = y / 2;
    let edge = y.min(31 - y);
    if let Some(c) = bolt(x % 32 - 5, y - 6) {
        return c;
    }
    if edge <= 4 {
        return [1, 8, 6, 4, 2][edge as usize];
    }
    let stripe = (x + y) % 32 < 14;
    let flake = hash(x / 2, y / 3) < 14 || hash(x, y) < 8;
    if edge < 8 || flake {
        return grain(x, y, 5);
    }
    if stripe {
        if y < 10 {
            15
        } else if y > 21 {
            13
        } else {
            14
        }
    } else {
        grain(x, y, 2)
    }
}

// Deep accordion shutters, two ribs of reinforcement and countersunk bolts.
fn shutter(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    if a < 10 {
        if let Some(c) = bolt(a - 5, y % 32 - 8) {
            return c;
        }
        return [0, 7, 5, 5, 5, 5, 5, 5, 3, 1][a as usize];
    }
    if a < 13 {
        return 1;
    }
    if (25..39).contains(&x) && (14..18).contains(&y) {
        return 14;
    }
    grain(
        x,
        y,
        [1, 2, 6, 5, 4, 3, 3, 2, 1, 1, 0, 0, 0, 1, 1, 0][(y % 16) as usize],
    )
}

// An angular luminous fault inside a dark inspection window. Fractures
// are interpolated along short segments rather than drawn as a glow decal.
fn fault(x: i32, y: i32) -> u8 {
    let a = x.min(63 - x);
    let b = y.min(63 - y);
    let shell = a.min(b + 8).min(a + b - 2);
    if let Some(v) = bolt(a - 6, b - 6) {
        return v;
    }
    if shell < 13 {
        return [0, 6, 4, 3, 4, 4, 4, 4, 4, 5, 7, 2, 0][shell.max(0) as usize];
    }
    let mut dist = 99;
    for path in [
        &[
            (30, 0),
            (36, 12),
            (28, 22),
            (31, 33),
            (37, 38),
            (27, 51),
            (30, 63),
        ][..],
        &[(46, 1), (42, 16), (29, 23)],
        &[(15, 27), (20, 37), (35, 41)],
        &[(28, 50), (41, 54), (45, 62)],
    ] {
        for line in path.windows(2) {
            let [(u, v), (s, t)] = [line[0], line[1]];
            if y >= v && y <= t {
                let dx = (x - u) * (t - v) - (s - u) * (y - v);
                dist = dist.min(dx.abs() / (t - v).max((s - u).abs()));
            }
        }
    }
    if b < 2 {
        return 0;
    }
    match dist {
        0 => 15,
        1 => 12,
        2 => 10,
        3..=4 => 9,
        _ => grain(x, y, if (x + y / 2) / 8 % 2 == 0 { 2 } else { 3 }),
    }
}
struct Tile {
    name: &'static str,
    palette: Palette,
    pixel: fn(i32, i32) -> u8,
}
const TILES: [Tile; 5] = [
    Tile {
        name: "rollers",
        palette: STEEL,
        pixel: rollers,
    },
    Tile {
        name: "casing",
        palette: STEEL,
        pixel: casing,
    },
    Tile {
        name: "guard",
        palette: STEEL,
        pixel: guard,
    },
    Tile {
        name: "shutter",
        palette: STEEL,
        pixel: shutter,
    },
    Tile {
        name: "fault",
        palette: STONE,
        pixel: fault,
    },
];
impl Tile {
    fn bytes(&self) -> Result<Vec<u8>, String> {
        let indices: Vec<_> = (0..4096).map(|i| (self.pixel)(i % 64, i / 64)).collect();
        if indices.iter().any(|v| *v > 15) {
            return Err(format!("{} exceeds its palette", self.name));
        }
        psxed_tex::encode_indexed_psxt(
            64,
            64,
            psxed_tex::PsxtDepth::Bit4,
            &indices,
            &self.palette,
            false,
        )
        .map_err(|e| format!("{e:?}"))
    }
    fn path(&self) -> String {
        format!("level_textures/intake_{}.psxt", self.name)
    }
}
/// Register the five sorting materials in tile order.
pub fn register(p: &mut ProjectDocument) -> [ResourceId; 5] {
    TILES.each_ref().map(|t| {
        let mut m = MaterialResource::opaque(Some(t.path()));
        if t.name == "fault" {
            m.tint = [205, 215, 230];
        }
        p.add_resource(format!("Sorting / {}", t.name), ResourceData::Material(m))
    })
}
/// Encode each tile and optionally write it to the project.
pub fn bake(root: &Path, write: bool) -> Result<(), String> {
    if write {
        fs::create_dir_all(root.join("level_textures")).map_err(|e| e.to_string())?;
    }
    for t in &TILES {
        let bytes = t.bytes()?;
        let file = root.join(t.path());
        if write {
            fs::write(&file, &bytes).map_err(|e| e.to_string())?;
        }
        if fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))? != bytes {
            return Err(format!("stale tile {}", file.display()));
        }
    }
    Ok(())
}

#[test]
fn shipped_tiles_match_the_indexed_sources() {
    bake(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../projects/cortex-sorting"),
        false,
    )
    .unwrap();
}

/// Export authoring colours before PS1 quantisation and room lighting.
pub fn swatches(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut strip = image::RgbImage::from_pixel(5 * 268 - 12, 256, image::Rgb([8, 15, 25]));
    for (i, t) in TILES.iter().enumerate() {
        let tile = image::RgbImage::from_fn(64, 64, |x, y| {
            image::Rgb(t.palette[(t.pixel)(x as i32, y as i32) as usize])
        });
        tile.save(dir.join(format!("intake_{}.png", t.name)))
            .map_err(|e| e.to_string())?;
        let big = image::imageops::resize(&tile, 256, 256, image::imageops::FilterType::Nearest);
        image::imageops::replace(&mut strip, &big, i as i64 * 268, 0);
    }
    strip
        .save(dir.join("swatches.png"))
        .map_err(|e| e.to_string())
}

// Service doors, abraded at the catches. Vertical runoff collects under
// the bolt heads, while the centre retains its less reflective mill finish.
fn worn_plate(x: i32, y: i32) -> u8 {
    let d = x.min(63 - x);
    let h = y.min(63 - y);
    let base = casing(x, y);
    if d < 4 || h < 4 || bolt(d - 7, h - 7).is_some() {
        return base;
    }
    let fleck = hash(x, y);
    let patch = hash(x / 4, y / 5) / 3 + hash(x / 9, y / 8) / 2 + fleck / 4;
    let run = hash(d, 0);
    if y > 9 && y < 10 + run / 8 && (5..10).contains(&d) && fleck < 185 {
        return if fleck < 26 { 12 } else { 3 };
    }
    if base == 13 && patch > 96 {
        return if fleck < 75 { 8 } else { 4 };
    }
    if base != 5 && base != 4 && base != 6 {
        return base;
    }
    if d.min(h) < 7 && fleck < 55 {
        return if fleck < 14 { 10 } else { 2 };
    }
    if (2 * x + y) % 41 == 0 && fleck < 95 {
        return 7;
    }
    let mut c = 4 + patch / 90;
    if y < 8 || d < 7 || y > 55 {
        c -= 1
    }
    if (y == 17 || y == 41) && d > 8 {
        c = 3
    }
    if (y == 18 || y == 42) && d > 8 {
        c = 7
    }
    grain(x, y, c as u8)
}
/// Write the worn service plate texture to the project.
pub fn service_plate(root: &Path) -> Result<(), String> {
    let t = Tile {
        name: "casing",
        palette: [
            [8, 10, 12],
            [18, 19, 20],
            [29, 29, 29],
            [42, 41, 38],
            [58, 57, 52],
            [75, 73, 65],
            [92, 89, 80],
            [117, 112, 99],
            [148, 143, 128],
            [173, 169, 153],
            [204, 193, 176],
            [217, 215, 205],
            [108, 60, 32],
            [166, 94, 31],
            [220, 140, 55],
            [255, 197, 100],
        ],
        pixel: worn_plate,
    };
    fs::write(root.join(t.path()), t.bytes()?).map_err(|e| e.to_string())
}
