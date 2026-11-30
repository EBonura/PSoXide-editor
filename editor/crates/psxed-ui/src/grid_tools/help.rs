//! The `?` help overlay: every grid tool key and gesture on one page.
//!
//! Toggled with `?` (or Help > Keys and gestures) and closed with `?`
//! or Escape. The text is written here once; the tool tooltips and the
//! status bar hints say the same things in fewer words.

use super::*;

/// One tool's keys and gestures, `(gesture, what it does)` rows.
type Rows = &'static [(&'static str, &'static str)];

const EDIT: Rows = &[
    ("Hover", "The hint bar names what a drag would do on what is under the pointer"),
    ("Drag a floor or ceiling", "Raise or lower it as one block (256 units, Alt for 64)"),
    ("Drag an edge, a corner", "Slope from the far edge; lift the corner"),
    ("Drag a wall, the arrow above a selected wall", "Push the room out or in a sector a step; slide the wall up or down"),
    ("Click", "Select the face, edge or corner under the pointer"),
    (
        "Click a cracked or two-material floor, Alt+click any floor",
        "Select one triangle of it; a drag then lifts that triangle alone and the surface becomes split-level",
    ),
    ("Click a banded wall", "Select one band of it"),
    ("Shift+click", "Extend to a range"),
    ("Ctrl/Cmd+click", "Toggle one element in the selection"),
    ("Double click", "The room's whole floor or ceiling, or the wall's whole run"),
    ("Shift+drag, or a drag from empty space", "Box select"),
    ("M, then drag", "Move the selection sideways in whole sectors with what stands on it"),
    ("Type a number, Enter", "Raise or lower the selection by exactly that many clicks"),
    ("R", "Repeat the last action on the selection"),
    ("L", "Weld or unweld: with Weld on, corners that share a position move together (off by default)"),
    ("PgUp / PgDn, ] / [", "Nudge the selection a click; Shift for a fine step"),
    ("Delete", "Delete the selected faces"),
    (
        "Shift+M",
        "Merge: join two neighbouring picked bands of a wall back into one (the first picked keeps its material), or the picked cells of a split sector",
    ),
    (
        "Subdivide cells (option row)",
        "Split the picked cells into four finer ones, as far as the Cells tool's Subdivide to says",
    ),
    ("Ctrl/Cmd+A", "Select everything in the room"),
    ("Ctrl/Cmd+C, Ctrl/Cmd+V", "Copy and paste the selected faces"),
    ("Right click", "A menu for what is under the pointer, with Play from here"),
];
const FLOOR: Rows = &[
    ("Drag", "Create a rectangle of floor; the room grows to fit"),
    ("Shift while dragging", "Set the height of the new surface"),
    ("Ctrl/Cmd+drag", "Delete floor under the rectangle"),
    ("Esc", "Cancel the drag"),
];
const WALL: Rows = &[
    (
        "Drag",
        "Place a run of walls along an edge, filling the gap",
    ),
    ("R", "Turn the direction: auto, N, E, S, W, two diagonals"),
    ("Ctrl/Cmd+drag", "Remove walls"),
];
const PLANE: Rows = &[
    (
        "Click a surface",
        "Put a plane on it, facing out, snapped (a click is one sector)",
    ),
    ("Drag", "Size the new plane from the press point"),
    (
        "Click a plane",
        "Select it (Select works too); Shift extends, Ctrl toggles",
    ),
    (
        "Corner, edge handles",
        "Stretch; the opposite edges stay put",
    ),
    (
        "Green ring knob",
        "Turn about the vertical axis (15 degree steps)",
    ),
    ("Blue arrow tip", "Tilt the front up and down"),
    (
        "Drag the body",
        "Slide in the plane; Shift moves it up and down",
    ),
    ("Alt, Shift+Alt", "Fine snap (64 units), free movement"),
    ("R", "Quarter turn"),
    ("PgUp / PgDn, ] / [", "Nudge up or down a click"),
    (
        "Del, Ctrl/Cmd+C, V",
        "Delete, copy, paste (R turns, H flips the ghost)",
    ),
    (
        "Inspector",
        "Position, size, angles, material, texture, sides, collision",
    ),
];
const MESH: Rows = &[
    (
        "Meshes palette (right dock)",
        "Pick an asset, or make one: + Arch, + Column, + Rubble, or Import OBJ (a path, one OBJ unit is one sector). Its recipe is edited below the list and every copy follows",
    ),
    (
        "Click a floor",
        "Place the chosen mesh standing on the floor under the pointer (256 lattice, Alt 64, Shift+Alt free) at the heading shown in the option row",
    ),
    (
        "Click a mesh, drag",
        "Select it (the Inspector shows its numbers) and move it; it follows the floor",
    ),
    (
        "R, [ and ]",
        "Turn the selected mesh a quarter or 15 degrees, or the heading of the next one when none is selected",
    ),
    ("- and =", "Scale the selected mesh down or up by an eighth (Q8 steps of 32; the Inspector has the exact numbers)"),
    ("Delete", "Remove the selected mesh"),
    (
        "Arch (the + Arch recipe)",
        "Profile, span, rise, spring, thickness, depth, segments; the crown carries a hook socket so the player can perch under it. Piers block, the crown is a surface to stand on",
    ),
    (
        "Shift+N",
        "The Mesh tool's key: N alone is the Plane tool",
    ),
];
const PAINT: Rows = &[
    (
        "Hover",
        "The face under the pointer shows the paint as it will look; nothing is written until you click",
    ),
    ("Click, drag", "Apply the palette material to faces"),
    ("R, Shift+R", "Turn the paint a quarter clockwise, counter-clockwise"),
    ("M, Shift+M", "Mirror the paint horizontally, vertically (Paint)"),
    (
        "[ and ]",
        "Lay the paint 0.25x, 0.5x, 1x, 2x or 4x (1x: one 64x64 texture per sector in a new world; 2x twice as big). The options bar has a button for each",
    ),
    (
        "Ctrl/Cmd+click",
        "Sample a face's material into the palette",
    ),
];
const BANDS: Rows = &[
    (
        "Hover a wall",
        "A rule previews where a click would cut; its kind shows in the status bar",
    ),
    (
        "Click",
        "Cut the wall run at the rule (this run, or the whole room: Scope in the option row)",
    ),
    (
        "Drag a line",
        "Move it between its neighbours (Alt for the fine step); Esc puts it back",
    ),
    (
        "Click a line, Delete",
        "Remove it; the bands around it join",
    ),
    (
        "Click a line, Shift+M",
        "Merge: the same as Delete, also the Merge bands button in the option row. The lower band keeps its material, and the cut goes from the whole run (or room, as Scope says)",
    ),
    (
        "Shift+click",
        "Pick the band under the pointer, then click a material in the palette",
    ),
    (
        "Paint (P)",
        "Painting a banded wall paints the band under the pointer, on that one wall segment only",
    ),
    ("Inspector", "Lines, bands, materials and tiling per band"),
];
const EXTRUDE: Rows = &[
    (
        "Press a floor, ceiling or wall piece, drag",
        "It is picked and moves in the same press; there is nothing to set first. Floors and ceilings go up or down, a wall piece along its normal. A press on something already picked drags the whole pick; a press elsewhere replaces it",
    ),
    (
        "Click",
        "Only picks. Shift adds more of the same kind; mixing floors, ceilings and walls is refused",
    ),
    (
        "Shift-drag, or drag from empty space (box)",
        "Draws a rectangle on the screen and lights up what it will pick; release picks it. A box picks ONE kind, the kind of the face under where it starts (floors when it starts on nothing), and never a face the camera does not draw. Then press a picked piece and drag, or press Out and In, to move them all. Esc drops the box",
    ),
    (
        "Shift+Alt-drag (add to the pick)",
        "Adds the box to what is picked. A box of another kind is refused: pick only floors, only ceilings or only walls. The plan sweeps a rectangle of sectors with a plain drag, Shift adds",
    ),
    (
        "Wall: drag along the normal",
        "Out opens an alcove or corridor (a niche for a band), in makes a column or fills; works on every wall; a box over a wall picks many; Esc cancels",
    ),
    (
        "Wall: Out, In, = and -",
        "Push the picked pieces a step, any wall; refused, with the reason in the options bar, where another room is in the way",
    ),
    (
        "Cut corners (Extrude option row, floors)",
        "Crack the outer triangle of the region's convex corners down by the last raise (a click if none): a plateau with 45 degree corners, one undo step",
    ),
    (
        "Drag up or down",
        "Up raises, down lowers (256 units a step, Alt for 64); the sides appear live, release commits",
    ),
    ("Tab", "Switch Offset (keep the shape) and Level (flatten to the height under the pointer)"),
    ("Follow ceiling", "Ceilings move with the floors; off holds a floor a click under its ceiling"),
    ("Esc", "Cancel the drag exactly; again to forget the region"),
    ("Amount, Apply", "A typed amount in clicks, applied as one undo step"),
];
const RAMP: Rows = &[
    (
        "Pick a region",
        "Drag a rectangle, paint with the brush, click a path or the corners of a lasso (option row)",
    ),
    (
        "Brush, Path, Lasso",
        "Paint sectors with a disc, click waypoints and press Enter, or click the corners of a shape and press Enter (the sectors whose centres lie inside it; Shift snaps a segment to 45 degrees, Esc drops the shape): [ and ] change the radius or width",
    ),
    (
        "Hover the region",
        "The side nearest the pointer lights up: that side (A) keeps its height",
    ),
    (
        "Press near it, drag up or down",
        "The opposite side (B) rises or falls; every sector between slopes evenly, rounded to 64 units",
    ),
    ("R", "Turn the kept side a quarter turn and hold it"),
    (
        "Tab, Walkable",
        "Hold the rise to the steepest slope the character motor stands on",
    ),
    (
        "Green, orange",
        "Sectors a body can stand on, sectors too steep for it (the readout says which)",
    ),
];
const STAIRS: Rows = &[
    (
        "Drag a rectangle",
        "Where the stairs go: the side nearest the pointer is the bottom, the treads run from there across the rectangle's depth, a sector each, and its breadth is the width",
    ),
    (
        "Press on it, drag up or down",
        "The total height; the bar shows the steps, the riser and whether it can be walked, the ghost numbers the steps",
    ),
    ("R", "Turn the bottom side a quarter turn and hold it"),
    (
        "Path (option row)",
        "A winding flight: click the waypoints, Enter finishes the path, then press on it and drag; each sector is a tread, a turn is a landing",
    ),
    ("[ and ]", "Width of a Path flight in sectors"),
    (
        "Riser (option row)",
        "1 click, Max (what the character steps up) or a typed riser; steps follow from the rise",
    ),
    (
        "Tab, Ramp",
        "Slope every tread instead of stepping. A flight too steep for treads is refused, the bar says why, and Make it a ramp (Tab) lays it as a ramp in place",
    ),
];
const BREAK: Rows = &[
    (
        "Pick a region, press on it, drag up",
        "The intensity, 0 to 100: lips crumble, plateau edges bite, floor tiles tilt and crack, the walls appear live. Release commits as one undo step",
    ),
    (
        "Tab",
        "Cycle what is broken: walls and floor, walls, floor, ceiling, all",
    ),
    (
        "Shift+X",
        "Re-roll: the next seed, live while dragging; the seed shows in the option row and can be typed. The same seed always gives the same result",
    ),
    ("Enter", "Commit where the drag is"),
    ("Esc", "Put the document back exactly"),
    (
        "Option row",
        "Targets, Keep walkable (refuses changes that cut a route, make a step too tall, a floor too steep or headroom too low), Fine or Click steps, amplitude, Mix materials, Gaps, seed, a typed intensity",
    ),
    (
        "Alt+W",
        "Keeps working while you drag: the status line counts what the walkability mask refused",
    ),
];
const SCULPT: Rows = &[
    (
        "Press and drag on the ground",
        "A brush (the ring follows the pointer on the surface, in the Top and the 3D view) reshapes the ground live; one undo step per stroke, Esc puts it back. It moves the shared corners, so neighbouring cells stay welded and the walls follow",
    ),
    (
        "Raise/Lower, Smooth, Flatten",
        "Raise adds under the brush and Shift digs; Smooth blends toward the neighbours; Flatten levels to the height the stroke started at. Tab cycles the modes",
    ),
    (
        "Ramp, Dunes",
        "Ramp: drag from A to B for a straight slope between the two heights, plus the rise in the option row (Shift lowers it). Dunes: drag across the ground; the ripples run perpendicular to the drag, with the wavelength and height in the option row",
    ),
    (
        "[ and ]",
        "The brush radius, a click (quarter sector) at a time",
    ),
    (
        "Detail",
        "Sector, 1/2 or 1/4 sets how fine the cells under the brush become; Auto divides only where the new ground needs it. A column of storeys always stays a whole sector (the status line counts them)",
    ),
    (
        "Option row",
        "Mode, radius, strength, falloff, detail, Floor or Ceiling, and the room's face count with this stroke's change: orange from 85 percent of the room cap, red at it",
    ),
    (
        "Walkability",
        "While the tool is active the walkability overlay is on: orange floors are too steep to stand on, red edges are steps the body cannot climb",
    ),
];
const SPIRAL: Rows = &[
    (
        "Click the corners, Enter",
        "Click the corners of a ring of sectors; Enter closes it (the last corner joins the first)",
    ),
    (
        "Press on it, drag up or down",
        "The climb of one storey. A straight run of the ring is treads, a turn is a landing; the ghost numbers the climb at each visit",
    ),
    (
        "Storeys (option row)",
        "How many storeys the stairs climb: the walk goes round the ring as often as it needs. Each tread is a slab, so a sector the stairs pass twice holds two treads a storey apart",
    ),
    (
        "Alt+Up, Alt+Down",
        "The climb starts from the floor at the storey where the ring's first sector has several",
    ),
];
const SLAB: Rows = &[
    (
        "Alt+Up, Alt+Down",
        "Move the storey cursor to the next storey up or down; the Storey chip at the top of the view shows where it is. A storey is a floor height many sectors share",
    ),
    (
        "G, then click",
        "Set the storey to the surface under the click (3D), or to the topmost floor of the column (Top). Esc cancels",
    ),
    (
        "Z",
        "Cutaway on or off: the 3D view and picking hide everything from the next storey above this one up",
    ),
    (
        "Insert: pick a region, press on it, drag up",
        "Adds a floor at that height over the storey, one click thick, with open space underneath (it needs a ceiling or open sky above); the hall above and below keep their walls. The ghost shows the open space under the new floor. Sectors with nothing open at that height are skipped and counted. This is not Extrude: Extrude moves the ground itself up and leaves nothing underneath",
    ),
    (
        "Cut: pick a region, click it",
        "The first slab above the storey comes out, so the spans around it merge (a stairwell)",
    ),
    (
        "Fill: pick a region, click it",
        "Closes the region up to the next storey above this one",
    ),
    ("Tab", "Add floor above, Remove upper floor, Fill opening"),
    ("Esc", "Put the document back exactly"),
];
const CELLS: Rows = &[
    (
        "Paint",
        "Subdivide the cell under the pointer into four finer ones; the document looks and stands the same. Dragging paints, one undo step per stroke",
    ),
    (
        "Alt+paint",
        "Merge the four cells that share a parent back into it, when the parent reproduces them exactly",
    ),
    ("[ and ]", "Brush radius, in quarter sectors"),
    (
        "Subdivide to",
        "One level finer, or straight down to half or a quarter of a sector",
    ),
    (
        "Merge up to",
        "The coarsest cell a merge may make: a sector, two sectors across, or four",
    ),
    (
        "Shift+M",
        "Merge the cell under the pointer back into the bigger cell it was split from",
    ),
    (
        "Edit tool, Subdivide cells",
        "Split the cells you picked with Edit, as far as Subdivide to says (Merge cells, Shift+M, joins them back)",
    ),
    (
        "Extrude (U), Height (H)",
        "Work on cells of any size; a cell larger than a sector splits to fit the region",
    ),
];
const OVERLAYS: Rows = &[
    (
        "Alt+L, Overlays > Sizes",
        "Cell sizes: each cell outlined and labelled with its size in sectors (violet 4, blue 2, grey 1, amber 1/2, red 1/4)",
    ),
    (
        "Alt+W, Walk button",
        "Walkability: orange too steep, blue headroom under the body, red step taller than it climbs, yellow dashed drop, hatched floors no spawn reaches",
    ),
    (
        "Alt+P, Overlays > Perf",
        "Performance heatmap: a model of the world render cost at every spot, green under 60% of the budget, amber to 90%, red above (the Reserve field edits what the player and sky take)",
    ),
];
const OTHER: Rows = &[
    ("Diagonal (Shift+C)", "Click a floor or ceiling to flip its diagonal"),
    (
        "Diagonal: Shift+click",
        "Void or restore the triangle under the pointer: the other half closes itself with a diagonal wall",
    ),
    (
        "Place (O)",
        "Click to put the chosen node at a sector centre; Alt for the fine lattice, Shift+Alt for free placement",
    ),
    (
        "Ctrl/Cmd+C, V",
        "Copy faces, then paste with a ghost: click to stamp, Shift to keep stamping",
    ),
    (
        "H, V, R while pasting",
        "Flip horizontally, flip vertically, turn",
    ),
];
const SNAP: Rows = &[
    ("Alt", "Fine snap: 64 units (every tool, planes included)"),
    (
        "Shift+Alt",
        "Free movement where a tool can leave the lattice (planes, Place)",
    ),
    (
        "B K I Y G",
        "Reserved for the level verbs still to come: Room, Corridor, Opening, Stamps, Vault",
    ),
    (
        "Alt+W, Alt+P, Alt+L",
        "The walkability, performance and cell size overlays",
    ),
];
const VIEW: Rows = &[
    ("Middle or right drag", "Orbit the 3D camera"),
    ("Shift+middle or right drag", "Pan"),
    ("Scroll", "Zoom"),
    ("W A S D (right button held)", "Fly the free camera"),
    (".", "Frame the selection"),
    ("Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z", "Undo, redo"),
    ("Ctrl/Cmd+S", "Save the project"),
    ("?", "This page"),
];

