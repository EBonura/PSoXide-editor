//! The project screen: every project as a card with a picture of its level.
//!
//! It takes the whole window (File > Projects, Ctrl/Cmd+O). A card shows the
//! level from above, the project's name, its rooms and when it was last
//! saved; a click opens it. Search narrows the cards and they sort by last
//! edit or by name.
//!
//! The picture is the editor's own 3D preview, so it is the PS1 picture. A
//! worker thread renders one per project by running this executable's
//! `dump-editor-preview` on a camera framed on the level, and keeps it as
//! `.psxed-thumb.png` in the project folder until `project.ron` is newer.
//! Under any other executable (the tests) nothing is rendered and a card
//! shows the picture it already has, or none.

use super::*;

use std::process::{Command, Stdio};
use std::sync::mpsc;

/// The picture kept in a project folder.
const THUMB_FILE: &str = ".psxed-thumb.png";
/// Size of a kept picture: the PS1 frame.
const THUMB_PIXELS: (u32, u32) = (320, 240);
/// Size of the picture on a card, in points.
const THUMB_SIZE: Vec2 = Vec2::new(256.0, 192.0);
/// Height of the text under the picture.
const CAPTION_HEIGHT: f32 = 52.0;
/// The executable that can render a level.
const RENDERER: &str = "psoxide-emulator";

/// How the cards are ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ProjectSort {
    /// Last saved first.
    #[default]
    Recent,
    /// By name.
    Name,
}

/// The picture of a card.
enum Thumb {
    /// The worker has not reached this project yet.
    Waiting,
    Ready(egui::TextureHandle),
    /// No picture could be made.
    Missing,
}

/// One project on the screen.
pub(crate) struct ProjectCard {
    pub dir: PathBuf,
    /// The project's name, or its folder until the worker has read it.
    pub name: String,
    /// Rooms of a grid world.
    pub rooms: Option<usize>,
    /// When `project.ron` was last written.
    pub modified: Option<SystemTime>,
    thumb: Thumb,
}

/// What the worker found for one project.
struct Loaded {
    dir: PathBuf,
    name: Option<String>,
    rooms: Option<usize>,
    /// Width, height and RGBA8 pixels.
    image: Option<(usize, usize, Vec<u8>)>,
}

/// The state of the project screen.
#[derive(Default)]
pub(crate) struct ProjectScreen {
    open: bool,
    /// The project that was open when the screen came up: a different one
    /// (a card, New project) closes the screen.
    opened_from: PathBuf,
    query: String,
    sort: ProjectSort,
    cards: Vec<ProjectCard>,
    worker: Option<mpsc::Receiver<Loaded>>,
    focus_search: bool,
}

impl ProjectScreen {
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// The cards the search keeps, in the chosen order (indices into the
    /// card list).
    fn shown(&self) -> Vec<usize> {
        let query = self.query.trim().to_lowercase();
        let mut shown: Vec<usize> = (0..self.cards.len())
            .filter(|&i| {
                let card = &self.cards[i];
                query.is_empty()
                    || card.name.to_lowercase().contains(&query)
                    || short_path(&card.dir).to_lowercase().contains(&query)
            })
            .collect();
        match self.sort {
            ProjectSort::Recent => shown.sort_by(|&a, &b| {
                (self.cards[b].modified, &self.cards[a].name)
                    .cmp(&(self.cards[a].modified, &self.cards[b].name))
            }),
            ProjectSort::Name => shown.sort_by_key(|&i| self.cards[i].name.to_lowercase()),
        }
        shown
    }
}

/// "3 days ago" for a save time.
fn ago(then: SystemTime, now: SystemTime) -> String {
    let secs = now.duration_since(then).map_or(0, |d| d.as_secs());
    let plural = |n: u64, unit: &str| format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" });
    match secs {
        0..=89 => "just now".to_string(),
        90..=5_399 => plural(secs.div_ceil(60), "minute"),
        5_400..=129_599 => plural((secs + 1_800) / 3_600, "hour"),
        _ => plural((secs + 43_200) / 86_400, "day"),
    }
}

