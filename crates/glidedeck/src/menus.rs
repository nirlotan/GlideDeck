//! The menus, described once and shown twice: in the window's own menu bar
//! (Windows, Linux) and in the menu bar at the top of the screen (macOS).

use crate::app::*;
use crate::design::AlignOp;
use crate::theme::{self, icon};
use eframe::egui::{self, KeyboardShortcut, ThemePreference};
use glide_core::TextRole;

/// The key shown next to a command.
#[derive(Clone, Debug, PartialEq)]
pub enum KeyHint {
    /// A shortcut with a modifier (or a function key).
    Shortcut(KeyboardShortcut),
    /// A plain key, such as a tool letter. Only shown, never bound by the menu.
    Text(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Command {
        glyph: &'static str,
        label: String,
        key: Option<KeyHint>,
        enabled: bool,
        /// `Some` for an option that is on or off.
        checked: Option<bool>,
        action: Action,
    },
    Separator,
    Submenu {
        glyph: &'static str,
        label: String,
        items: Vec<Item>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub title: &'static str,
    pub items: Vec<Item>,
}

fn cmd(glyph: &'static str, label: &str, key: Option<KeyboardShortcut>, enabled: bool, action: Action) -> Item {
    Item::Command { glyph, label: label.to_owned(), key: key.map(KeyHint::Shortcut), enabled, checked: None, action }
}

fn letter(glyph: &'static str, label: &str, key: &'static str, action: Action) -> Item {
    Item::Command { glyph, label: label.to_owned(), key: Some(KeyHint::Text(key)), enabled: true, checked: None, action }
}

fn check(label: &str, key: Option<KeyHint>, on: bool, action: Action) -> Item {
    Item::Command { glyph: icon::CHECK, label: label.to_owned(), key, enabled: true, checked: Some(on), action }
}

pub const ALIGN_OPS: [(&str, &str, AlignOp); 8] = [
    (icon::ALIGN_LEFT, "Align left", AlignOp::Left),
    (icon::ALIGN_CENTER_HORIZONTAL, "Align centers", AlignOp::HCenter),
    (icon::ALIGN_RIGHT, "Align right", AlignOp::Right),
    (icon::COLUMNS, "Distribute horizontally", AlignOp::DistributeH),
    (icon::ALIGN_TOP, "Align top", AlignOp::Top),
    (icon::ALIGN_CENTER_VERTICAL, "Align middles", AlignOp::VMiddle),
    (icon::ALIGN_BOTTOM, "Align bottom", AlignOp::Bottom),
    (icon::ROWS, "Distribute vertically", AlignOp::DistributeV),
];

pub fn align_enabled(op: AlignOp, n: usize) -> bool {
    if matches!(op, AlignOp::DistributeH | AlignOp::DistributeV) { n >= 3 } else { n >= 1 }
}

/// Every export, for File › Export and the top bar's Export button.
pub fn export_items(has_slides: bool) -> Vec<Item> {
    vec![
        cmd(icon::FILE_HTML, "Web page (HTML)…", None, has_slides, Action::ExportHtml),
        cmd(icon::FILE_PPT, "PowerPoint (Morph)…", None, true, Action::ExportPptx),
        cmd(icon::FILE_PDF, "PDF…", None, has_slides, Action::ExportPdf),
        cmd(icon::FILE_IMAGE, "This view as PNG…", None, true, Action::ExportPng),
    ]
}

/// The ways to start the show.
pub fn present_items(has_slides: bool) -> Vec<Item> {
    vec![
        cmd(icon::PLAY, "From the start", Some(SHOWN_PRESENT), has_slides, Action::Present { from_start: true }),
        cmd(icon::MONITOR_PLAY, "From this slide", Some(SHOWN_PRESENT_HERE), has_slides, Action::Present { from_start: false }),
        cmd(icon::PRESENTATION_CHART, "Presenter view", Some(SHOWN_PRESENTER), has_slides, Action::PresenterView { from_start: false }),
    ]
}

/// The menus as they stand now. With `native` (the macOS menu bar) About,
/// Settings, Check for updates and Quit are left to the application menu,
/// where a Mac keeps them, and the show gets a menu of its own.
pub fn menus(app: &GlideDeckApp, ctx: &egui::Context, native: bool) -> Vec<Menu> {
    let n = app.selection.len();
    let has_sel = n > 0;
    let has_slides = !app.doc.path.is_empty();
    let (can_group, can_ungroup) = app.group_state();
    let linked = app.selection.first().and_then(|id| app.doc.get(id)).is_some_and(|e| e.link.is_some());

    let mut recent: Vec<Item> = app
        .recent
        .paths
        .iter()
        .map(|path| {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let glyph = if name.to_lowercase().ends_with(".pptx") { icon::FILE_PPT } else { icon::PRESENTATION };
            cmd(glyph, &name, None, true, Action::OpenRecent(path.clone()))
        })
        .collect();
    if recent.is_empty() {
        recent.push(cmd(icon::CLOCK_COUNTER_CLOCKWISE, "No recent files", None, false, Action::ClearRecent));
    } else {
        recent.push(Item::Separator);
        recent.push(cmd(icon::TRASH, "Clear recent", None, true, Action::ClearRecent));
    }

    let mut file = vec![
        cmd(icon::FILE_PLUS, "New", Some(SC_NEW), true, Action::New),
        cmd(icon::SQUARES_FOUR, "New from template…", None, true, Action::ShowTemplates),
        cmd(icon::FOLDER_OPEN, "Open…", Some(SC_OPEN), true, Action::Open),
        Item::Submenu { glyph: icon::CLOCK_COUNTER_CLOCKWISE, label: "Open recent".into(), items: recent },
        cmd(icon::FILE_PPT, "Import PowerPoint…", None, true, Action::ImportPptx),
        Item::Separator,
        cmd(icon::FLOPPY_DISK, "Save", Some(SC_SAVE), true, Action::Save),
        cmd(icon::FLOPPY_DISK, "Save As…", Some(SC_SAVE_AS), true, Action::SaveAs),
        check("AutoSave", None, app.autosave.enabled, Action::ToggleAutosave),
        Item::Separator,
        Item::Submenu { glyph: icon::EXPORT, label: "Export".into(), items: export_items(has_slides) },
    ];
    if !native {
        file.push(Item::Separator);
        file.push(cmd(icon::X, if cfg!(target_os = "windows") { "Exit" } else { "Quit" }, None, true, Action::Quit));
    }

    let mut edit = vec![
        cmd(icon::ARROW_COUNTER_CLOCKWISE, "Undo", Some(SC_UNDO), app.history.can_undo() || app.history.has_pending(&app.doc), Action::Undo),
        cmd(icon::ARROW_CLOCKWISE, "Redo", Some(SHOWN_REDO), app.history.can_redo(), Action::Redo),
        Item::Separator,
        cmd(icon::SCISSORS, "Cut", Some(SC_CUT), has_sel, Action::Cut),
        cmd(icon::COPY, "Copy", Some(SC_COPY), has_sel, Action::Copy),
        cmd(icon::CLIPBOARD, "Paste", Some(SC_PASTE), true, Action::Paste),
        cmd(icon::COPY_SIMPLE, "Duplicate", Some(SC_DUPLICATE), has_sel, Action::Duplicate),
        Item::Command { glyph: icon::TRASH, label: "Delete".into(), key: Some(KeyHint::Text(crate::shell::delete_key())), enabled: has_sel, checked: None, action: Action::Delete },
        cmd(icon::SELECTION_ALL, "Select all", Some(SC_SELECT_ALL), true, Action::SelectAll),
        Item::Separator,
        cmd(icon::PAINT_BRUSH, "Copy style", Some(SC_COPY_STYLE), has_sel, Action::CopyStyle),
        cmd(icon::PAINT_ROLLER, "Paste style", Some(SC_PASTE_STYLE), has_sel && app.style_clip.is_some(), Action::PasteStyle),
        Item::Separator,
        cmd(icon::MAGNIFYING_GLASS, "Find and replace…", Some(SC_FIND), true, Action::ShowFind),
        cmd(icon::TEXT_AA, "Check spelling…", Some(SC_SPELLING), crate::spell::available(), Action::CheckSpelling),
        cmd(icon::LINK, if linked { "Edit link…" } else { "Add link…" }, Some(SC_LINK), has_sel, Action::EditLink),
    ];
    if !native {
        edit.push(Item::Separator);
        edit.push(cmd(icon::GEAR, "Preferences…", Some(SC_PREFS), true, Action::ShowPreferences));
    }

    let insert = vec![
        cmd(icon::LAYOUT, "New slide…", Some(SC_LAYOUTS), true, Action::ShowLayouts),
        cmd(icon::SPARKLE, "New infographic from a list…", Some(SC_INFOGRAPHIC), true, Action::ShowInfographic),
        cmd(icon::SELECTION, "Empty slide from this view", Some(SC_FRAME_VIEW), true, Action::FrameFromView),
        letter(icon::FRAME_CORNERS, "Empty slide (draw it)", "F", Action::SetTool(Tool::Frame)),
        Item::Separator,
        cmd(icon::TEXT_H_ONE, TextRole::Title.label(), None, true, Action::InsertText(TextRole::Title)),
        cmd(icon::TEXT_H_TWO, TextRole::Heading.label(), None, true, Action::InsertText(TextRole::Heading)),
        cmd(icon::PARAGRAPH, TextRole::Body.label(), None, true, Action::InsertText(TextRole::Body)),
        letter(icon::TEXT_T, "Text box", "T", Action::SetTool(Tool::Text)),
        Item::Separator,
        Item::Submenu {
            glyph: icon::SHAPES,
            label: "Shape".into(),
            items: vec![
                letter(icon::SQUARE, "Rectangle", "R", Action::SetTool(Tool::Rect)),
                letter(icon::CIRCLE, "Ellipse", "O", Action::SetTool(Tool::Ellipse)),
                letter(icon::LINE_SEGMENT, "Line", "L", Action::SetTool(Tool::Line)),
                letter(icon::ARROW_UP_RIGHT, "Arrow or connector", "A", Action::SetTool(Tool::Arrow)),
            ],
        },
        cmd(icon::SMILEY, "Icon…", Some(SC_ICONS), true, Action::ShowIcons),
        Item::Separator,
        cmd(icon::TABLE, "Table…", None, true, Action::InsertTable),
        cmd(icon::CHART_BAR, "Chart…", None, true, Action::InsertChart),
        Item::Separator,
        cmd(icon::IMAGE, "Picture or SVG…", Some(SC_INSERT_IMAGE), true, Action::InsertImage),
        cmd(icon::FILM_STRIP, "Video file…", None, true, Action::InsertVideo),
        cmd(icon::YOUTUBE_LOGO, "Web video (YouTube, Vimeo, Loom)…", None, true, Action::InsertWebVideo),
        cmd(icon::SPEAKER_HIGH, "Sound clip…", None, true, Action::InsertAudio),
    ];

    // What is done to objects once they are on the canvas, and to the slides as a whole.
    let arrange = vec![
        cmd(icon::SELECTION_PLUS, "Group", Some(SC_GROUP), can_group, Action::Group),
        cmd(icon::SELECTION_SLASH, "Ungroup", Some(SC_UNGROUP), can_ungroup, Action::Ungroup),
        Item::Separator,
        cmd(icon::ARROW_LINE_UP, "Bring to front", Some(SC_FRONT), has_sel, Action::BringToFront),
        cmd(icon::ARROW_LINE_DOWN, "Send to back", Some(SC_BACK), has_sel, Action::SendToBack),
        Item::Separator,
        Item::Submenu {
            glyph: icon::ALIGN_LEFT,
            label: "Align and distribute".into(),
            items: ALIGN_OPS.iter().map(|(glyph, name, op)| cmd(glyph, name, None, align_enabled(*op, n), Action::Align(*op))).collect(),
        },
        Item::Separator,
        cmd(icon::PATH, "Arrange slides…", None, has_slides, Action::ShowArrange),
    ];

    let pref = ctx.options(|o| o.theme_preference);
    let appearance = [(ThemePreference::Light, "Light"), (ThemePreference::Dark, "Dark"), (ThemePreference::System, "Match the system")]
        .into_iter()
        .map(|(t, label)| check(label, None, pref == t, Action::SetTheme(t)))
        .collect();
    let view = vec![
        cmd(icon::CORNERS_OUT, "Fit everything", Some(SC_FIT_ALL), true, Action::FitAll),
        cmd(icon::MAGNIFYING_GLASS_PLUS, "Zoom to selection", Some(SC_FIT_SELECTION), has_sel, Action::FitSelection),
        cmd(icon::ARROWS_CLOCKWISE, "Reset view", Some(SC_RESET_VIEW), true, Action::ResetView),
        Item::Separator,
        check("Grid", Some(KeyHint::Text("G")), app.show_grid, Action::ToggleGrid),
        check("Slide outlines", None, app.show_frames, Action::ToggleFrameOutlines),
        check("Trackpad mode", None, app.scroll_pans, Action::ToggleTrackpad),
        Item::Separator,
        check("Path strip", None, app.show_slides, Action::ToggleSlides),
        check("Side panel", None, app.show_inspector, Action::ToggleInspector),
        check("Design check", None, app.design_check.open, Action::ToggleDesignCheck),
        Item::Separator,
        Item::Submenu { glyph: icon::CIRCLE_HALF, label: "Appearance".into(), items: appearance },
    ];

    let mut help = vec![
        cmd(icon::QUESTION, "Keyboard shortcuts", Some(SHOWN_HELP), true, Action::ToggleShortcuts),
        cmd(icon::COMPASS, "Take the tour", None, true, Action::StartTour),
    ];
    if !native {
        help.push(Item::Separator);
        help.push(cmd(icon::ARROWS_CLOCKWISE, "Check for updates…", None, true, Action::CheckForUpdates));
        help.push(cmd(icon::INFO, "About GlideDeck", None, true, Action::ShowAbout));
    }

    let mut all = vec![
        Menu { title: "File", items: file },
        Menu { title: "Edit", items: edit },
        Menu { title: "Insert", items: insert },
        Menu { title: "Arrange", items: arrange },
        Menu { title: "View", items: view },
    ];
    if native {
        all.push(Menu { title: "Present", items: present_items(has_slides) });
    }
    all.push(Menu { title: "Help", items: help });
    all
}

/// Shows menu items inside an open egui menu; chosen commands go to `out`.
pub fn show_items(ui: &mut egui::Ui, items: &[Item], out: &mut Vec<Action>) {
    let ctx = ui.ctx().clone();
    theme::menu_frame(ui);
    for item in items {
        match item {
            Item::Separator => theme::menu_separator(ui),
            Item::Submenu { glyph, label, items } => theme::menu_submenu(ui, glyph, label, |ui| show_items(ui, items, out)),
            Item::Command { glyph, label, key, enabled, checked, action } => {
                let key = match key {
                    Some(KeyHint::Shortcut(s)) => Some(crate::shell::key_text(&ctx, s)),
                    Some(KeyHint::Text(t)) => Some((*t).to_owned()),
                    None => None,
                };
                let chosen = match checked {
                    Some(on) => theme::menu_check(ui, label, key.as_deref(), *on),
                    None => theme::menu_row(ui, glyph, label, key.as_deref(), *enabled),
                };
                if chosen.clicked() {
                    out.push(action.clone());
                }
            }
        }
    }
}
