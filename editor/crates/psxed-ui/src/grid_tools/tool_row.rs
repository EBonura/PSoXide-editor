//! The tool strip: one row holding the tools a level is built with, each a
//! button with its name, then Place and More.
//!
//! Edit, Room, Door, Stairs, Ramp and Paint are buttons. Place opens the
//! list of things that go on a floor (an actor, a light, a prop, a
//! checkpoint, a lever). More holds every other tool under its group's name,
//! so nothing is lost and nothing competes with the essentials.

use super::catalog::tools_of;
use super::*;

/// Height of one button of the strip: an icon over the tool's name.
const BUTTON_HEIGHT: f32 = 42.0;
/// Vertical margin of the strip, top and bottom together.
const STRIP_MARGIN: f32 = 10.0;
/// Slack added to every measured button for the spacing between buttons.
const BUTTON_SLACK: f32 = 2.0;
/// Size of the name under an icon.
const NAME_SIZE: f32 = 11.0;
/// Size of the icon.
const ICON_SIZE: f32 = 16.0;
/// Size of a group's name in the More menu.
const GROUP_NAME_SIZE: f32 = 10.5;

/// The kinds Place puts down: the word in its menu, the node it places.
const OBJECT_KINDS: [(&str, PlaceKind, char); 3] = [
    ("Light", PlaceKind::PointLightMarker, icons::LIGHTBULB),
    ("Prop", PlaceKind::ModelInstance, icons::BOX),
    ("Actor", PlaceKind::Character, icons::PERSON_STANDING),
];

/// The icon of a tool, from the Lucide set the editor already carries.
pub(crate) const fn tool_icon(tool: GridTool) -> char {
    match tool {
        GridTool::Edit => icons::MOUSE_POINTER_2,
        GridTool::Select => icons::POINTER,
        GridTool::Height => icons::ARROW_UP_DOWN,
        GridTool::Extrude => icons::ARROW_UP_FROM_LINE,
        GridTool::Room => icons::SQUARE,
        GridTool::Corridor => icons::ROUTE,
        GridTool::Opening => icons::DOOR_OPEN,
        GridTool::Arcade => icons::LANDMARK,
        GridTool::Colonnade => icons::COLUMNS_3,
        GridTool::Bridge => icons::SPLINE,
        GridTool::Building => icons::BUILDING,
        GridTool::Stairs => icons::STAIRS,
        GridTool::Ramp => icons::TRIANGLE_RIGHT,
        GridTool::Spiral => icons::ROTATE_3D,
        GridTool::Slab => icons::LAYERS_2,
        GridTool::Floor => icons::SQUARE_DASHED,
        GridTool::Ceiling => icons::PANEL_TOP,
        GridTool::Wall => icons::BRICK_WALL,
        GridTool::Plane => icons::SCAN,
        GridTool::Mesh => icons::CUBOID,
        GridTool::Sculpt => icons::MOUNTAIN,
        GridTool::Break => icons::HAMMER_TOOL,
        GridTool::Terrain => icons::LAND_PLOT,
        GridTool::Ruin => icons::BLOCKS,
        GridTool::Cells => icons::LAYOUT_GRID,
        GridTool::Split => icons::SLICE,
        GridTool::Paint => icons::PAINTBRUSH,
        GridTool::Bands => icons::ROWS_3,
        GridTool::Place => icons::MAP_PIN,
        GridTool::Door => icons::DOOR_CLOSED,
        GridTool::Lever => icons::TOGGLE_LEFT,
        GridTool::Checkpoint => icons::FLAG,
    }
}

/// A button: the icon over the name. The key shows in the hover text and in
/// the tool search, not on the button.
fn icon_button(ui: &mut egui::Ui, icon: char, name: &str, selected: bool) -> egui::Response {
    let name_galley = name_galley(ui, name);
    let width = button_width(name_galley.size().x);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, BUTTON_HEIGHT), Sense::click());
    let radius = egui::CornerRadius::same(CONTROL_RADIUS);
    if selected {
        ui.painter().rect_filled(rect, radius, STUDIO_SELECTION);
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, STUDIO_ACCENT),
            egui::StrokeKind::Inside,
        );
    } else if response.hovered() {
        ui.painter().rect_filled(rect, radius, STUDIO_HOVER);
    }
    let tint = if selected || response.hovered() {
        STUDIO_TEXT
    } else {
        STUDIO_TEXT_WEAK
    };
    ui.painter().text(
        Pos2::new(rect.center().x, rect.min.y + 6.0),
        egui::Align2::CENTER_TOP,
        icon.to_string(),
        icons::font(ICON_SIZE),
        tint,
    );
    let name_pos = Pos2::new(
        rect.center().x - name_galley.size().x / 2.0,
        rect.max.y - name_galley.size().y - 5.0,
    );
    ui.painter().galley(name_pos, name_galley, STUDIO_TEXT);
    response
}

/// The width of a button whose name measures `name`.
fn button_width(name: f32) -> f32 {
    name.max(22.0) + 16.0
}

fn name_galley(ui: &egui::Ui, name: &str) -> std::sync::Arc<egui::Galley> {
    ui.fonts(|f| {
        f.layout_no_wrap(
            name.to_string(),
            egui::FontId::proportional(NAME_SIZE),
            STUDIO_TEXT,
        )
    })
}

fn tool_hover(tool: GridTool) -> String {
    format!(
        "{} ({})\n{}",
        tool.label(),
        tool.key_label(),
        tool.tooltip()
    )
}