/// The line under a card's name.
fn caption(card: &ProjectCard, now: SystemTime) -> String {
    let rooms = card.rooms.map(|n| {
        if n == 1 {
            "1 room".to_string()
        } else {
            format!("{n} rooms")
        }
    });
    let edited = card.modified.map(|t| ago(t, now));
    // Two projects can carry one name: the folder tells them apart.
    let folder = short_path(&card.dir);
    let folder = (psxed_project::project_file_stem(&card.name) != folder).then_some(folder);
    [folder, rooms, edited]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("  ·  ")
}

/// Pixels of a binary PPM (`P6`, 8 bits a channel), as RGB.
fn parse_ppm(bytes: &[u8]) -> Option<(u32, u32, &[u8])> {
    let mut at = 0;
    let mut field = || -> Option<&[u8]> {
        while bytes.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !bytes.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        Some(&bytes[start..at])
    };
    if field()? != b"P6" {
        return None;
    }
    let number = |text: &[u8]| std::str::from_utf8(text).ok()?.parse::<u32>().ok();
    let (width, height, max) = (number(field()?)?, number(field()?)?, number(field()?)?);
    // One whitespace byte ends the header.
    let pixels = bytes.get(at + 1..)?;
    let len = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(3)?;
    (max == 255 && width > 0 && height > 0 && pixels.len() >= len)
        .then(|| (width, height, &pixels[..len]))
}

/// Whether the kept picture is at least as new as the project file.
fn thumb_is_fresh(thumb: &Path, project_file: &Path) -> bool {
    let time = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    match (time(thumb), time(project_file)) {
        (Some(thumb), Some(project)) => thumb >= project,
        _ => false,
    }
}

/// Render the level of `dir` from above and keep it as `png`.
fn render_thumb(dir: &Path, png: &Path) -> Option<()> {
    let exe = std::env::current_exe().ok()?;
    if exe.file_stem()?.to_str()? != RENDERER {
        return None;
    }
    let workspace = EditorWorkspace::open_directory(dir).ok()?;
    let (centre, half) = workspace.all_world_frame_bounds_3d()?;
    let target = centre.map(round_to_i32);
    let ppm = dir.join(".psxed-thumb.ppm");
    let status = Command::new(exe)
        .arg("dump-editor-preview")
        .arg("--project")
        .arg(dir)
        .arg("--out")
        .arg(&ppm)
        .arg("--hide-editor-overlays")
        // The pitch the editor frames a new level with: above it, looking in.
        .args(["--yaw=320", "--pitch=3840"])
        .arg(format!("--radius={}", frame_radius_for_3d_bounds(half)))
        .arg(format!("--target-x={}", target[0]))
        .arg(format!("--target-y={}", target[1]))
        .arg(format!("--target-z={}", target[2]))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    let bytes = std::fs::read(&ppm).ok();
    let _ = std::fs::remove_file(&ppm);
    if !status.success() {
        return None;
    }
    let bytes = bytes?;
    let (width, height, rgb) = parse_ppm(&bytes)?;
    let image = image::RgbImage::from_raw(width, height, rgb.to_vec())?;
    let image = image::imageops::resize(
        &image,
        THUMB_PIXELS.0,
        THUMB_PIXELS.1,
        image::imageops::FilterType::Triangle,
    );
    image.save(png).ok()
}

/// Everything a card shows, read off the disk (and rendered when stale).
fn load_card(dir: PathBuf) -> Loaded {
    let project_file = dir.join("project.ron");
    let project = ProjectDocument::load_from_path(&project_file).ok();
    let name = project
        .as_ref()
        .map(|p| p.name.trim().to_string())
        .filter(|name| !name.is_empty());
    let rooms = project
        .as_ref()
        .and_then(|p| p.active_scene().world.grid().map(|world| world.rooms.len()));
    let png = dir.join(THUMB_FILE);
    if !thumb_is_fresh(&png, &project_file) {
        // A stale picture is still better than none when rendering fails.
        let _ = render_thumb(&dir, &png);
    }
    let image = image::open(&png).ok().map(|image| {
        let image = image.to_rgba8();
        (
            image.width() as usize,
            image.height() as usize,
            image.into_raw(),
        )
    });
    Loaded {
        dir,
        name,
        rooms,
        image,
    }
}

