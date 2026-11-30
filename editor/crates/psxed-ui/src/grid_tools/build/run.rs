//! The documents the Build tools make: one function per kind that turns the
//! shape the pointer drew and the options of the options bar into the SDK
//! operation, and a refusal into a plain sentence.
//!
//! Everything here is pure over a [`ProjectDocument`], so the gesture can
//! restore the document and apply again at every pointer move, and the tests
//! can call it without a window.

use std::collections::BTreeSet;

use psxed_project::grid::edit::verbs::arcade::{
    build_arcade, build_colonnade, ArcadeParams, Colonnade, Layout,
};
use psxed_project::grid::edit::verbs::bay_corridor::{lay_bay_corridor, BayCorridor};
use psxed_project::grid::edit::verbs::bridge::{build_bridge, BridgeParams, BridgeRefusal};
use psxed_project::grid::edit::verbs::building::{build_building, BuildingParams};
use psxed_project::grid::edit::verbs::corridor::{
    lay_corridor, CorridorParams, LegShape, Waypoint,
};
use psxed_project::grid::edit::verbs::doorway_door::{doorway_with_door, DoorwayDoor};
use psxed_project::grid::edit::verbs::opening::{
    arch_head, cut_opening_on_span, ArchShape, OpeningKind, OpeningParams, OpeningProfile,
    OpeningRefusal,
};
use psxed_project::grid::edit::verbs::room::{lay_room, Footprint, RoomParams, RoomTarget};
use psxed_project::grid::edit::verbs::ruin::{ruin_region, RuinParams};
use psxed_project::grid::edit::verbs::style::Roles;
use psxed_project::grid::edit::verbs::styled::{
    lay_styled_corridor, lay_styled_room, StyledCorridor, StyledRoom,
};
use psxed_project::grid::edit::verbs::terrain::{lay_terrain, Edge, TerrainParams, TerrainRefusal};
use psxed_project::grid::edit::CellRect;
use psxed_project::grid::sector::WallEdge;
use psxed_project::grid::units::SECTOR_UNITS;
use psxed_project::grid::ArchProfile;
use psxed_project::{InteractableKind, NodeId, NodeKind, ProjectDocument, SwitchBehavior};

use super::options::{
    ArcProfile, BuildKind, DoorOpts, Lock, OpeningHead, Options, RoomShape, StyleResolved,
};

/// A run along a wall, as the Opening and Door tools read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WallRun {
    pub room: usize,
    /// A sector the wall is seen from (its other axis fixes the wall).
    pub cell: [i32; 2],
    pub side: WallEdge,
    /// The storey (span) the wall belongs to.
    pub span: u8,
    /// Start and end along the wall, world clicks (end exclusive).
    pub from: i32,
    pub to: i32,
}

/// What the pointer drew.
#[derive(Clone, Debug, Default)]
pub(crate) struct Geo {
    /// The room the gesture was started in.
    pub room: usize,
    /// Floor height under the press, room relative, grid units.
    pub base: i32,
    /// Anchor and current cell of a rectangle, world sectors.
    pub a: [i32; 2],
    pub b: [i32; 2],
    /// Lasso corners in sector coordinates.
    pub poly: Vec<[f64; 2]>,
    /// Corridor waypoints and the floor height each names, if any.
    pub path: Vec<([i32; 2], Option<i32>)>,
    /// A wall run for an opening or a door.
    pub wall: Option<WallRun>,
    /// The two ends of a bridge deck: world sector, floor height.
    pub ends: Vec<([i32; 2], i32)>,
    /// The whole room instead of a rectangle (Ruin).
    pub whole_room: bool,
    /// Where a lever or checkpoint stands.
    pub spot: Option<[i32; 2]>,
    /// The vertical amount the pointer or a typed number gave, grid units.
    pub value: Option<i32>,
}

impl Geo {
    /// The rectangle from the anchor to the current cell.
    pub fn rect(&self) -> CellRect {
        CellRect::from_corners(self.a, self.b)
    }
}

/// What applying a kind did.
#[derive(Clone, Debug, Default)]
pub(crate) struct Outcome {
    /// The document changed.
    pub changed: bool,
    /// One line for the hint bar: what was made, or why not.
    pub text: String,
    /// `text` is a refusal.
    pub refused: bool,
}

impl Outcome {
    fn made(text: String) -> Self {
        Self {
            changed: true,
            text,
            refused: false,
        }
    }