/// The tools a level is built with, in strip order: each has its own button.
pub(crate) const ESSENTIAL: [GridTool; 6] = [
    GridTool::Edit,
    GridTool::Room,
    GridTool::Door,
    GridTool::Stairs,
    GridTool::Ramp,
    GridTool::Paint,
];

/// The object tools Place's menu lists after the kinds it puts down itself.
const PLACE_TOOLS: [GridTool; 2] = [GridTool::Checkpoint, GridTool::Lever];

/// Whether `tool` is reached through the More menu.
pub(crate) fn in_more_menu(tool: GridTool) -> bool {
    tool != GridTool::Place && !ESSENTIAL.contains(&tool) && !PLACE_TOOLS.contains(&tool)
}

/// The strip's height: one row of buttons.
pub(crate) fn tool_strip_height(_ctx: &egui::Context) -> f32 {
    STRIP_MARGIN + BUTTON_HEIGHT + 2.0
}

/// One line of a tool menu: the icon, the name, the key.
fn menu_line(icon: char, name: &str, key: &str) -> String {
    format!("{icon}  {name}  {key}")
}

impl EditorWorkspace {
    /// The strip itself, a panel under the top bar across the whole window.
    pub(crate) fn draw_grid_tool_row(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("psxed_tool_row")
            .exact_height(tool_strip_height(ctx))
            .frame(
                egui::Frame::new()
                    .fill(STUDIO_PANEL_HEADER)
                    .inner_margin(egui::Margin::symmetric(10, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(BUTTON_HEIGHT);
                    ui.spacing_mut().item_spacing = Vec2::new(BUTTON_SLACK, 0.0);
                    for tool in ESSENTIAL {
                        self.row_tool(ui, tool);
                    }
                    self.row_place_menu(ui);
                    self.row_more_menu(ui);
                });
            });
    }

    /// A menu button of the strip and its popup, filled by `entries`.
    fn row_menu(
        &mut self,
        ui: &mut egui::Ui,
        (icon, name, id, tip): (char, &str, &str, &str),
        active: bool,
        entries: impl FnOnce(&mut Self, &mut egui::Ui),
    ) {
        let response = icon_button(ui, icon, name, active).on_hover_text(tip);
        let id = ui.make_persistent_id(id);
        if response.clicked() {
            ui.memory_mut(|m| m.toggle_popup(id));
        }
        egui::popup::popup_below_widget(
            ui,
            id,
            &response,
            egui::PopupCloseBehavior::CloseOnClick,
            |ui| {
                ui.set_min_width(150.0);
                entries(self, ui);
            },
        );
    }

    /// One tool of a menu.
    fn menu_tool(&mut self, ui: &mut egui::Ui, tool: GridTool) {
        let label = menu_line(tool_icon(tool), tool.label(), tool.key_label());
        if ui
            .selectable_label(self.grid.tool == tool, label)
            .on_hover_text(tool_hover(tool))
            .clicked()
        {
            self.set_grid_tool(tool);
        }
    }

    /// Place: everything that goes on a floor. A kind both picks what Place
    /// puts down and makes Place the tool; Checkpoint and Lever are tools of
    /// their own listed with them.
    fn row_place_menu(&mut self, ui: &mut egui::Ui) {
        let placing = self.grid.tool == GridTool::Place;
        let active = placing || PLACE_TOOLS.contains(&self.grid.tool);
        self.row_menu(
            ui,
            (
                tool_icon(GridTool::Place),
                GridTool::Place.label(),
                "psxed_place_menu",
                "Put an actor, a light, a prop, a checkpoint or a lever on a floor (O)",
            ),
            active,
            |ws, ui| {
                for (label, kind, icon) in OBJECT_KINDS {
                    let selected = placing && ws.place_kind == kind;
                    if ui
                        .selectable_label(selected, menu_line(icon, label, ""))
                        .on_hover_text(format!("Place a {}", label.to_lowercase()))
                        .clicked()
                    {
                        ws.place_kind = kind;
                        ws.set_grid_tool(GridTool::Place);
                        ws.status = format!("Tool: Place, {}", kind.label());
                    }
                }
                for tool in PLACE_TOOLS {
                    ws.menu_tool(ui, tool);
                }
            },
        );
    }

    /// More: every tool without a button, under the name of its group.
    fn row_more_menu(&mut self, ui: &mut egui::Ui) {
        let active = in_more_menu(self.grid.tool);
        self.row_menu(
            ui,
            (
                icons::ELLIPSIS,
                "More",
                "psxed_more_tools",
                "Every other tool: build, terrain, surface and the older edit tools",
            ),
            active,
            |ws, ui| {
                // One column per group, so the whole list shows at once in a
                // small window.
                ui.horizontal_top(|ui| {
                    for group in ToolGroup::ALL {
                        let mut tools = tools_of(group).filter(|t| in_more_menu(*t)).peekable();
                        if tools.peek().is_none() {
                            continue;
                        }
                        ui.vertical(|ui| {
                            ui.set_min_width(130.0);
                            ui.label(
                                RichText::new(group.label())
                                    .color(STUDIO_TEXT_WEAK)
                                    .size(GROUP_NAME_SIZE)
                                    .strong(),
                            );
                            for tool in tools {
                                ws.menu_tool(ui, tool);
                            }
                        });
                    }
                });
            },
        );
    }

    /// A plain tool button: its name, its key, lit while it is the tool.
    fn row_tool(&mut self, ui: &mut egui::Ui, tool: GridTool) {
        let response = icon_button(ui, tool_icon(tool), tool.label(), self.grid.tool == tool)
            .on_hover_text(tool_hover(tool));
        if response.clicked() {
            self.set_grid_tool(tool);
        }
    }
}