impl EditorWorkspace {
    /// Show the project screen and start reading the projects. The host
    /// calls it when the editor starts without a project named on the
    /// command line, so a session begins by choosing one.
    pub fn open_project_screen(&mut self) {
        let mut cards: Vec<ProjectCard> = psxed_project::list_projects()
            .unwrap_or_default()
            .into_iter()
            .map(|dir| ProjectCard {
                name: short_path(&dir),
                rooms: None,
                modified: std::fs::metadata(dir.join("project.ron"))
                    .and_then(|m| m.modified())
                    .ok(),
                thumb: Thumb::Waiting,
                dir,
            })
            .collect();
        // The worker goes through them as the screen first shows them.
        cards.sort_by_key(|card| std::cmp::Reverse(card.modified));
        let dirs: Vec<PathBuf> = cards.iter().map(|card| card.dir.clone()).collect();
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("psxed-project-cards".to_string())
            .spawn(move || {
                for dir in dirs {
                    // The screen was closed: stop rendering.
                    if tx.send(load_card(dir)).is_err() {
                        break;
                    }
                }
            });
        self.project_screen = ProjectScreen {
            open: true,
            opened_from: self.project_dir.clone(),
            query: String::new(),
            sort: self.project_screen.sort,
            cards,
            worker: spawned.is_ok().then_some(rx),
            focus_search: true,
        };
    }

    /// Whether the project screen has the window.
    pub fn project_screen_is_open(&self) -> bool {
        self.project_screen.is_open()
    }

    pub(crate) fn close_project_screen(&mut self) {
        // Dropping the receiver stops the worker after the card in hand.
        self.project_screen = ProjectScreen {
            sort: self.project_screen.sort,
            ..ProjectScreen::default()
        };
    }

    /// Take what the worker has finished since the last frame.
    fn poll_project_cards(&mut self, ctx: &egui::Context) {
        let screen = &mut self.project_screen;
        let Some(worker) = screen.worker.as_ref() else {
            return;
        };
        let mut finished = false;
        loop {
            match worker.try_recv() {
                Ok(loaded) => {
                    let Some(card) = screen.cards.iter_mut().find(|c| c.dir == loaded.dir) else {
                        continue;
                    };
                    if let Some(name) = loaded.name {
                        card.name = name;
                    }
                    card.rooms = loaded.rooms;
                    card.thumb = match loaded.image {
                        Some((width, height, rgba)) => Thumb::Ready(ctx.load_texture(
                            format!("psxed-project-thumb:{}", card.dir.display()),
                            egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba),
                            egui::TextureOptions::LINEAR,
                        )),
                        None => Thumb::Missing,
                    };
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    finished = true;
                    break;
                }
            }
        }
        if finished {
            screen.worker = None;
            for card in &mut screen.cards {
                if matches!(card.thumb, Thumb::Waiting) {
                    card.thumb = Thumb::Missing;
                }
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// The project screen, over the whole window.
    pub(crate) fn draw_project_screen(&mut self, ctx: &egui::Context) {
        // A card or New project opened something else: the screen is done.
        if !paths_equivalent(&self.project_screen.opened_from, &self.project_dir) {
            self.close_project_screen();
            return;
        }
        self.poll_project_cards(ctx);
        let dialog_open = !matches!(self.modal, Modal::None);
        if !dialog_open
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.close_project_screen();
            return;
        }
        let mut open: Option<PathBuf> = None;
        let mut close = false;
        let mut new_project = false;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(STUDIO_BG)
                    .inner_margin(egui::Margin::symmetric(28, 20)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Projects")
                            .size(22.0)
                            .strong()
                            .color(STUDIO_TEXT),
                    );
                    ui.add_space(12.0);
                    let search = ui.add(
                        egui::TextEdit::singleline(&mut self.project_screen.query)
                            .hint_text("Search")
                            .desired_width(220.0),
                    );
                    if std::mem::take(&mut self.project_screen.focus_search) {
                        search.request_focus();
                    }
                    ui.add_space(12.0);
                    let sort = &mut self.project_screen.sort;
                    ui.selectable_value(sort, ProjectSort::Recent, "Recent");
                    ui.selectable_value(sort, ProjectSort::Name, "Name");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button("Back")
                            .on_hover_text("Esc: back to the open project")
                            .clicked()
                        {
                            close = true;
                        }
                        if ui
                            .button(icons::label(icons::FILE_PLUS, "New project"))
                            .clicked()
                        {
                            new_project = true;
                        }
                    });
                });
                ui.add_space(14.0);
                let shown = self.project_screen.shown();
                if shown.is_empty() {
                    ui.label(
                        RichText::new("No project matches the search").color(STUDIO_TEXT_WEAK),
                    );
                    return;
                }
                let now = SystemTime::now();
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(18.0, 18.0);
                        ui.horizontal_wrapped(|ui| {
                            for index in shown {
                                let card = &self.project_screen.cards[index];
                                let current = paths_equivalent(&card.dir, &self.project_dir);
                                if draw_card(ui, card, current, now).clicked() {
                                    open = Some(card.dir.clone());
                                }
                            }
                        });
                    });
            });
        if new_project {
            self.open_new_project_dialog();
        }
        if close {
            self.close_project_screen();
        } else if let Some(dir) = open {
            if paths_equivalent(&dir, &self.project_dir) {
                self.close_project_screen();
            } else {
                self.open_project_from_menu(&dir);
                // Unsaved work asks first, over the editor it belongs to.
                if matches!(self.modal, Modal::UnsavedChanges { .. }) {
                    self.close_project_screen();
                }
            }
        }
    }
}

