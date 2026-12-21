//! Build the counterflow intake from empty grid modules. Run from editor root.
use psxed_project::{
    grid::{
        bands::{Anchor, BandSet},
        tree::edge_overrides::leaf_edge_key,
        walk::{self, Spawn, WalkLimits},
        GridRoom, GridSector, GridSurface, LeafKey, WallEdge,
    },
    NodeKind, ProjectDocument, ResourceId, Scene,
};

#[path = "sorting/tiles.rs"]
pub mod tiles;
use std::path::Path;

fn mat(id: u16) -> Option<ResourceId> {
    Some(ron::from_str(&format!("({id})")).unwrap())
}
fn pos(x: f32, y: f32, z: f32) -> [f32; 3] {
    [1280. * x, y * 1.25, 1280. * z]
}
fn light(
    s: &mut Scene,
    name: &str,
    x: f32,
    y: f32,
    z: f32,
    color: [u8; 3],
    intensity: f32,
    radius: f32,
) {
    let id = s.add_node(
        s.root,
        name,
        NodeKind::PointLight {
            color,
            intensity,
            radius,
        },
    );
    s.node_mut(id).unwrap().transform.translation = pos(x, y, z);
}

const DECK: i32 = 3072;
struct Kit {
    room: GridRoom,
    tiles: [ResourceId; 5],
}
impl Kit {
    fn cell(
        &mut self,
        x: i32,
        z: i32,
        h: [i32; 4],
        top: [i32; 4],
        m: Option<ResourceId>,
        wall: Option<ResourceId>,
    ) {
        let mut a = GridSurface::flat(h[0], m);
        a.heights = h;
        let mut b = GridSurface::flat(top[0], mat(236));
        b.heights = top;
        let mut s = GridSector::with_surfaces(Some(a), Some(b));
        s.set_ground_wall_material(wall);
        assert!(
            self.room
                .set_sector(x as usize, z as usize, Some(s))
                .is_none(),
            "overlap at {x},{z}"
        );
    }
    fn trim(&mut self, x: i32, z: i32, edge: WallEdge, set: u8) {
        let k = leaf_edge_key(LeafKey::sector([x, z]), edge);
        self.room.edge_overrides.edit(k, |v| v.band_set = Some(set));
    }
    // Each straight is three cells wide. The middle square of a bend is
    // a separate landing. Vary the length without changing the socket.
    fn hall(&mut self, x: i32, z: i32, len: i32, east: bool, base: i32) {
        for i in 0..len {
            for u in -1i32..=1 {
                let (a, b) = if east { (x + i, z + u) } else { (x + u, z + i) };
                let rib = i % 3 == 0;
                let slope = if east {
                    [u, u, u + 1, u + 1]
                } else {
                    [u, u + 1, u + 1, u]
                };
                let c = slope.map(|v| i32::from(v == -1 || v == 2));
                self.cell(
                    a,
                    b,
                    c.map(|v| base + v * if rib { 1024 } else { 512 }),
                    c.map(|v| {
                        base + 4352 - v * if rib { 1280 } else { 896 } - if rib { 512 } else { 0 }
                    }),
                    mat(if u == 0 {
                        237
                    } else if rib {
                        238
                    } else {
                        239
                    }),
                    mat(236),
                );
                if rib {
                    for e in if east {
                        [WallEdge::West, WallEdge::East]
                    } else {
                        [WallEdge::North, WallEdge::South]
                    } {
                        self.trim(a, b, e, 4)
                    }
                }
                if u != 0 {
                    self.trim(
                        a,
                        b,
                        match (east, u) {
                            (true, -1) => WallEdge::North,
                            (true, _) => WallEdge::South,
                            (false, -1) => WallEdge::West,
                            _ => WallEdge::East,
                        },
                        if rib { 5 } else { 0 },
                    );
                }
            }
        }
    }
    fn landing(&mut self, x: i32, z: i32, h: i32) {
        for dx in -1..=1 {
            for dz in -1..=1 {
                self.cell(x + dx, z + dz, [h; 4], [h + 4224; 4], mat(237), mat(236));
            }
        }
    }
    // Reversible 8-sector ramp. Three sectors of rise, level landings.
    fn ramp(&mut self, x: i32, z: i32, up: bool) {
        for i in 0..8 {
            for u in 0..3 {
                let y = |v| if up { v * 384 } else { DECK - v * 384 };
                let (a, b) = (y(i), y(i + 1));
                let edge = [u, u + 1, u + 1, u].map(|k| if k == 0 || k == 3 { 1 } else { 0 });
                let mut lane = [a, a, b, b];
                for j in 0..4 {
                    lane[j] += edge[j] * if i % 4 == 0 { 832 } else { 272 };
                }
                let crown = edge.map(|e| {
                    if i % 4 == 0 {
                        a + 4800 - e * 1100
                    } else {
                        9728 - e * 1200
                    }
                });
                self.cell(
                    x + u,
                    z + i,
                    lane,
                    crown,
                    mat(if u == 1 { 237 } else { 238 }),
                    mat(239),
                );
            }
        }
    }
    // A nave module bridges a shallow crest. The bridge rises a sector
    // while the two service lanes fall by three. All heights meet at the aprons.
    fn spine(&mut self, x: i32, z: i32, ring: bool) {
        let crest = |v: i32| DECK + 128 * (8 - (v - 15).abs());
        let d = (x - 10).abs();
        let ribs = [(0, 4064), (0, 4352), (1088, 3184), (1408, 2800)];
        let at = |u: i32| ribs[(u * 2 - 21).unsigned_abs() as usize / 2];
        let across = [x, x + 1, x + 1, x];
        let along = [z, z, z + 1, z + 1];
        let mut lo = [0; 4];
        let mut hi = [0; 4];
        for i in 0..4 {
            let (toe, head) = at(across[i]);
            let base = crest(along[i]);
            lo[i] = base
                + if d <= 1 {
                    0
                } else if d == 2 {
                    if ring {
                        toe + 256
                    } else {
                        toe / 3 + 96
                    }
                } else if ring {
                    head - 72
                } else {
                    -base
                };
            hi[i] = if ring {
                if d == 3 {
                    base + head + 72
                } else {
                    base + head
                }
            } else {
                12672 - (across[i] * 2 - 21).abs() * 384
            };
        }
        self.cell(
            x,
            z,
            lo,
            hi,
            mat(if d <= 1 {
                237
            } else if ring {
                238
            } else {
                239
            }),
            mat(236),
        );
        if ring {
            for e in [WallEdge::North, WallEdge::South] {
                self.trim(x, z, e, 4)
            }
            if d == 3 {
                self.trim(
                    x,
                    z,
                    if x < 10 {
                        WallEdge::East
                    } else {
                        WallEdge::West
                    },
                    5,
                );
            }
        }
    }
    // A pair of stepped plungers hangs above each lower conveyor.
    fn bay(&mut self, z: i32) {
        for j in 0..4 {
            for x in 0i32..21 {
                if (2..5).contains(&x) || (16..19).contains(&x) {
                    continue;
                }
                let d = (x - 10).abs();
                if d <= 3 {
                    self.spine(x, z + j, j == 0);
                    continue;
                }
                let piston = (4..=5).contains(&d) && j < 2;
                let (floor, m) = match d {
                    4..=5 if piston => (1280, Some(self.tiles[0])),
                    4..=5 => (0, Some(self.tiles[0])),
                    9..=10 => (if j == 0 { 6912 } else { 4352 }, mat(239)),
                    _ => (0, mat(239)),
                };
                let top = if piston && ((z == 19 && x < 10) || (z == 11 && x > 10)) {
                    8192 + (d - 4) * 640
                } else if piston {
                    if d == 4 {
                        5120
                    } else {
                        5632
                    }
                } else if j == 0 {
                    11264 - d * 320
                } else if d == 10 {
                    9984
                } else {
                    15360
                };
                self.cell(
                    x,
                    z + j,
                    [floor; 4],
                    [top; 4],
                    m,
                    mat(if piston { 238 } else { 236 }),
                );
                if piston {
                    for e in [
                        WallEdge::North,
                        WallEdge::East,
                        WallEdge::South,
                        WallEdge::West,
                    ] {
                        self.trim(x, z + j, e, 2)
                    }
                }
            }
        }
    }
    fn apron(&mut self, z: i32) {
        for j in 0..3 {
            for x in 0i32..21 {
                let d = (10 - x).abs();
                self.cell(
                    x,
                    z + j,
                    [if d > 8 { DECK + 1536 } else { DECK }; 4],
                    [8704 - 256 * d; 4],
                    mat(if d > 8 {
                        239
                    } else if j == 1 {
                        237
                    } else {
                        238
                    }),
                    mat(236),
                );
            }
        }
    }
}
fn main() -> Result<(), String> {
    let root = Path::new("projects/cortex-intake");
    let mut p = ProjectDocument::load_from_path("projects/rib-room-h/project.ron")
        .map_err(|e| e.to_string())?;
    p.name = "Cortex Ignition / Counterflow".into();
    let tiles = tiles::register(&mut p);
    tiles::bake(root, true)?;
    let mut k = Kit {
        room: GridRoom::new_derived("Counterflow", 21, 39),
        tiles,
    };
    k.room.ambient = [26, 32, 44];
    k.room.defaults.wall_material = mat(236);
    for (name, ms) in [
        (
            "Service",
            [mat(238), mat(236), mat(239), mat(358), mat(236)],
        ),
        ("Flange", [mat(358), mat(238), mat(243), mat(238), mat(358)]),
        (
            "Ram",
            [
                Some(tiles[2]),
                Some(tiles[1]),
                mat(358),
                Some(tiles[3]),
                mat(238),
            ],
        ),
        (
            "Sample",
            [mat(238), mat(358), Some(tiles[4]), mat(358), mat(238)],
        ),
    ] {
        let mut b = BandSet::single(name, ms[0]);
        for (i, h) in [
            Anchor::Bottom(192),
            Anchor::Bottom(704),
            Anchor::Bottom(896),
            Anchor::Top(320),
        ]
        .into_iter()
        .enumerate()
        {
            b.insert_line(i, h);
            b.set_band_material(i + 1, ms[i + 1]);
        }
        k.room.band_sets.push(b);
    }
    use psxed_project::face_uv::UvMode;
    // Recessed sheet metal behind a narrow steel lip. World mapping on
    // the tall webs keeps the native metal grain independent of wall height.
    let mut rim = BandSet::single("Portal / cut silver", mat(358));
    for (i, h) in [Anchor::Bottom(96), Anchor::Top(96)]
        .into_iter()
        .enumerate()
    {
        rim.insert_line(i, h);
    }
    rim.set_band_material(1, mat(236));
    for band in &mut rim.bands {
        band.uv.mode = UvMode::world(32);
    }
    k.room.band_sets.push(rim);
    let mut foot = BandSet::single("Portal / foot", mat(242));
    for (i, h) in [Anchor::Bottom(256), Anchor::Bottom(512), Anchor::Top(160)]
        .into_iter()
        .enumerate()
    {
        foot.insert_line(i, h);
    }
    foot.set_band_material(1, mat(243));
    foot.set_band_material(2, mat(239));
    k.room.band_sets.push(foot);
    let ram = &mut k.room.band_sets[2];
    ram.set_band_material(3, mat(236));
    for band in &mut ram.bands {
        band.uv.mode = UvMode::world(32);
    }
    ram.bands[0].uv.mode = UvMode::fit(1, 1);
    ram.bands[1].uv.mode = UvMode::fit(1, 1);
    k.room.defaults.bands = Some(0);
    k.hall(10, 0, 4, false, DECK);
    k.apron(4);
    for z in [7, 11, 15, 19] {
        k.bay(z)
    }
    for x in [2, 16] {
        k.ramp(x, 7, false);
        k.ramp(x, 15, true)
    }
    k.apron(23);
    k.hall(10, 26, 3, false, DECK);
    k.landing(10, 30, DECK);
    k.hall(12, 30, 4, true, DECK);
    k.landing(17, 30, DECK);
    k.hall(17, 32, 7, false, DECK);
    // A flat shoulder and a shallow central notch distinguish the rib
    // from a pointed arch. Only those shoulders need half-sector leaves.
    let shoulders: Vec<_> = [7, 11, 15, 19]
        .into_iter()
        .flat_map(|z| [9, 11].map(|x| LeafKey::sector([x, z])))
        .collect();
    psxed_project::grid::tree::ops::subdivide_all_to(&mut k.room, &shoulders, 3);
    let keys: Vec<_> = k
        .room
        .leaves()
        .filter(|(key, _)| shoulders.iter().any(|a| a.cell() == key.cell()))
        .map(|(key, _)| key)
        .collect();
    for key in keys {
        let ceil = k.room.leaf_mut(key).unwrap().ground_ceiling_mut().unwrap();
        for (i, u) in [key.x, key.x + 2, key.x + 2, key.x].into_iter().enumerate() {
            if u == 38 || u == 46 {
                ceil.heights[i] += 144;
            }
        }
    }
    // One cold glass strip. The end caps stay dark when it repeats.
    let mut glass =
        psxed_project::MaterialResource::opaque(Some("level_textures/intake_gauge.psxt".into()));
    glass.tint = [205, 240, 250];
    let gauge = p.add_resource(
        "Intake / gauge",
        psxed_project::ResourceData::Material(glass),
    );
    let palette = [
        [5, 12, 19],
        [13, 31, 43],
        [36, 61, 72],
        [20, 97, 116],
        [59, 177, 188],
        [139, 249, 234],
        [226, 255, 251],
        [65, 94, 102],
        [8, 20, 28],
        [18, 32, 40],
        [30, 45, 56],
        [57, 68, 78],
        [60, 78, 92],
        [95, 115, 129],
        [137, 158, 174],
        [186, 197, 210],
    ];
    let idx: Vec<u8> = (0i32..4096)
        .map(|i| {
            let x = i % 64;
            let y = i / 64;
            let a = x.min(63 - x);
            if a < 3 {
                return if a == 1 { 7 } else { 0 };
            }
            match y.min(63 - y) {
                0..=4 => 0,
                5..=9 => 2,
                10..=16 => 1,
                17..=20 => 3,
                21..=24 => 4,
                25..=29 => 5,
                _ => 6,
            }
        })
        .collect();
    let bytes =
        psxed_tex::encode_indexed_psxt(64, 64, psxed_tex::PsxtDepth::Bit4, &idx, &palette, false)
            .map_err(|e| format!("{e:?}"))?;
    std::fs::write(root.join("level_textures/intake_gauge.psxt"), bytes)
        .map_err(|e| e.to_string())?;
    // Deep reveal, a thin light line behind two sloping lips.
    let mut slit = BandSet::single("Gauge / horizon", mat(239));
    for (i, h) in [4512, 4800, 5056, 5312].into_iter().enumerate() {
        slit.insert_line(i, Anchor::Abs(h));
    }
    slit.set_band_material(1, mat(238));
    slit.set_band_material(2, Some(gauge));
    slit.bands[2].uv.mode = UvMode::fit(1, 1);
    slit.set_band_material(3, mat(238));
    k.room.band_sets.push(slit);
    for x in 9..12 {
        k.trim(x, 0, WallEdge::North, 6);
        for z in 0..2 {
            let sec = k.room.sector_mut(x as usize, z).unwrap();
            let side = if x == 10 { 0 } else { 64 };
            let h = if z == 0 { 1312 } else { 864 };
            sec.ground_floor_mut().unwrap().heights = [DECK + h + side; 4];
            sec.ground_ceiling_mut().unwrap().heights = [DECK + 3712 - h - side; 4];
        }
    }
    let eye = [13440, 6592, 31744];
    let aim = [13440, 5376, 13056];
    let (yaw, pitch) = psxed_mcp::shot::heading_toward(eye, aim)?;
    p.editor_camera.orbit_target = aim;
    p.editor_camera.orbit_radius = 18731;
    p.editor_camera.orbit_yaw_q12 = yaw;
    p.editor_camera.orbit_pitch_q12 = pitch;
    let s = p.active_scene_mut();
    if let NodeKind::World {
        start_abilities, ..
    } = &mut s.node_mut(s.root).unwrap().kind
    {
        *start_abilities = psxed_project::PlayerAbilities::none();
    }
    let nodes: Vec<_> = s
        .nodes()
        .iter()
        .filter(|n| n.parent == Some(s.root))
        .map(|n| (n.id, n.name.clone()))
        .collect();
    for (id, n) in nodes {
        let dest = match n.as_str() {
            "Aletha (Player)" => pos(17.5, 3072., 37.5),
            "Tunnel checkpoint" => pos(17.5, 3072., 36.5),
            "Fragment sprint" => pos(17.5, 3072., 32.5),
            "Fragment dash" => pos(10.5, 3072., 24.5),
            _ => {
                s.remove_node(id);
                continue;
            }
        };
        s.node_mut(id).unwrap().transform.translation = dest;
    }
    let w = s.world.grid_mut().unwrap();
    w.rooms = vec![k.room];
    w.mesh_assets.clear();
    let stops = [
        [17, 37],
        [17, 30],
        [10, 30],
        [10, 24],
        [10, 15],
        [3, 15],
        [17, 15],
        [10, 5],
        [10, 3],
    ];
    for cell in stops {
        let a = walk::analyse(w, &[Spawn { room: 0, cell }], &WalkLimits::DEFAULT)
            .ok_or("invalid walk scale")?;
        for dest in stops {
            let t = a.rooms[0].cell(dest).unwrap();
            if !a.reach_ran || !t.standable || t.unreachable {
                return Err(format!("route {cell:?} -> {dest:?}: {t:?}"));
            }
        }
    }
    for (x, z) in [
        (17., 37.),
        (18., 33.),
        (17., 30.),
        (13., 30.),
        (10., 28.),
        (10., 24.),
        (10., 5.),
        (10., 1.),
    ] {
        light(
            s,
            "Recess",
            x,
            4250.,
            z,
            [173, 211, 255],
            if z < 6. { 0.72 } else { 1.45 },
            3.6,
        )
    }
    for z in [7.8, 11.8, 15.8, 19.8] {
        for x in [6., 15.] {
            light(
                s,
                "Ram / seam",
                x,
                2570.,
                z + 1.6,
                [32, 139, 255],
                1.95,
                3.6,
            );
            light(
                s,
                "Ram / crown",
                x,
                6800.,
                z + 2.3,
                [152, 201, 255],
                1.1,
                5.2,
            );
        }
        light(s, "Bridge", 10.5, 5200., z, [175, 210, 255], 0.49, 4.);
    }
    for x in [3.5, 17.5] {
        for z in [5., 10., 15., 20., 24.] {
            light(
                s,
                "Ramp",
                x,
                if z == 15. { 1100. } else { 3990. },
                z,
                if z == 24. {
                    [255, 166, 72]
                } else {
                    [162, 205, 255]
                },
                1.95,
                4.7,
            );
        }
    }
    light(s, "Sample", 10.5, 4700., 1., [36, 162, 255], 3., 3.3);
    for z in [8.5, 16.5] {
        for x in [7.8, 13.2] {
            light(s, "Guide / white", x, 5600., z, [156, 206, 255], 2.0, 3.6);
        }
        light(s, "Vault", 10.5, 9700., z, [101, 154, 230], 2.2, 6.5);
    }
    for x in [6.5, 14.5] {
        light(
            s,
            "North / header",
            x,
            5200.,
            5.2,
            [154, 190, 230],
            2.6,
            4.5,
        );
    }
    for z in [7., 11., 15., 19.] {
        let h = DECK + 128 * (8 - (z as i32 - 15).abs());
        for x in [8.98, 12.02] {
            light(
                s,
                "Portal / step",
                x,
                h as f32 + 540.,
                z + 1.24,
                [213, 226, 245],
                2.1,
                2.2,
            );
        }
        light(
            s,
            "Portal / return",
            10.5,
            h as f32 + 3110.,
            z + 1.75,
            [144, 182, 232],
            1.5,
            3.4,
        );
    }
    for z in [7.5, 11.5, 15.5, 19.5] {
        for x in [9., 12.] {
            light(s, "Knee", x, 6200., z + 1.35, [162, 206, 255], 1.58, 2.9);
        }
    }
    let report = psxed_mcp::grid::read::cook_check(&p, root);
    println!("{report}");
    if !report.starts_with("cook: OK") {
        return Err("cook failed".into());
    }
    p.save_to_path(root.join("project.ron"))
        .map_err(|e| e.to_string())
}

#[test]
fn each_lane_works_with_the_other_two_removed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../projects/cortex-intake");
    let p = ProjectDocument::load_from_path(root.join("project.ron")).unwrap();
    let s = p.active_scene();
    let NodeKind::World {
        start_abilities, ..
    } = &s.node(s.root).unwrap().kind
    else {
        panic!()
    };
    assert_eq!(start_abilities, &psxed_project::PlayerAbilities::none());
    for lane in [3, 10, 17] {
        let mut w = s.world.grid().unwrap().clone();
        let r = &mut w.rooms[0];
        assert!(r.meshes.is_empty() && r.planes.is_empty());
        for z in 7..23 {
            for x in 0usize..21 {
                if x.abs_diff(lane) > 1 {
                    r.take_sector(x, z);
                }
            }
        }
        for (cell, target) in [([17, 37], [10, 3]), ([10, 3], [17, 37])] {
            let a = walk::analyse(&w, &[Spawn { room: 0, cell }], &WalkLimits::DEFAULT).unwrap();
            let end = a.rooms[0].cell(target).unwrap();
            assert!(
                a.reach_ran && end.standable && !end.unreachable,
                "lane {lane}, {cell:?} to {target:?}"
            );
        }
    }
}
