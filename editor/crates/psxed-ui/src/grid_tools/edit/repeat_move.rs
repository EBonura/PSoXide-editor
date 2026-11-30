//! Repeating the last action, offsetting the selection by a typed amount,
//! and the Move mode.
//!
//! Repeat is `R` (free in the grid keys; `.` frames, Tab toggles verb modes,
//! Cmd+D duplicates). It runs the last Edit action again on whatever is
//! selected now, with the same amount.
//!
//! Move is a command (M): once given, the next drag over the plan or the
//! floor carries the selection in whole sectors with everything that stands
//! on it, through the SDK's move. Without it a drag only raises or lowers.

use super::spec::{self, Kind};
use super::*;

use std::collections::BTreeSet;

use psxed_project::grid::edit::move_cells::{move_cells as sdk_move, MoveOutcome, MoveParams};
use psxed_project::grid::edit::{CellRect, FaceTarget, SurfaceKind};

/// The last action: its kind and amount.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::grid_tools) struct Repeat {
    kind: Kind,
    amount: i32,
}

impl Repeat {
    /// What a finished gesture leaves to repeat; corner gestures name one
    /// corner of one face, which a new selection does not have.
    pub fn of(kind: Kind, amount: i32) -> Option<Self> {
        match kind {
            Kind::Lift(_) | Kind::TiltCorner(_) => None,
            kind => Some(Self { kind, amount }),
        }
    }
}

/// `R`: do the last action again on the selection.
pub(super) fn repeat(ws: &mut EditorWorkspace) {
    let Some(last) = ws.grid.edit.last else {
        ws.status = "Nothing to repeat yet: do an Edit action first".to_string();
        return;
    };
    apply_to_selection(ws, last.kind, last.amount, "Repeated");
}

/// A typed number then Enter: raise or lower the selection by `units`.
pub(super) fn offset_selection(ws: &mut EditorWorkspace, units: i32) {
    let kind = if ws.project.active_scene().world.grid().is_some_and(|w| {
        ws.grid
            .selection
            .faces(w)
            .iter()
            .any(|f| WallHandleOf::is_wall(f) && !has_surface(ws, w))
    }) {
        Kind::Slide
    } else {
        Kind::Translate
    };
    apply_to_selection(ws, kind, units, "Offset");
    if ws.grid.edit.last.is_none() || units != 0 {
        ws.grid.edit.last = Repeat::of(kind, units);
    }
}

struct WallHandleOf;

impl WallHandleOf {
    fn is_wall(face: &FaceRef) -> bool {
        super::wall_handle::WallHandle::of(*face).is_some()
    }
}

fn has_surface(ws: &EditorWorkspace, world: &psxed_project::grid::GridWorld) -> bool {
    ws.grid
        .selection
        .faces(world)
        .iter()
        .any(|f| matches!(f.target, FaceTarget::Surface { .. }))
}

fn apply_to_selection(ws: &mut EditorWorkspace, kind: Kind, amount: i32, verb: &str) {
    let spec = match spec::from_selection(ws, kind) {
        Ok(spec) => spec,
        Err(reason) => {
            ws.status = reason;
            return;
        }
    };
    let before = ws.project.clone();
    let weld = ws.grid.link;
    let Some(world) = ws.project.active_scene_mut().world.grid_mut() else {
        return;
    };
    let built = match spec::build(world, &spec, weld) {
        Ok(built) => built,
        Err(reason) => {
            ws.project = before;
            ws.status = reason;
            return;
        }
    };
    let out = built.plan.apply(world, amount);
    if let Some(reason) = out.refused {
        ws.project = before;
        ws.status = reason;
        return;
    }
    if !out.changed {
        ws.project = before;
        ws.status = format!("{verb}: nothing changed");
        return;
    }
    ws.history.record(before);
    ws.grid_changed();
    ws.status = match out.text {
        Some(text) => format!("{verb}: {text}"),
        None => format!("{verb}: {}", amount::done_text(&built.label, amount)),
    };
}

// ---- Move ----