/// One card: the picture, the name, the rooms and the last save.
fn draw_card(
    ui: &mut egui::Ui,
    card: &ProjectCard,
    current: bool,
    now: SystemTime,
) -> egui::Response {
    let size = Vec2::new(THUMB_SIZE.x, THUMB_SIZE.y + CAPTION_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_text(card.dir.display().to_string());
    let painter = ui.painter_at(rect.expand(2.0));
    let radius = egui::CornerRadius::same(8);
    painter.rect_filled(rect, radius, STUDIO_PANEL);
    let picture = Rect::from_min_size(rect.min, THUMB_SIZE);
    let picture_radius = egui::CornerRadius {
        nw: 8,
        ne: 8,
        sw: 0,
        se: 0,
    };
    painter.rect_filled(picture, picture_radius, STUDIO_VIEWPORT);
    match &card.thumb {
        Thumb::Ready(texture) => {
            egui::Image::new((texture.id(), THUMB_SIZE))
                .corner_radius(picture_radius)
                .paint_at(ui, picture);
        }
        other => {
            let text = if matches!(other, Thumb::Waiting) {
                "Rendering the preview"
            } else {
                "No preview"
            };
            painter.text(
                picture.center(),
                Align2::CENTER_CENTER,
                text,
                egui::FontId::proportional(12.0),
                STUDIO_TEXT_WEAK,
            );
        }
    }
    let text_left = rect.min.x + 12.0;
    let name = painter.layout_no_wrap(
        card.name.clone(),
        egui::FontId::proportional(14.0),
        STUDIO_TEXT,
    );
    // A long name is cut by the card, not drawn over its neighbour.
    painter
        .with_clip_rect(rect.shrink2(Vec2::new(10.0, 0.0)))
        .galley(Pos2::new(text_left, picture.max.y + 9.0), name, STUDIO_TEXT);
    painter.text(
        Pos2::new(text_left, picture.max.y + 31.0),
        Align2::LEFT_TOP,
        caption(card, now),
        egui::FontId::proportional(11.5),
        STUDIO_TEXT_WEAK,
    );
    if current {
        let badge = Rect::from_min_size(picture.min + Vec2::new(8.0, 8.0), Vec2::new(46.0, 20.0));
        painter.rect_filled(badge, egui::CornerRadius::same(4), STUDIO_ACCENT_DIM);
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            "Open",
            egui::FontId::proportional(11.0),
            STUDIO_TEXT,
        );
    }
    let stroke = if response.hovered() {
        Stroke::new(1.5, STUDIO_ACCENT)
    } else if current {
        Stroke::new(1.0, STUDIO_ACCENT_DIM)
    } else {
        Stroke::new(1.0, STUDIO_BORDER_DARK)
    };
    painter.rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn card(name: &str, age_secs: u64, now: SystemTime) -> ProjectCard {
        ProjectCard {
            dir: PathBuf::from(format!("projects/{}", name.to_lowercase())),
            name: name.to_string(),
            rooms: Some(2),
            modified: Some(now - Duration::from_secs(age_secs)),
            thumb: Thumb::Missing,
        }
    }

    #[test]
    fn the_cards_sort_by_last_save_or_name_and_the_search_narrows_them() {
        let now = SystemTime::now();
        let mut screen = ProjectScreen {
            cards: vec![
                card("Crypt", 500, now),
                card("Atrium", 9_000, now),
                card("Bridge", 20, now),
            ],
            ..ProjectScreen::default()
        };
        let names = |screen: &ProjectScreen| -> Vec<String> {
            screen
                .shown()
                .into_iter()
                .map(|i| screen.cards[i].name.clone())
                .collect()
        };
        assert_eq!(names(&screen), ["Bridge", "Crypt", "Atrium"]);
        screen.sort = ProjectSort::Name;
        assert_eq!(names(&screen), ["Atrium", "Bridge", "Crypt"]);
        screen.query = " RI ".to_string();
        assert_eq!(names(&screen), ["Atrium", "Bridge"]);
        // The folder is searched as well as the name.
        screen.cards[2].name = "The long hall".to_string();
        screen.query = "bridge".to_string();
        assert_eq!(names(&screen), ["The long hall"]);
    }

    #[test]
    fn a_save_time_reads_as_how_long_ago() {
        let now = SystemTime::now();
        let at = |secs| ago(now - Duration::from_secs(secs), now);
        assert_eq!(at(10), "just now");
        assert_eq!(at(120), "2 minutes ago");
        assert_eq!(at(3_600), "60 minutes ago");
        assert_eq!(at(7_200), "2 hours ago");
        assert_eq!(at(86_400), "24 hours ago");
        assert_eq!(at(3 * 86_400), "3 days ago");
        // A clock that went backwards is not an error.
        assert_eq!(ago(now + Duration::from_secs(60), now), "just now");
        let mut one = card("One", 3 * 86_400, now);
        one.rooms = Some(1);
        assert_eq!(caption(&one, now), "1 room  ·  3 days ago");
        one.name = "Grid Starter".to_string();
        assert_eq!(caption(&one, now), "one  ·  1 room  ·  3 days ago");
    }

    #[test]
    fn a_ppm_is_read_and_a_cut_or_foreign_file_is_refused() {
        let mut file = b"P6\n2 1\n255\n".to_vec();
        file.extend([1, 2, 3, 4, 5, 6]);
        assert_eq!(parse_ppm(&file), Some((2, 1, &[1u8, 2, 3, 4, 5, 6][..])));
        assert_eq!(parse_ppm(&file[..file.len() - 1]), None);
        assert_eq!(parse_ppm(b"P5\n2 1\n255\n123456"), None);
        assert_eq!(parse_ppm(b"P6\n0 1\n255\n"), None);
        assert_eq!(parse_ppm(b""), None);
    }

    #[test]
    fn a_picture_is_stale_once_the_project_is_saved_after_it() {
        let dir = std::env::temp_dir().join(format!("psxed-thumb-fresh-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (project, thumb) = (dir.join("project.ron"), dir.join(THUMB_FILE));
        std::fs::write(&project, "()").unwrap();
        assert!(!thumb_is_fresh(&thumb, &project), "no picture yet");
        std::fs::write(&thumb, "png").unwrap();
        assert!(thumb_is_fresh(&thumb, &project));
        let later = SystemTime::now() + Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(&project)
            .unwrap()
            .set_modified(later)
            .unwrap();
        assert!(!thumb_is_fresh(&thumb, &project));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