/// The Keys window's identity. A window remembers the height it grew to and
/// never offers its contents more, so on a screen that has grown since the
/// page last opened the sections would stay squeezed; a new height is a new
/// window, which sizes itself afresh.
pub(crate) fn keys_window_id(screen_height: f32) -> egui::Id {
    egui::Id::new(("grid editor keys", screen_height.round() as i32))
}

/// Where the Keys window starts under the top of the screen, clear of the top
/// bar and the tool row.
const HELP_TOP: f32 = 96.0;
/// The window's title bar, frame and bottom margin: what the scroll area
/// leaves free below the sections.
const HELP_FRAME: f32 = 64.0;

impl EditorWorkspace {
    /// The `?` key toggles the overlay, Escape closes it. Call with the
    /// other grid shortcuts.
    pub(crate) fn handle_grid_help_key(&mut self, ctx: &egui::Context, focus_taken: bool) {
        if !self.is_grid_world() || focus_taken {
            return;
        }
        let question = ctx.input_mut(|i| {
            i.consume_key(egui::Modifiers::SHIFT, egui::Key::Slash)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::Questionmark)
        });
        if question {
            self.grid.help_open = !self.grid.help_open;
        }
        if self.grid.help_open
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.grid.help_open = false;
        }
    }

    /// Draw the overlay when it is open.
    pub(crate) fn draw_grid_help(&mut self, ctx: &egui::Context) {
        if !self.grid.help_open || !self.is_grid_world() {
            return;
        }
        let mut open = true;
        let title = |tool: GridTool| format!("{} ({})", tool.label(), tool.key_label());
        let sections: Vec<(String, Rows)> = vec![
            (title(GridTool::Edit), EDIT),
            (
                format!(
                    "{} and {}",
                    title(GridTool::Floor),
                    title(GridTool::Ceiling)
                ),
                FLOOR,
            ),
            (title(GridTool::Wall), WALL),
            (title(GridTool::Plane), PLANE),
            (title(GridTool::Mesh), MESH),
            (title(GridTool::Paint), PAINT),
            (title(GridTool::Bands), BANDS),
            (title(GridTool::Raise), EXTRUDE),
            (title(GridTool::Ramp), RAMP),
            (title(GridTool::Stairs), STAIRS),
            (title(GridTool::Spiral), SPIRAL),
            (title(GridTool::Break), BREAK),
            (title(GridTool::Sculpt), SCULPT),
            (title(GridTool::Cells), CELLS),
            (format!("{} and storeys", title(GridTool::Slab)), SLAB),
            ("Overlays".to_string(), OVERLAYS),
            ("More".to_string(), OTHER),
            ("Snapping and reserved keys".to_string(), SNAP),
            ("Camera and project".to_string(), VIEW),
        ];
        // The strip's own order and grouping, from the catalog.
        let tools_line = ToolGroup::ALL
            .iter()
            .map(|group| {
                let tools = super::catalog::tools_of(*group)
                    .map(|t| format!("{} {}", t.key_label(), t.label()))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{}: {tools}", group.label())
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let screen_height = ctx.screen_rect().height();
        egui::Window::new("Grid editor keys")
            .id(keys_window_id(screen_height))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fade_in(false)
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, HELP_TOP))
            .default_height((screen_height - HELP_TOP - 8.0).max(200.0))
            .max_height((screen_height - HELP_TOP - 8.0).max(200.0))
            .show(ctx, |ui| {
                ui.set_width(1500.0_f32.min(ctx.screen_rect().width() - 60.0));
                ui.label(
                    RichText::new(format!("Tools: {tools_line} | Shift+M Merge (Select, Bands, Cells) | Alt+Up/Down storey, G go to storey, Z cutaway"))
                        .color(STUDIO_TEXT_WEAK),
                );
                ui.label(
                    RichText::new("Cell size (option row of Floor, Ceiling, Wall, Extrude, Ramp, Stairs, Break): Sector by default. 1/2 and 1/4 snap these tools to half and quarter sectors, splitting bigger cells to fit. Changing it drops the region you picked.")
                        .color(STUDIO_TEXT_WEAK),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.grid.help_search)
                        .hint_text("Search keys")
                        .desired_width(320.0),
                );
                // The page is taller than most screens: the sections scroll
                // inside the window, under the search box, instead of the
                // window running off the bottom of the screen.
                let used = ui.min_rect().height();
                let room = (ctx.screen_rect().height() - HELP_TOP - HELP_FRAME - used).max(160.0);
                egui::ScrollArea::vertical()
                    .id_salt("grid_help_scroll")
                    .max_height(room)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                let query = self.grid.help_search.trim().to_ascii_lowercase();
                if !query.is_empty() {
                    // The sections with a match, and in each only the rows
                    // that match (all of them when the title does).
                    let mut any = false;
                    for (title, rows) in sections.iter() {
                        let whole = title.to_ascii_lowercase().contains(&query);
                        let hits: Vec<&(&str, &str)> = rows
                            .iter()
                            .filter(|(gesture, what)| {
                                whole
                                    || gesture.to_ascii_lowercase().contains(&query)
                                    || what.to_ascii_lowercase().contains(&query)
                            })
                            .collect();
                        if hits.is_empty() {
                            continue;
                        }
                        any = true;
                        ui.add_space(4.0);
                        ui.label(RichText::new(title.as_str()).strong().color(STUDIO_TEXT));
                        egui::Grid::new(format!("grid_help_found_{title}"))
                            .num_columns(2)
                            .spacing([12.0, 2.0])
                            .show(ui, |ui| {
                                for (gesture, what) in hits {
                                    ui.label(
                                        RichText::new(*gesture).monospace().color(STUDIO_ACCENT),
                                    );
                                    ui.label(*what);
                                    ui.end_row();
                                }
                            });
                    }
                    if !any {
                        ui.label(RichText::new("No key matches").color(STUDIO_TEXT_WEAK));
                    }
                    return;
                }
                // Three columns of sections, split where the rows balance
                // (long descriptions count double, they wrap).
                let weight = |rows: Rows| -> usize {
                    2 + rows
                        .iter()
                        .map(|(_, what)| 1 + usize::from(what.len() > 70))
                        .sum::<usize>()
                };
                let total: usize = sections.iter().map(|(_, r)| weight(r)).sum();
                let mut column_of = Vec::with_capacity(sections.len());
                let mut running = 0;
                for (_, rows) in sections.iter() {
                    column_of.push((running * 3 / total.max(1)).min(2));
                    running += weight(rows);
                }
                let column_width = (ui.available_width() / 3.0 - 20.0).max(200.0);
                ui.columns(3, |columns| {
                    for (index, (title, rows)) in sections.iter().enumerate() {
                        let ui = &mut columns[column_of[index]];
                        ui.add_space(4.0);
                        ui.label(RichText::new(title.as_str()).strong().color(STUDIO_TEXT));
                        egui::Grid::new(format!("grid_help_{title}"))
                            .num_columns(2)
                            .max_col_width(column_width * 0.64)
                            .spacing([12.0, 2.0])
                            .show(ui, |ui| {
                                for (gesture, what) in rows.iter() {
                                    ui.label(
                                        RichText::new(*gesture).monospace().color(STUDIO_ACCENT),
                                    );
                                    ui.label(*what);
                                    ui.end_row();
                                }
                            });
                    }
                });
                    });
            });
        if !open {
            self.grid.help_open = false;
        }
    }
}