/// A Move drag in flight.
#[derive(Clone, Debug)]
pub(in crate::grid_tools) struct MoveDrag {
    /// The document at the press.
    pub before: Box<ProjectDocument>,
    faces: Vec<FaceRef>,
    /// Where the pointer first met the floor, editor units `[x, z]`.
    anchor: [f32; 2],
    /// The height of the plane the pointer travels on, editor units.
    plane_y: f32,
    /// The sectors moved now, `[x, z]`.
    delta: [i32; 2],
    recorded: bool,
}

/// The surface faces of the selection, with nothing but surfaces and the
/// walls placed on them.
fn movable(ws: &EditorWorkspace) -> Vec<FaceRef> {
    let Some(world) = ws.project.active_scene().world.grid() else {
        return Vec::new();
    };
    ws.grid.selection.faces(world)
}

/// Whether the selection holds something Move carries: a floor or a ceiling
/// (a lone wall has its slide arrow).
pub(super) fn can_move(ws: &EditorWorkspace) -> bool {
    movable(ws)
        .iter()
        .any(|f| matches!(f.target, FaceTarget::Surface { .. }))
}

const ARMED_HINT: &str =
    "Move: drag anywhere to carry the selection in whole sectors | Esc cancels";

/// The Move command (M, the options bar, the context menu): the next drag
/// carries the selection sideways. A drag is otherwise always a raise or a
/// lower, so moving never happens by accident.
pub(super) fn arm(ws: &mut EditorWorkspace) {
    if !can_move(ws) {
        ws.grid.edit.move_armed = false;
        ws.status = "Move: select a floor or a ceiling first".to_string();
        return;
    }
    ws.grid.edit.move_armed = true;
    ws.grid.edit.hint = ARMED_HINT.to_string();
    ws.status = ARMED_HINT.to_string();
}

/// Leave the Move command without moving.
pub(super) fn disarm(ws: &mut EditorWorkspace) {
    if std::mem::take(&mut ws.grid.edit.move_armed) {
        ws.grid.edit.hint.clear();
    }
}

/// The hint while Move waits for its drag.
pub(super) fn armed_hint(ws: &EditorWorkspace) -> Option<&'static str> {
    ws.grid.edit.move_armed.then_some(ARMED_HINT)
}

/// Where the pointer meets the plane the selection travels on, editor units
/// `[x, z]`.
fn point_on_plane(ws: &EditorWorkspace, ptr: &GridPointer, plane_y: f32) -> Option<[f32; 2]> {
    match ptr.view {
        GridView::Top(transform) => Some(transform.screen_to_world(ptr.pos)),
        GridView::Persp(rect) => ws
            .grid_ray(rect, ptr.pos)
            .and_then(|(o, d)| view::ray_plane_y(o, d, plane_y))
            .map(|p| [p[0], p[2]]),
    }
}

/// Start a Move when the command is armed: the press is the anchor, wherever
/// it lands.
pub(super) fn press_move(ws: &mut EditorWorkspace, press: &GridPointer) -> bool {
    if !ws.grid.edit.move_armed {
        return false;
    }
    if !can_move(ws) {
        disarm(ws);
        return false;
    }
    let Some((centre, half)) = ws.grid_selection_bounds() else {
        disarm(ws);
        return false;
    };
    let plane_y = centre[1] + half[1];
    let Some(anchor) = point_on_plane(ws, press, plane_y) else {
        ws.status = "Move: start the drag over the floor".to_string();
        return true;
    };
    let faces = movable(ws);
    ws.grid.edit.moving = Some(MoveDrag {
        before: Box::new(ws.project.clone()),
        faces,
        anchor,
        plane_y,
        delta: [0, 0],
        recorded: false,
    });
    ws.grid.gesture = Gesture::Edit;
    ws.grid.edit.hint = "Move: drag in whole sectors | Esc cancels".to_string();
    true
}