    fn refusal(text: String) -> Self {
        Self {
            changed: false,
            text,
            refused: true,
        }
    }

    fn wait(text: &str) -> Self {
        Self {
            changed: false,
            text: text.to_string(),
            refused: false,
        }
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The next free room name: "Room 2", "Corridor 3".
fn name_of(project: &ProjectDocument, stem: &str) -> String {
    let n = project
        .active_scene()
        .world
        .grid()
        .map_or(0, |w| w.rooms.len());
    format!("{stem} {}", n + 1)
}

fn target(project: &ProjectDocument, into: bool, room: usize, stem: &str) -> RoomTarget {
    if into {
        RoomTarget::Existing(room)
    } else {
        RoomTarget::New(name_of(project, stem))
    }
}

/// Apply `kind` over `geo` to `project`. The document is untouched when the
/// outcome is a refusal or when there is not enough drawn yet.
pub(crate) fn apply(
    project: &mut ProjectDocument,
    kind: BuildKind,
    o: &Options,
    geo: &Geo,
) -> Outcome {
    if project.active_scene().world.grid().is_none() {
        return Outcome::refusal("This scene has no grid world".to_string());
    }
    match kind {
        BuildKind::Room => room(project, o, geo),
        BuildKind::Corridor => corridor(project, o, geo),
        BuildKind::Opening => opening(project, o, geo),
        BuildKind::Arcade | BuildKind::Colonnade => arcade(project, kind, o, geo),
        BuildKind::Bridge => bridge(project, o, geo),
        BuildKind::Building => building(project, o, geo),
        BuildKind::Terrain => terrain(project, o, geo),
        BuildKind::Ruin => ruin(project, o, geo),
        BuildKind::Door => door(project, o, geo),
        BuildKind::Lever | BuildKind::Checkpoint => place_object(project, kind, o, geo),
    }
}

fn with_world<R>(
    project: &mut ProjectDocument,
    f: impl FnOnce(&mut psxed_project::grid::GridWorld, &Roles) -> R,
) -> R {
    let roles = Roles::graybox(project);
    let world = project
        .active_scene_mut()
        .world
        .grid_mut()
        .expect("checked by apply");
    f(world, &roles)
}

fn room(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    let rect = geo.rect();
    let opts = &o.room;
    let height = geo.value.unwrap_or(opts.height);
    let tgt = target(project, opts.into_this, geo.room, "Room");
    let styled = match &opts.style {
        StyleResolved::Plain => None,
        other => Some(other.clone()),
    };
    let base = geo.base;
    if let Some(StyleResolved::Style(style)) = styled {
        let out = with_world(project, |w, roles| {
            lay_styled_room(
                w,
                &StyledRoom {
                    target: tgt,
                    rect,
                    base,
                    style,
                    roles: *roles,
                },
            )
        });
        return match out {
            Ok(r) => Outcome::made(format!(
                "Room of {} in style, {}",
                plural(r.styled, "sector", "sectors"),
                plural(r.piers, "pier", "piers")
            )),
            Err(e) => Outcome::refusal(e.describe()),
        };
    }
    let footprint = match opts.shape {
        RoomShape::Rectangle => Footprint::Rect(rect),
        RoomShape::Octagon => Footprint::Octagon {
            rect,
            cut: opts.cut,
        },
        RoomShape::Lasso => {
            if geo.poly.len() < 3 {
                return Outcome::wait("Click the corners of the room, Enter closes it");
            }
            Footprint::Polygon(geo.poly.clone())
        }
    };
    let out = with_world(project, |w, roles| {
        let mut p = RoomParams::new(footprint, "", height);
        p.target = tgt;
        p.base = base;
        p.floor_material = roles.floor;
        p.ceiling_material = roles.ceiling;
        p.wall_material = roles.wall;
        lay_room(w, &p)
    });
    match out {
        Ok(r) => Outcome::made(format!(
            "{} of {}, {} high",
            if r.created { "New room" } else { "Room" },
            plural(r.cells, "sector", "sectors"),
            clicks(height)
        )),
        Err(e) => Outcome::refusal(e.describe()),
    }
}

/// Clicks as words: "2 clicks", "1.5 clicks".
pub(crate) fn clicks(units: i32) -> String {
    let c = units as f32 / psxed_project::grid::CLICK_UNITS as f32;
    if (c - c.round()).abs() < 1e-3 {
        format!("{} clicks", c as i32)
    } else {
        format!("{c:.2} clicks")
    }
}

fn corridor(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    if geo.path.len() < 2 {
        return Outcome::wait("Click the next waypoint, Enter finishes");
    }
    let opts = &o.corridor;
    let waypoints: Vec<Waypoint> = geo
        .path
        .iter()
        .map(|&(cell, floor)| match floor {
            Some(f) => Waypoint::at_height(cell, f),
            None => Waypoint::at(cell),
        })
        .collect();
    let width = geo.value.map_or(opts.width, |v| v.max(1));
    let leg = if opts.stairs {
        LegShape::Stairs
    } else {
        LegShape::Ramp
    };
    let tgt = target(project, opts.into_this, geo.room, "Corridor");
    match &opts.style {
        StyleResolved::Plain => {
            let out = with_world(project, |w, roles| {
                let mut p = CorridorParams::new(tgt, waypoints, opts.headroom);
                p.width = width;
                p.base = geo.base;
                p.leg = leg;
                p.floor_material = roles.floor;
                p.ceiling_material = roles.ceiling;
                p.wall_material = roles.wall;
                lay_corridor(w, &p)
            });
            match out {
                Ok(r) => Outcome::made(format!(
                    "Corridor of {}, {} legs",
                    plural(r.cells, "sector", "sectors"),
                    r.legs.len()
                )),
                Err(e) => Outcome::refusal(e.describe()),
            }
        }
        StyleResolved::Style(style) => {
            let style = style.clone();
            let out = with_world(project, |w, roles| {
                lay_styled_corridor(
                    w,
                    &StyledCorridor {
                        target: tgt,
                        waypoints,
                        width,
                        base: geo.base,
                        leg,
                        style,
                        roles: *roles,
                    },
                )
            });
            match out {
                Ok(r) => Outcome::made(format!(
                    "Corridor in style, {} sectors, {}",
                    r.styled,
                    plural(r.piers, "pier", "piers")
                )),
                Err(e) => Outcome::refusal(e.describe()),
            }
        }
        StyleResolved::Bay(template) => {
            let roles = Roles::graybox(project);
            let bay = template.bound_to(project, roles);
            let out = with_world(project, |w, roles| {
                lay_bay_corridor(
                    w,
                    &BayCorridor {
                        target: tgt,
                        waypoints,
                        width,
                        base: geo.base,
                        bay,
                        roles: *roles,
                    },
                )
            });
            match out {
                Ok(r) => Outcome::made(format!(
                    "Corridor of {}, {} sectors left plain",
                    plural(r.bays, "bay", "bays"),
                    r.plain
                )),
                Err(e) => Outcome::refusal(e.describe()),
            }
        }
    }
}

fn opening(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    let Some(run) = geo.wall else {
        return Outcome::wait("Drag along a wall");
    };
    let opts = &o.opening;
    let top = geo.value.unwrap_or(opts.top);
    let params = opening_params(run, opts.window, opts.head, top, opts.sill);
    let out = with_world(project, |w, _| cut_opening_on_span(w, &params, run.span));
    match out {
        Ok(r) => Outcome::made(
            format!(
                "{} cut, {} high",
                if opts.window { "Window" } else { "Door" },
                clicks(top)
            ) + &if r.mirrored {
                ", and the room next door".to_string()
            } else {
                String::new()
            },
        ),
        Err(e) => Outcome::refusal(opening_words(&e, run, opts.head)),
    }
}

/// A refused opening in a designer's words, with what to change.
pub(crate) fn opening_words(e: &OpeningRefusal, run: WallRun, head: OpeningHead) -> String {
    // The rise of an arch over this run, grid units (as `arch_head` makes it).
    let width = (run.to - run.from) * psxed_project::grid::CLICK_UNITS;
    let rise = match head {
        OpeningHead::Rectangular => 0,
        OpeningHead::Pointed => width * 3 / 4,
        OpeningHead::Round => width / 2,
    };
    match e {
        OpeningRefusal::TooLow { least } if rise > 0 => format!(
            "This arch springs too low to walk under. Raise Lintel to {} or more, or make the \
             opening narrower",
            clicks((least + rise + 63) / 64 * 64)
        ),
        OpeningRefusal::NoHost => "An opening is cut between a floor and a ceiling, and one of \
             them is missing behind that wall. Add the floor or the ceiling there first"
            .to_string(),
        OpeningRefusal::TopAboveCeiling { max } => format!(
            "The top is higher than the ceiling there. Set Lintel to {} or less",
            clicks(*max)
        ),
        OpeningRefusal::TooLow { least } => format!(
            "A door must be at least {} tall. Raise Lintel",
            clicks(*least)
        ),
        OpeningRefusal::SillAboveTop => {
            "The sill must be lower than the lintel. Lower Sill or raise Lintel".to_string()
        }
        OpeningRefusal::BadArch => "An arch needs a run of two or more clicks along the wall \
             and a Lintel above its spring. Drag further along the wall, or pick Rectangular"
            .to_string(),
        OpeningRefusal::FineCells => "This wall is in a storey that keeps whole sectors, or in \
             cells too fine to cut through. Drag across the whole sector, or merge the cells \
             with the Cells tool first"
            .to_string(),
        OpeningRefusal::AlreadyOpen => {
            "That stretch is already open. Drag along a part of the wall that is still closed"
                .to_string()
        }
        other => other.describe(),
    }
}

fn opening_params(
    run: WallRun,
    window: bool,
    head: OpeningHead,
    top: i32,
    sill: i32,
) -> OpeningParams {
    let clicks = run.to - run.from;
    OpeningParams {
        profile: match head {
            OpeningHead::Rectangular => OpeningProfile::Rectangular,
            OpeningHead::Pointed => arch_head(ArchShape::Pointed, clicks, top),
            OpeningHead::Round => arch_head(ArchShape::Round, clicks, top),
        },
        room: run.room,
        cell: run.cell,
        side: run.side,
        from: run.from,
        to: run.to,
        kind: if window {
            OpeningKind::Window { sill }
        } else {
            OpeningKind::Door
        },
        top,
        material: None,
    }
}

fn arcade(project: &mut ProjectDocument, kind: BuildKind, o: &Options, geo: &Geo) -> Outcome {
    let opts = &o.arcade;
    // The line runs along the dominant axis, from the centre of the first
    // sector to the centre of the last.
    let (a, b) = (geo.a, geo.b);
    let at = |c: [i32; 2]| {
        [
            c[0] * SECTOR_UNITS + SECTOR_UNITS / 2,
            c[1] * SECTOR_UNITS + SECTOR_UNITS / 2,
        ]
    };
    let (from, to) = if (b[0] - a[0]).abs() >= (b[1] - a[1]).abs() {
        let z = at(a)[1];
        ([at(a)[0], z], [at(b)[0], z])
    } else {
        let x = at(a)[0];
        ([x, at(a)[1]], [x, at(b)[1]])
    };
    if from == to {
        return Outcome::wait("Drag a line along the floor");
    }
    let bays = geo.value.map_or(opts.bays, |v| v.clamp(1, 32));
    let room = geo.room;
    let base = geo.base;
    let out = if kind == BuildKind::Arcade {
        let mut p = ArcadeParams::line(room, from, to, base, bays);
        p.span = (opts.span > 0).then_some(opts.span);
        p.pier = opts.pier;
        p.spring = opts.spring;
        p.rise = (opts.rise > 0).then_some(opts.rise);
        p.profile = match opts.profile {
            ArcProfile::Round => ArchProfile::Round,
            ArcProfile::Pointed => ArchProfile::Pointed,
            ArcProfile::Segmental => ArchProfile::Segmental,
            ArcProfile::Flat => ArchProfile::Flat,
        };
        p.perch = opts.perch;
        with_world(project, |w, _| build_arcade(w, &p)).map_err(|e| e.describe())
    } else {
        let c = Colonnade {
            room,
            layout: Layout::Line { from, to },
            base,
            bays,
            column: Default::default(),
        };
        with_world(project, |w, _| build_colonnade(w, &c)).map_err(|e| e.describe())
    };
    match out {
        Ok(r) => Outcome::made(format!(
            "{} of {}",
            if kind == BuildKind::Arcade {
                "Arcade"
            } else {
                "Colonnade"
            },
            plural(
                if kind == BuildKind::Arcade {
                    bays as usize
                } else {
                    r.centres.len()
                },
                if kind == BuildKind::Arcade {
                    "bay"
                } else {
                    "column"
                },
                if kind == BuildKind::Arcade {
                    "bays"
                } else {
                    "columns"
                },
            )
        )),
        Err(e) => Outcome::refusal(e),
    }
}

fn bridge(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    if geo.ends.len() < 2 {
        return Outcome::wait("Click the far end of the deck");
    }
    let opts = &o.bridge;
    let end = |(cell, y): ([i32; 2], i32)| {
        [
            cell[0] * SECTOR_UNITS + SECTOR_UNITS / 2,
            y,
            cell[1] * SECTOR_UNITS + SECTOR_UNITS / 2,
        ]
    };
    let width = geo.value.map_or(opts.width, |v| v.max(256));
    let mut p = BridgeParams::deck(
        RoomTarget::New(name_of(project, "Bridge")),
        end(geo.ends[0]),
        end(geo.ends[1]),
        width,
        opts.thickness,
    );
    p.parapet = (opts.parapet > 0).then_some(opts.parapet);
    p.pier_spacing = (opts.pier_spacing > 0).then_some(opts.pier_spacing);
    match with_world(project, |w, _| build_bridge(w, &p)) {
        Ok(r) => Outcome::made(format!(
            "Bridge {} long, {} piers",
            clicks(r.length),
            r.piers.len()
        )),
        Err(BridgeRefusal::PierOutOfRange { needed }) => {
            let column = psxed_project::grid::ColumnSpec::default();
            let least = column.plinth + column.capital + 128;
            Outcome::refusal(if needed < least {
                format!(
                    "A pier does not fit: the deck is {} above the ground there and a pier needs \
                     {}. Set Piers every to 0, or click ends on higher floors",
                    clicks(needed.max(0)),
                    clicks(least)
                )
            } else {
                format!(
                    "A pier would be {} tall, more than a column can be. Set Piers every to 0, \
                     or click lower ends",
                    clicks(needed)
                )
            })
        }
        Err(e) => Outcome::refusal(e.describe()),
    }
}

fn building(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    let opts = &o.building;
    let rect = geo.rect();
    let tgt = RoomTarget::New(name_of(project, "Building"));
    let storeys = geo.value.map_or(opts.storeys, |v| v.clamp(1, 4));
    let out = with_world(project, |w, roles| {
        let mut p = BuildingParams::new(tgt, Footprint::Rect(rect));
        p.base = geo.base;
        p.storeys = storeys;
        p.storey_height = opts.storey_height;
        p.door_sides = if opts.door {
            vec![WallEdge::South]
        } else {
            Vec::new()
        };
        p.window_every = opts.window_every;
        p.window_arch = match opts.window_head {
            OpeningHead::Rectangular => None,
            OpeningHead::Pointed => Some(ArchShape::Pointed),
            OpeningHead::Round => Some(ArchShape::Round),
        };
        p.stair = opts.stair && storeys > 1;
        p.roof_parapet = opts.parapet.then_some(768);
        p.seed = opts.seed;
        p.floor_material = roles.floor;
        p.ceiling_material = roles.ceiling;
        p.wall_material = roles.wall;
        build_building(w, &p)
    });
    match out {
        Ok(r) => Outcome::made(format!(
            "Building of {}, {} windows",
            plural(storeys as usize, "storey", "storeys"),
            r.windows
        )),
        Err(e) => Outcome::refusal(e.describe()),
    }
}

fn terrain(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    let opts = &o.terrain;
    let cells: BTreeSet<[i32; 2]> = geo.rect().cells().collect();
    let room = geo.room;
    let out = with_world(project, |w, _| {
        let mut p = TerrainParams::new(room, cells, opts.seed);
        p.amplitude_clicks = geo.value.map_or(opts.amplitude, |v| (v / 256).max(0));
        p.octaves = opts.octaves;
        p.wavelength = opts.wavelength;
        p.slope = [opts.slope_x, opts.slope_z];
        p.keep_walkable = opts.keep_walkable;
        p.edge = if opts.blend > 0 {
            Edge::Blend(opts.blend)
        } else {
            Edge::Cliff
        };
        // The patch replaces the ground, so sectors that Sculpt or Cells
        // divided are joined back first, on a copy the refusal leaves alone.
        let mut work = w.clone();
        let joined = work
            .rooms
            .get_mut(room)
            .map_or(0, |r| join_finer_cells(r, &p.cells));
        let report = lay_terrain(&mut work, &p)?;
        *w = work;
        Ok::<_, TerrainRefusal>((report, joined))
    });
    match out {
        Ok((r, joined)) => Outcome::made(format!(
            "Terrain over {}, steepest {} per sector{}",
            plural(r.cells, "sector", "sectors"),
            r.steepest,
            if joined > 0 {
                format!(
                    ", {} joined back from finer cells",
                    plural(joined, "sector", "sectors")
                )
            } else {
                String::new()
            }
        )),
        Err(TerrainRefusal::FineCells { cell }) => Outcome::refusal(format!(
            "Sector ({}, {}) is divided into finer cells that carry a wall, a door or an opening: leave it out of the patch",
            cell[0], cell[1]
        )),
        Err(e) => Outcome::refusal(e.describe()),
    }
}

/// Join the finer cells of each sector of `cells` back into one sector, so a
/// terrain patch can replace its ground: the floor and the ceiling keep the
/// heights the sector's four corners had, and the relief between them goes
/// (the patch writes its own). A sector whose finer cells carry walls,
/// storeys or edge settings that do not join (a door, an opening) is left as
/// it is, for the patch to refuse. Returns the sectors joined.
fn join_finer_cells(room: &mut psxed_project::grid::GridRoom, cells: &BTreeSet<[i32; 2]>) -> usize {
    use psxed_project::grid::leaf::LeafKey;
    let mut joined = 0;
    for &cell in cells {
        let parent = LeafKey::sector(cell);
        if room.leaf(parent).is_some() || room.leaf_at(parent.min_click()).is_none() {
            continue;
        }
        // On a copy: a join that stops half way changes nothing.
        let mut work = room.clone();
        if join_children(&mut work, parent) {
            *room = work;
            joined += 1;
        }
    }
    if joined > 0 {
        psxed_project::grid::tree::normalize(room);
    }
    joined
}

/// Join the four children of `parent` into it, joining theirs first, keeping
/// only the heights of the outer corners. False when a cell is missing or
/// carries what a join would lose.
fn join_children(
    room: &mut psxed_project::grid::GridRoom,
    parent: psxed_project::grid::leaf::LeafKey,
) -> bool {
    use psxed_project::grid::tree::edge_overrides;
    let Some(children) = parent.children() else {
        return false;
    };
    for child in children {
        if room.leaf(child).is_none() && !join_children(room, child) {
            return false;
        }
    }
    let plain = children.iter().all(|k| {
        room.leaf(*k)
            .is_some_and(|s| s.is_single_span() && s.wall_count() == 0)
    });
    if !plain || !edge_overrides::can_join(room, parent) {
        return false;
    }
    // Children come north-west, north-east, south-west, south-east; a
    // surface's heights go NW, NE, SE, SW.
    let Some(mut sector) = room.leaf(children[0]).cloned() else {
        return false;
    };
    for (corner, child) in [(1, children[1]), (2, children[3]), (3, children[2])] {
        let Some(from) = room.leaf(child) else {
            return false;
        };
        if let (Some(to), Some(f)) = (sector.ground_floor_mut(), from.ground_floor()) {
            to.heights[corner] = f.heights[corner];
        }
        if let (Some(to), Some(c)) = (sector.ground_ceiling_mut(), from.ground_ceiling()) {
            to.heights[corner] = c.heights[corner];
        }
    }
    if let Some(floor) = sector.ground_floor_mut() {
        floor.heights_b = None;
    }
    if let Some(ceiling) = sector.ground_ceiling_mut() {
        ceiling.heights_b = None;
    }
    for child in children {
        room.remove_leaf(child);
    }
    if room.insert_leaf(parent, sector).is_err() {
        return false;
    }
    edge_overrides::join(room, parent);
    true
}

fn ruin(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    let opts = &o.ruin;
    let room = geo.room;
    let cells: BTreeSet<[i32; 2]> = if geo.whole_room {
        project
            .active_scene()
            .world
            .grid()
            .and_then(|w| w.rooms.get(room))
            .map(|r| {
                r.leaves()
                    .flat_map(|(k, _)| {
                        let n = k.edge_clicks();
                        let s = psxed_project::grid::leaf::CLICKS_PER_SECTOR;
                        let (x0, z0) = (k.x.div_euclid(s), k.z.div_euclid(s));
                        let (x1, z1) = ((k.x + n - 1).div_euclid(s), (k.z + n - 1).div_euclid(s));
                        (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| [x, z]))
                    })
                    .collect()
            })
            .unwrap_or_default()
    } else {
        geo.rect().cells().collect()
    };
    let intensity = geo
        .value
        .map_or(opts.intensity, |v| (v / 256).clamp(0, 100) as u32);
    let out = with_world(project, |w, _| {
        let mut p = RuinParams::new(room, cells, opts.seed, intensity);
        p.keep = opts.keep.clone();
        p.crumble = opts.crumble;
        p.sink = opts.sink;
        p.floor_bays = opts.floor_bays;
        p.roof_bays = opts.roof_bays;
        p.breaches = opts.breaches;
        p.fallen_arches = opts.fallen_arches;
        p.rubble = opts.rubble;
        ruin_region(w, &p)
    });
    match out {
        Ok(r) => Outcome::made(format!(
            "Ruin at {intensity}: {} sunk, {} floor bays, {} roof bays, {} breaches",
            r.sunk, r.floor_bays, r.roof_bays, r.breaches
        )),
        Err(e) => Outcome::refusal(e.describe()),
    }
}

/// The material of a door's slab. A box without a drawable material is
/// dropped by the cook, which then refuses the door that names it, so the
/// slab always takes one a room can use: the metal accent when the project
/// has it, else the wall or floor of the graybox set, else a material the
/// world's own floors already use (the first one found).
fn door_material(project: &ProjectDocument) -> Option<psxed_project::ResourceId> {
    let roles = Roles::graybox(project);
    roles.accent.or(roles.wall).or(roles.floor).or_else(|| {
        let world = project.active_scene().world.grid()?;
        world.rooms.iter().find_map(|room| {
            room.leaves().find_map(|(_, sector)| {
                sector
                    .spans()
                    .iter()
                    .find_map(|span| span.floor.as_ref().and_then(|f| f.tri_a.material))
            })
        })
    })
}

/// The door's own name: "Door 1", "Door 2", the first free one.
pub(crate) fn free_name(project: &ProjectDocument, stem: &str) -> String {
    let scene = project.active_scene();
    let mut n = 1;
    loop {
        let name = format!("{stem} {n}");
        if scene.nodes().iter().all(|node| node.name != name) {
            return name;
        }
        n += 1;
    }
}

fn door(project: &mut ProjectDocument, o: &Options, geo: &Geo) -> Outcome {
    let Some(run) = geo.wall else {
        return Outcome::wait("Drag along a wall");
    };
    let opts: &DoorOpts = &o.door;
    if run.span > 0 {
        // The SDK's doorway_with_door cuts the ground storey only (see NOTES,
        // "needs SDK"): refuse in words instead of cutting the wrong floor.
        return Outcome::refusal(
            "A sliding door can only be placed on the ground floor for now. On this floor, cut \
             the doorway with the Opening tool"
                .to_string(),
        );
    }
    let top = geo.value.unwrap_or(opts.height);
    let opening = opening_params(run, false, opts.head, top, 0);
    let name = free_name(project, "Door");
    let (lock, refusal) = match opts.lock {
        Lock::Open => (psxed_project::DoorLock::Unlocked, String::new()),
        Lock::Locked => (psxed_project::DoorLock::Locked, opts.refusal.clone()),
        Lock::OneWay(side) => (
            psxed_project::DoorLock::OneWay { refuse_from: side },
            opts.refusal.clone(),
        ),
    };
    let params = DoorwayDoor {
        opening,
        name: name.clone(),
        material: door_material(project),
        direction: opts.direction,
        ticks: opts.ticks,
        lock,
        refusal,
        persistent: opts.persistent,
        lever: None,
    };
    let scene = project.active_scene_mut();
    let Some(mut world) = scene.world.grid().cloned() else {
        return Outcome::refusal("This scene has no grid world".to_string());
    };
    let result = doorway_with_door(&mut world, scene, &params);
    match result {
        Ok(out) => {
            *scene
                .world
                .grid_mut()
                .expect("the world was there a line ago") = world;
            // The distance the slab slides is the one the options ask for.
            if let Some(node) = scene.node_mut(out.door) {
                if let NodeKind::Logic {
                    kind: psxed_project::LogicNodeKind::Door { slide: Some(s), .. },
                    ..
                } = &mut node.kind
                {
                    if opts.distance > 0 {
                        s.distance = opts.distance.clamp(1, i32::from(u16::MAX)) as u16;
                    }
                }
            }
            Outcome::made(format!("{name}: doorway cut and a sliding door placed"))
        }
        Err(e) => Outcome::refusal(opening_words(&e, run, opts.head)),
    }
}

/// A lever or a checkpoint standing in a sector. The lever is made unbound;
/// the tool binds it to a door with the next click.
fn place_object(project: &mut ProjectDocument, kind: BuildKind, o: &Options, geo: &Geo) -> Outcome {
    let Some(cell) = geo.spot else {
        return Outcome::wait("Click a floor");
    };
    let Some(world) = project.active_scene().world.grid() else {
        return Outcome::refusal("This scene has no grid world".to_string());
    };
    let scale = world.scale;
    let y = world.rooms.get(geo.room).map_or(0, |r| r.y_offset) + geo.base;
    let ed = |g: i32| scale.to_editor(g) as f32;
    let at = [
        ed(cell[0] * SECTOR_UNITS + SECTOR_UNITS / 2),
        ed(y),
        ed(cell[1] * SECTOR_UNITS + SECTOR_UNITS / 2),
    ];
    let name = free_name(
        project,
        if kind == BuildKind::Lever {
            "Lever"
        } else {
            "Checkpoint"
        },
    );
    let (component, prompt, radius) = if kind == BuildKind::Lever {
        (
            InteractableKind::Switch {
                target: String::new(),
                behavior: o.lever.behavior,
                unlocks: o.lever.unlocks,
                persistent: o.lever.persistent,
                handle: None,
                handle_slide: None,
            },
            "PULL".to_string(),
            640,
        )
    } else {
        (
            InteractableKind::Checkpoint {
                checkpoint_id: name.clone(),
                title: "SYNC RELAY".to_string(),
                body: "Relay synchronized.".to_string(),
            },
            "SYNCHRONIZE".to_string(),
            640,
        )
    };
    let scene = project.active_scene_mut();
    let id = scene.add_node(NodeId::ROOT, &name, NodeKind::Entity);
    if let Some(n) = scene.node_mut(id) {
        n.transform.translation = at;
    }
    scene.add_node(
        id,
        "Interactable",
        NodeKind::Interactable {
            kind: component,
            prompt,
            radius,
            enabled: true,
        },
    );
    Outcome::made(if kind == BuildKind::Lever {
        format!("{name} placed: click the door it operates")
    } else {
        format!("{name} placed")
    })
}

/// The door (a Logic Door node) the click on `cell` is on, by name: its own
/// sector or the one beside it. The lever tool binds with it.
pub(crate) fn nearest_door(project: &ProjectDocument, cell: [i32; 2]) -> Option<(NodeId, String)> {
    let world = project.active_scene().world.grid()?;
    let scene = project.active_scene();
    let per_sector = world.scale.to_editor(SECTOR_UNITS).max(1) as f32;
    let mut best: Option<(f32, NodeId, String)> = None;
    for node in scene.nodes() {
        let NodeKind::Logic {
            kind: psxed_project::LogicNodeKind::Door { box_prop, .. },
            ..
        } = &node.kind
        else {
            continue;
        };
        // A door stands where its slab does.
        let slab = scene
            .nodes()
            .iter()
            .find(|n| &n.name == box_prop)
            .map_or(node.transform.translation, |n| n.transform.translation);
        let d = ((slab[0] / per_sector - (cell[0] as f32 + 0.5)).powi(2)
            + (slab[2] / per_sector - (cell[1] as f32 + 0.5)).powi(2))
        .sqrt();
        if d <= 1.0 && best.as_ref().is_none_or(|b| d < b.0) {
            best = Some((d, node.id, node.name.clone()));
        }
    }
    best.map(|(_, id, name)| (id, name))
}

/// Point the lever `lever` (the entity node) at the door called `door`.
pub(crate) fn bind_lever(project: &mut ProjectDocument, lever: NodeId, door: &str, o: &Options) {
    let scene = project.active_scene_mut();
    let kids: Vec<NodeId> = scene
        .node(lever)
        .map_or_else(Vec::new, |n| n.children.clone());
    for id in kids {
        if let Some(node) = scene.node_mut(id) {
            if let NodeKind::Interactable {
                kind:
                    InteractableKind::Switch {
                        target,
                        behavior,
                        unlocks,
                        persistent,
                        ..
                    },
                ..
            } = &mut node.kind
            {
                *target = door.to_string();
                *behavior = o.lever.behavior;
                *unlocks = o.lever.unlocks;
                *persistent = o.lever.persistent;
            }
        }
    }
}

#[allow(dead_code)]
const _: SwitchBehavior = SwitchBehavior::Toggle;