/// A drag step of a Move.
pub(super) fn drag_move(ws: &mut EditorWorkspace, ptr: &GridPointer) -> bool {
    let Some(mut drag) = ws.grid.edit.moving.take() else {
        return false;
    };
    let Some(world) = ws.project.active_scene().world.grid() else {
        ws.grid.edit.moving = Some(drag);
        return true;
    };
    let sector = world.scale.sector_editor_units() as f32;
    let at = point_on_plane(ws, ptr, drag.plane_y);
    if let Some(at) = at {
        let delta = [
            ((at[0] - drag.anchor[0]) / sector).round() as i32,
            ((at[1] - drag.anchor[1]) / sector).round() as i32,
        ];
        if delta != drag.delta {
            drag.delta = delta;
            let mut project = (*drag.before).clone();
            match move_cells(&mut project, &drag.faces, delta) {
                Ok(done) => {
                    ws.project = project;
                    if !drag.recorded && delta != [0, 0] {
                        ws.history.record((*drag.before).clone());
                        drag.recorded = true;
                    }
                    ws.grid_changed();
                    ws.status = format!(
                        "Move {:+}, {:+} sectors, carrying {} cells, {} objects",
                        delta[0], delta[1], done.leaves, done.nodes
                    );
                }
                Err(reason) => {
                    ws.project = (*drag.before).clone();
                    // The SDK's move offers an overwrite its other callers
                    // can ask for; the Edit tool has no such switch.
                    ws.status = reason.replace(" (hold Overwrite to replace it)", "");
                }
            }
        }
    }
    ws.grid.edit.moving = Some(drag);
    true
}

/// The end of a Move.
pub(super) fn release_move(ws: &mut EditorWorkspace) -> bool {
    let Some(drag) = ws.grid.edit.moving.take() else {
        return false;
    };
    // One drag per command.
    ws.grid.edit.move_armed = false;
    ws.grid.gesture = Gesture::Idle;
    ws.grid.edit.hint.clear();
    if drag.delta == [0, 0] || !drag.recorded {
        ws.project = *drag.before;
        ws.grid_changed();
        return true;
    }
    // The faces moved: the selection follows them.
    let faces: Vec<FaceRef> = drag
        .faces
        .iter()
        .filter_map(|f| moved_face(*f, drag.delta))
        .collect();
    ws.grid
        .selection
        .set(faces.into_iter().map(GridElement::Face));
    ws.after_grid_selection_changed();
    true
}

fn moved_face(face: FaceRef, delta: [i32; 2]) -> Option<FaceRef> {
    let cell = face.cell();
    let to = [cell[0] + delta[0], cell[1] + delta[1]];
    match face.target {
        FaceTarget::Surface {
            kind: SurfaceKind::Floor,
            span,
        } => Some(FaceRef::floor_in(face.room, to, span)),
        FaceTarget::Surface {
            kind: SurfaceKind::Ceiling,
            span,
        } => Some(FaceRef::ceiling_in(face.room, to, span)),
        FaceTarget::Wall { edge, index } => Some(FaceRef::wall(face.room, to, edge, index)),
        FaceTarget::Derived { .. } => None,
    }
}

/// Move the cells under `faces` by `delta` whole sectors, through the SDK's
/// move: every floor, ceiling and wall of those cells, the meshes and planes
/// anchored in them and the lights, objects and logic standing on them go
/// together. A collision is refused with its words and nothing changes.
pub(super) fn move_cells(
    project: &mut ProjectDocument,
    faces: &[FaceRef],
    delta: [i32; 2],
) -> Result<MoveOutcome, String> {
    let room = faces.first().ok_or("Nothing to move")?.room;
    let mut cells = BTreeSet::new();
    for face in faces.iter().filter(|f| f.room == room) {
        let (lo, hi) = face.leaf.sector_range();
        cells.extend(CellRect { min: lo, max: hi }.cells());
    }
    let params = MoveParams {
        room,
        cells,
        delta,
        dy_steps: 0,
        overwrite: false,
    };
    let scene = project.active_scene_mut();
    let mut world = scene
        .world
        .grid()
        .cloned()
        .ok_or_else(|| "No grid world".to_string())?;
    let outcome = sdk_move(&mut world, Some(scene), &params).map_err(|r| r.describe())?;
    if let Some(slot) = scene.world.grid_mut() {
        *slot = world;
    }
    Ok(outcome)
}
