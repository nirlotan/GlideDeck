//! The window around the canvas: the top bar with its menus and command
//! search, the tool rail on the left, the Slide / Design / Animate panel on
//! the right, and the shortcut sheet. The path strip lives in `slides.rs`.

use crate::app::*;
use crate::design::AlignOp;
use crate::inspector::card;
use crate::theme::{self, icon};
use eframe::egui::{self, Align, Color32, Key, Layout, RichText, Sense, ThemePreference};
use glide_core::{Easing, ElementKind, TextRole, TransitionStyle};

/// The three tabs of the right-hand panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideTab {
    /// The current stop on the path: camera move, animations and notes.
    Slide,
    /// Properties of the selection, and the deck's theme, fonts and background.
    Design,
    /// In-slide animations.
    Animate,
}

impl SideTab {
    pub const ALL: [SideTab; 3] = [SideTab::Slide, SideTab::Design, SideTab::Animate];

    pub fn label(self) -> &'static str {
        match self {
            SideTab::Slide => "Slide",
            SideTab::Design => "Design",
            SideTab::Animate => "Animate",
        }
    }
}

pub fn easing_name(e: Easing) -> &'static str {
    match e {
        Easing::Linear => "Linear",
        Easing::EaseInOutSine => "Gentle",
        Easing::EaseInOutCubic => "Smooth",
        Easing::EaseInOutQuint => "Dramatic",
        Easing::EaseOutExpo => "Snappy",
    }
}

// --- small widgets ----------------------------------------------------------------------

/// A square icon-only button, named for screen readers and tests.
pub(crate) fn icon_button(ui: &mut egui::Ui, glyph: &str, label: &str, active: bool, enabled: bool, side: f32) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(side, side), if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let hovered = enabled && resp.hovered();
    let fill = if active {
        p.accent_soft
    } else if hovered {
        ui.visuals().widgets.hovered.bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 8, fill);
    let fg = if !enabled {
        p.text_muted.gamma_multiply(0.5)
    } else if active {
        p.accent
    } else {
        p.text
    };
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph, egui::FontId::proportional(side * 0.46), fg);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A full-width button with an icon, named exactly `label`.
pub(crate) fn wide_button(ui: &mut egui::Ui, glyph: &str, label: &str, primary: bool, enabled: bool) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let hovered = enabled && resp.hovered();
    let (fill, fg) = match (primary, enabled) {
        (true, true) => (if hovered { p.accent.gamma_multiply(0.9) } else { p.accent }, p.on_accent),
        (false, true) => (if hovered { ui.visuals().widgets.hovered.bg_fill } else { p.surface }, p.text),
        (_, false) => (p.surface, p.text_muted.gamma_multiply(0.55)),
    };
    ui.painter().rect_filled(rect, 7, fill);
    if !primary {
        ui.painter().rect_stroke(rect, 7, egui::Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
    }
    let font = theme::semibold(12.5);
    let text = format!("{glyph}  {label}");
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, font, fg);
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A menu row: icon, text and an optional shortcut. Returns true when chosen.
fn menu_item(ui: &mut egui::Ui, glyph: &str, text: &str, shortcut: Option<String>, enabled: bool) -> bool {
    let mut b = egui::Button::new(format!("{glyph}   {text}"));
    if let Some(sc) = shortcut {
        b = b.shortcut_text(sc);
    }
    let clicked = ui.add_enabled(enabled, b).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// A shortcut as this OS writes it: Ctrl+Shift+L on Windows, the modifier symbols on macOS,
/// where the Enter key is also called Return.
pub fn key_text(ctx: &egui::Context, s: &egui::KeyboardShortcut) -> String {
    // Keys are shown as the keyboard prints them, not by their names.
    let text = ctx.format_shortcut(s).replace("CloseBracket", "]").replace("OpenBracket", "[").replace("Comma", ",").replace("Period", ".").replace("Slash", "/");
    if MAC { text.replace("Enter", "Return") } else { text }
}

/// The Alt key, which a Mac keyboard calls Option.
pub fn alt_key() -> &'static str {
    if MAC { "Option" } else { "Alt" }
}

/// The key that deletes the selection, as the keyboard labels it. Both Delete and Backspace work.
pub fn delete_key() -> &'static str {
    if MAC { "Delete" } else { "Del" }
}

/// A top-bar menu title: flat until hovered.
fn bar_menu(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        w.inactive.bg_fill = Color32::TRANSPARENT;
        ui.menu_button(RichText::new(title).size(13.0), |ui| {
            ui.set_min_width(230.0);
            add(ui)
        });
    });
}

// --- top bar ----------------------------------------------------------------------------

pub fn top_bar(app: &mut GlideDeckApp, ui: &mut egui::Ui) -> Vec<Action> {
    let mut out = Vec::new();
    let p = theme::palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.set_height(30.0);
        ui.spacing_mut().item_spacing.x = 2.0;

        // Logo mark and name.
        let (mark, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), Sense::hover());
        let (graphite, yellow) = (Color32::from_rgb(0x0F, 0x11, 0x13), Color32::from_rgb(0xFF, 0xD2, 0x3F));
        ui.painter().rect_filled(mark, 7, graphite);
        ui.painter().circle_filled(mark.center(), 7.5, yellow);
        ui.painter().circle_filled(mark.center(), 3.8, graphite);
        ui.painter().circle_filled(mark.center(), 1.5, yellow);
        ui.add_space(8.0);
        // The menus sit here, unless the OS shows them at the top of the screen (macOS).
        if !app.native_menu.active() {
            let ctx = ui.ctx().clone();
            for menu in crate::menus::menus(app, &ctx, false) {
                bar_menu(ui, menu.title, |ui| crate::menus::show_items(ui, &menu.items, &mut out));
            }
        }
        ui.add_space(10.0);

        let mut state = String::new();
        if app.autosave.enabled && app.path.is_some() {
            state = if app.is_dirty() { "  ·  Saving…".into() } else { "  ·  Saved".into() };
        } else if app.is_dirty() {
            state = "  ·  Edited".into();
        }
        ui.add(egui::Label::new(RichText::new(format!("{}{state}", app.display_name())).size(12.5).color(p.text_muted)).truncate());

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let has_path = !app.doc.path.is_empty();

            // Present, with the other ways to start the show behind the caret.
            ui.scope(|ui| {
                let w = &mut ui.visuals_mut().widgets;
                w.inactive.weak_bg_fill = Color32::TRANSPARENT;
                ui.menu_button(RichText::new(icon::CARET_DOWN).size(12.0), |ui| {
                    ui.set_min_width(230.0);
                    crate::menus::show_items(ui, &crate::menus::present_items(has_path), &mut out);
                })
                .response
                .on_hover_text("More ways to present");
            });
            let present = egui::Button::new(RichText::new(format!("{}  Present", icon::PLAY)).color(p.on_accent).font(theme::semibold(13.0)))
                .fill(p.accent)
                .corner_radius(8)
                .min_size(egui::vec2(100.0, 30.0));
            if ui
                .add_enabled(has_path, present)
                .on_hover_text(format!("Present from the start ({})", key_text(ui.ctx(), &SHOWN_PRESENT)))
                .on_disabled_hover_text("Add a slide first")
                .clicked()
            {
                out.push(Action::Present { from_start: true });
            }

            // Export: every file the deck can be saved as for others.
            ui.menu_button(RichText::new(format!("{}  Export", icon::EXPORT)).size(13.0), |ui| {
                ui.set_min_width(250.0);
                crate::menus::show_items(ui, &crate::menus::export_items(has_path), &mut out);
            })
            .response
            .on_hover_text("Export a web page, PowerPoint, PDF or PNG");
            ui.add_space(4.0);

            let ctx = ui.ctx().clone();
            if icon_button(ui, icon::ARROW_CLOCKWISE, "Redo", false, app.history.can_redo(), 30.0).on_hover_text(format!("Redo ({})", key_text(&ctx, &SHOWN_REDO))).clicked() {
                out.push(Action::Redo);
            }
            if icon_button(ui, icon::ARROW_COUNTER_CLOCKWISE, "Undo", false, app.history.can_undo() || app.history.has_pending(&app.doc), 30.0)
                .on_hover_text(format!("Undo ({})", key_text(&ctx, &SC_UNDO)))
                .clicked()
            {
                out.push(Action::Undo);
            }

            // Command search, centered in what is left.
            let avail = ui.available_width();
            let w = (avail - 24.0).clamp(0.0, 340.0);
            if w > 120.0 {
                ui.add_space(((avail - w) * 0.5).max(0.0));
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 30.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Search or run a command"));
                ui.painter().rect_filled(rect, 8, p.surface_alt);
                let stroke = if resp.hovered() { p.accent.gamma_multiply(0.7) } else { p.border };
                ui.painter().rect_stroke(rect, 8, egui::Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
                ui.painter().text(rect.left_center() + egui::vec2(11.0, 0.0), egui::Align2::LEFT_CENTER, icon::MAGNIFYING_GLASS, egui::FontId::proportional(14.0), p.text_muted);
                ui.painter().text(rect.left_center() + egui::vec2(33.0, 0.0), egui::Align2::LEFT_CENTER, "Search or run a command", egui::FontId::proportional(12.5), p.text_muted);
                let key = ui.ctx().format_shortcut(&SC_PALETTE);
                ui.painter().text(rect.right_center() - egui::vec2(10.0, 0.0), egui::Align2::RIGHT_CENTER, key, egui::FontId::proportional(11.0), p.text_muted);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    out.push(Action::OpenPalette);
                }
            }
        });
    });
    out
}

use crate::menus::{align_enabled, ALIGN_OPS};

// --- tool rail --------------------------------------------------------------------------

/// The width of the tool rail: room for a word under each icon.
pub const RAIL_WIDTH: f32 = 80.0;

/// A tool-rail button: an icon with its name underneath. `label` is the name
/// screen readers and tests use.
fn rail_button(ui: &mut egui::Ui, glyph: &str, caption: &str, label: &str, active: bool) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(RAIL_WIDTH - 16.0, 44.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let fill = if active {
        p.accent_soft
    } else if resp.hovered() {
        ui.visuals().widgets.hovered.bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 8, fill);
    let fg = if active { p.accent } else { p.text };
    ui.painter().text(rect.center_top() + egui::vec2(0.0, 15.0), egui::Align2::CENTER_CENTER, glyph, egui::FontId::proportional(19.0), fg);
    let caption_color = if active { p.accent } else { p.text_muted };
    ui.painter().text(rect.center_bottom() - egui::vec2(0.0, 9.0), egui::Align2::CENTER_CENTER, caption, egui::FontId::proportional(10.5), caption_color);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn tool_rail(app: &mut GlideDeckApp, ui: &mut egui::Ui) -> Vec<Action> {
    let mut out = Vec::new();
    let p = theme::palette(ui.ctx());
    let divider = |ui: &mut egui::Ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(RAIL_WIDTH - 16.0, 9.0), Sense::hover());
        ui.painter().hline(rect.x_range().shrink(10.0), rect.center().y, egui::Stroke::new(1.0, p.border));
    };
    egui::ScrollArea::vertical().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let ctx = ui.ctx().clone();
        // Select and move around.
        for t in [Tool::Select, Tool::Hand] {
            if rail_button(ui, t.icon(), t.label(), t.label(), app.tool == t).on_hover_text(format!("{} ({:?})", t.label(), t.key())).clicked() {
                out.push(Action::SetTool(t));
            }
        }
        divider(ui);
        // Slides.
        if rail_button(ui, icon::FRAME_CORNERS, "Slide", "Add a slide", app.show_layouts || app.tool == Tool::Frame)
            .on_hover_text(format!("New slide: a layout, or an infographic from your list ({}). Press F to draw one.", key_text(&ctx, &SC_LAYOUTS)))
            .clicked()
        {
            out.push(Action::ShowLayouts);
        }
        divider(ui);
        // Things to draw.
        if rail_button(ui, icon::TEXT_T, "Text", "Text", app.tool == Tool::Text).on_hover_text("Text: click to type, drag for a wrapping box (T)").clicked() {
            out.push(Action::SetTool(Tool::Text));
        }
        for (t, caption, tip) in [
            (Tool::Rect, "Box", "Rectangle: drag to draw (R)"),
            (Tool::Ellipse, "Ellipse", "Ellipse: drag to draw (O)"),
            (Tool::Line, "Line", "Line: drag to draw (L)"),
            (Tool::Arrow, "Arrow", "Arrow: drag to draw; start or end on an object to connect it (A)"),
        ] {
            if rail_button(ui, t.icon(), caption, t.label(), app.tool == t).on_hover_text(tip).clicked() {
                out.push(Action::SetTool(t));
            }
        }
        if rail_button(ui, icon::SHAPES, "Icons", "Icons", app.icon_picker.open).on_hover_text(format!("1,500 vector icons ({})", key_text(&ctx, &SC_ICONS))).clicked() {
            out.push(Action::ShowIcons);
        }
        divider(ui);
        // Media.
        if rail_button(ui, icon::IMAGE, "Picture", "Picture", false).on_hover_text(format!("Picture or SVG from this computer ({})", key_text(&ctx, &SC_INSERT_IMAGE))).clicked() {
            out.push(Action::InsertImage);
        }
        let video = rail_button(ui, icon::FILM_STRIP, "Video", "Video", app.web_video_dialog.open).on_hover_text("Video: a file, or a YouTube, Vimeo or Loom link");
        egui::Popup::menu(&video).show(|ui| {
            ui.set_min_width(220.0);
            if menu_item(ui, icon::FILM_STRIP, "Video file…", None, true) {
                out.push(Action::InsertVideo);
            }
            if menu_item(ui, icon::YOUTUBE_LOGO, "Web video link…", None, true) {
                out.push(Action::InsertWebVideo);
            }
            if menu_item(ui, icon::SPEAKER_HIGH, "Sound clip…", None, true) {
                out.push(Action::InsertAudio);
            }
        });
    });
    out
}

// --- side panel -------------------------------------------------------------------------

pub fn side_panel(app: &mut GlideDeckApp, ui: &mut egui::Ui) -> Vec<Action> {
    let mut out = Vec::new();
    let p = theme::palette(ui.ctx());

    // The three tabs, as one segmented control.
    egui::Frame::new().fill(p.surface_alt).corner_radius(9).inner_margin(egui::Margin::same(3)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let w = (ui.available_width() - 4.0) / 3.0;
            for tab in SideTab::ALL {
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 26.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tab.label()));
                let on = app.side_tab == tab;
                if on {
                    ui.painter().rect_filled(rect, 7, p.surface);
                    ui.painter().rect_stroke(rect, 7, egui::Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
                }
                let (font, color) = if on {
                    (theme::semibold(12.5), p.accent)
                } else {
                    (egui::FontId::proportional(12.5), if resp.hovered() { p.text } else { p.text_muted })
                };
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, tab.label(), font, color);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.side_tab = tab;
                }
            }
        });
    });
    ui.add_space(8.0);

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match app.side_tab {
        SideTab::Slide => slide_tab(app, ui, &mut out),
        SideTab::Design => design_tab(app, ui, &mut out),
        SideTab::Animate => crate::anim_ui::animate_panel(app, ui, &mut out),
    });
    out
}

fn slide_tab(app: &mut GlideDeckApp, ui: &mut egui::Ui, out: &mut Vec<Action>) {
    let p = theme::palette(ui.ctx());
    let Some(index) = app.current_step.filter(|i| *i < app.doc.path.len()) else {
        card(ui, "Slide", |ui| {
            ui.label(RichText::new("Pick a slide in the strip below, or add the first one.").color(p.text_muted));
            ui.add_space(6.0);
            if wide_button(ui, icon::PLUS, "New slide…", true, true).clicked() {
                out.push(Action::ShowLayouts);
            }
        });
        return;
    };
    let name = app.doc.step_frame(index).map(|f| f.display_name()).unwrap_or_else(|| "Missing frame".into());
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{}", index + 1)).font(theme::semibold(15.0)).color(p.accent));
        ui.add(egui::Label::new(RichText::new(name).font(theme::semibold(15.0))).truncate());
    });
    ui.label(RichText::new(format!("Slide {} of {}", index + 1, app.doc.path.len())).size(11.5).color(p.text_muted));
    ui.add_space(8.0);

    let mut t = app.doc.path[index].transition;
    let mut apply_all = false;
    card(ui, "Camera move into this slide", |ui| {
        let how = if index == 0 {
            "How the camera arrives when the show opens on this slide.".to_owned()
        } else {
            format!("How the camera travels between slide {index} and this one.")
        };
        ui.label(RichText::new(how).size(11.5).color(p.text_muted));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            for style in TransitionStyle::ALL {
                let text = RichText::new(format!("{}  {}", theme::transition_icon(style), style.label())).size(12.5);
                if ui.add(egui::Button::selectable(t.style == style, text)).on_hover_text(style.description()).clicked() {
                    t.style = style;
                }
            }
        });
        ui.add_space(6.0);
        egui::Grid::new("camera-move").num_columns(2).spacing([10.0, 7.0]).min_col_width(64.0).show(ui, |ui| {
            ui.label(RichText::new("Duration").color(p.text_muted));
            ui.add(egui::Slider::new(&mut t.duration, 0.2..=5.0).suffix(" s").fixed_decimals(1));
            ui.end_row();
            ui.label(RichText::new("Easing").color(p.text_muted));
            egui::ComboBox::from_id_salt("easing").selected_text(easing_name(t.easing)).show_ui(ui, |ui| {
                for e in [Easing::EaseInOutCubic, Easing::EaseInOutSine, Easing::EaseInOutQuint, Easing::EaseOutExpo, Easing::Linear] {
                    ui.selectable_value(&mut t.easing, e, easing_name(e));
                }
            });
            ui.end_row();
        });
        ui.add_space(4.0);
        apply_all = ui.button(format!("{}  Use for every slide", icon::SQUARES_FOUR)).on_hover_text("Give all slides this camera move, duration and easing").clicked();
    });
    if apply_all {
        for s in &mut app.doc.path {
            s.transition = t;
        }
    } else {
        app.doc.path[index].transition = t;
    }

    crate::anim_ui::slide_card(app, ui, index, out);

    card(ui, "Speaker notes", |ui| {
        crate::bidi::multiline(ui, "speaker-notes", &mut app.doc.path[index].notes, |e| {
            e.hint_text("What to say, numbers to mention, a reminder to pause…").desired_rows(5).desired_width(f32::INFINITY)
        });
        let presenter = key_text(ui.ctx(), &SHOWN_PRESENTER);
        ui.label(RichText::new(format!("Speaker notes show only to you, in presenter view ({presenter}). # heading, - bullet, **bold**")).size(11.0).color(p.text_muted));
    });
}

fn design_tab(app: &mut GlideDeckApp, ui: &mut egui::Ui, out: &mut Vec<Action>) {
    if app.selection.is_empty() {
        deck_design(app, ui, out);
    } else {
        crate::inspector::selection_cards(app, ui, out);
        egui::CollapsingHeader::new(RichText::new(format!("{}  Deck theme and fonts", icon::PALETTE)).font(theme::semibold(13.0)))
            .default_open(false)
            .show(ui, |ui| deck_design(app, ui, out));
    }
    crate::inspector::layers(app, ui);
}

/// Deck-wide design: title, theme, fonts, background and the design check.
fn deck_design(app: &mut GlideDeckApp, ui: &mut egui::Ui, out: &mut Vec<Action>) {
    let p = theme::palette(ui.ctx());
    card(ui, "Presentation", |ui| {
        crate::bidi::singleline(ui, "doc-title", &mut app.doc.title, |e| e.hint_text("Untitled").desired_width(f32::INFINITY));
    });

    card(ui, "Theme", |ui| {
        let themes = glide_core::theme::builtin_themes();
        let current = app.doc.theme.as_ref().map(|t| t.name.clone()).unwrap_or_else(|| "Paper".into());
        // The house style first, then the rest of the gallery.
        let house = [glide_core::theme::HOUSE_DARK, glide_core::theme::HOUSE_LIGHT];
        let mut order: Vec<usize> = (0..themes.len()).collect();
        order.sort_by_key(|i| !house.contains(&themes[*i].name.as_str()));
        let cols = 3;
        let w = ((ui.available_width() - 8.0 * (cols as f32 - 1.0)) / cols as f32).floor();
        egui::Grid::new("themes").num_columns(cols).spacing([8.0, 8.0]).show(ui, |ui| {
            for (k, i) in order.into_iter().enumerate() {
                let t = &themes[i];
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if crate::galleries::theme_card(ui, t, t.name == current, egui::vec2(w, (w * 0.6).round())).clicked() {
                        out.push(Action::ApplyTheme(i));
                    }
                    ui.label(RichText::new(&t.name).size(11.0).color(if t.name == current { p.accent } else { p.text_muted }));
                });
                if k % cols == cols - 1 {
                    ui.end_row();
                }
            }
        });
    });

    card(ui, "Fonts", |ui| {
        let mut theme = app.theme();
        let used = crate::fontpick::used_families(&app.doc);
        let (mut heading, mut body) = (theme.heading_font.clone(), theme.body_font.clone());
        let mut add = false;
        egui::Grid::new("deck-fonts").num_columns(2).spacing([10.0, 7.0]).min_col_width(64.0).show(ui, |ui| {
            ui.label(RichText::new("Headings").color(p.text_muted));
            add |= crate::fontpick::font_picker(ui, &mut app.renderer.text, "heading-font", &mut heading, &used, 150.0).add_file;
            ui.end_row();
            ui.label(RichText::new("Body").color(p.text_muted));
            add |= crate::fontpick::font_picker(ui, &mut app.renderer.text, "body-font", &mut body, &used, 150.0).add_file;
            ui.end_row();
        });
        if add {
            let ctx = ui.ctx().clone();
            if let Some(f) = crate::fontpick::add_font_file(app, &ctx) {
                heading = f;
            }
        }
        if heading != theme.heading_font || body != theme.body_font {
            theme.heading_font = heading;
            theme.body_font = body;
            // Restyles text by role (titles and headings use the heading font).
            glide_core::theme::apply_theme(&mut app.doc, &theme);
        }
    });

    card(ui, "Canvas background", |ui| {
        ui.horizontal(|ui| {
            ui.color_edit_button_srgba_unmultiplied(&mut app.doc.background.0);
            let mut gradient = app.doc.background_to.is_some();
            if ui.checkbox(&mut gradient, "Gradient").changed() {
                app.doc.background_to = gradient.then(|| {
                    let b = app.doc.background;
                    let f = |v: u8| v.saturating_sub(18);
                    glide_core::Color::rgb(f(b.r()), f(b.g()), b.b().saturating_add(10))
                });
            }
            if let Some(to) = &mut app.doc.background_to {
                ui.color_edit_button_srgba_unmultiplied(&mut to.0);
            }
        });
    });

    card(ui, "Slide numbers and footer", |ui| {
        ui.checkbox(&mut app.doc.footer.numbers, "Number the slides").on_hover_text("A small number in the bottom right corner of every slide");
        ui.add_space(2.0);
        crate::bidi::singleline(ui, "footer-text", &mut app.doc.footer.text, |e| e.hint_text("Footer text, such as your name or the date").desired_width(f32::INFINITY));
        ui.label(RichText::new("Shown on every slide here, in the show and in every export.").size(11.0).color(p.text_muted));
    });

    crate::galleries::refresh_design_check(app);
    let count = app.design_check.issues.len();
    card(ui, "Review", |ui| {
        let label = match count {
            0 => "Design check".to_owned(),
            1 => "Design check: 1 issue".to_owned(),
            n => format!("Design check: {n} issues"),
        };
        if ui
            .button(format!("{}  {label}", icon::SEAL_CHECK))
            .on_hover_text("Contrast, readability, empty slides, missing media and font consistency")
            .clicked()
        {
            out.push(Action::ToggleDesignCheck);
        }
    });
}

// --- command search ---------------------------------------------------------------------

/// The command search: type a few letters, pick a command or a slide.
#[derive(Default)]
pub struct CommandPalette {
    pub open: bool,
    pub query: String,
    selected: usize,
    /// Focus the field on the first frame after opening.
    focus: bool,
}

impl CommandPalette {
    pub fn show(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.focus = true;
    }
}

struct Command {
    glyph: &'static str,
    label: String,
    /// Extra words the search also matches.
    keywords: String,
    shortcut: Option<String>,
    action: Action,
}

fn commands(app: &GlideDeckApp, ctx: &egui::Context) -> Vec<Command> {
    let sc = |s: &egui::KeyboardShortcut| Some(ctx.format_shortcut(s));
    let mut v: Vec<Command> = Vec::new();
    let mut add = |glyph: &'static str, label: &str, keywords: &str, shortcut: Option<String>, action: Action| {
        v.push(Command { glyph, label: label.to_owned(), keywords: keywords.to_owned(), shortcut, action });
    };
    add(icon::PLAY, "Present from the start", "show play slideshow", sc(&SHOWN_PRESENT), Action::Present { from_start: true });
    add(icon::MONITOR_PLAY, "Present from this slide", "show play", sc(&SHOWN_PRESENT_HERE), Action::Present { from_start: false });
    add(icon::PRESENTATION_CHART, "Presenter view", "notes timer", sc(&SHOWN_PRESENTER), Action::PresenterView { from_start: false });
    add(icon::SELECTION, "Empty slide from this view", "new frame add", sc(&SC_FRAME_VIEW), Action::FrameFromView);
    add(icon::FRAME_CORNERS, "Draw an empty slide", "new frame tool", Some("F".into()), Action::SetTool(Tool::Frame));
    add(icon::LAYOUT, "New slide", "layouts insert add", sc(&SC_LAYOUTS), Action::ShowLayouts);
    add(icon::SPARKLE, "New infographic from a list", "make bullets smartart visual style layout slide", sc(&SC_INFOGRAPHIC), Action::ShowInfographic);
    add(icon::SPARKLE, "Turn selection into an infographic, or change its style", "bullets list restyle smartart convert", None, Action::EditInfographic);
    add(icon::PATH, "Arrange slides (spiral, orbits, carousel…)", "path rearrange tree tunnel", None, Action::ShowArrange);
    add(icon::SQUARES_FOUR, "New from a template", "templates start", None, Action::ShowTemplates);
    add(icon::TEXT_H_ONE, "Insert a title", "text heading", None, Action::InsertText(TextRole::Title));
    add(icon::TEXT_H_TWO, "Insert a heading", "text", None, Action::InsertText(TextRole::Heading));
    add(icon::PARAGRAPH, "Insert body text", "text paragraph", None, Action::InsertText(TextRole::Body));
    add(icon::TEXT_T, "Text box tool", "type", Some("T".into()), Action::SetTool(Tool::Text));
    add(icon::SQUARE, "Rectangle tool", "shape box", Some("R".into()), Action::SetTool(Tool::Rect));
    add(icon::CIRCLE, "Ellipse tool", "shape circle oval", Some("O".into()), Action::SetTool(Tool::Ellipse));
    add(icon::LINE_SEGMENT, "Line tool", "shape stroke rule", Some("L".into()), Action::SetTool(Tool::Line));
    add(icon::ARROW_UP_RIGHT, "Arrow tool", "shape connector connect", Some("A".into()), Action::SetTool(Tool::Arrow));
    add(icon::SHAPES, "Insert an icon", "icons library", sc(&SC_ICONS), Action::ShowIcons);
    add(icon::TABLE, "Insert a table", "grid rows columns cells", None, Action::InsertTable);
    add(icon::CHART_BAR, "Insert a chart", "graph bars columns line data", None, Action::InsertChart);
    add(icon::SPEAKER_HIGH, "Insert a sound clip", "audio music mp3", None, Action::InsertAudio);
    add(icon::IMAGE, "Insert a picture or SVG", "image photo", sc(&SC_INSERT_IMAGE), Action::InsertImage);
    add(icon::FILM_STRIP, "Insert a video file", "movie mp4", None, Action::InsertVideo);
    add(icon::YOUTUBE_LOGO, "Insert a web video", "youtube vimeo loom link", None, Action::InsertWebVideo);
    add(icon::MAGIC_WAND, "Auto-animate this slide", "animation builds", None, Action::AutoAnimate { all: false });
    add(icon::SPARKLE, "Auto-animate every slide", "animation builds all", None, Action::AutoAnimate { all: true });
    add(icon::PLAY_CIRCLE, "Preview this slide's animations", "animation", None, Action::PreviewAnimations);
    add(icon::SEAL_CHECK, "Design check", "contrast review readability", None, Action::ToggleDesignCheck);
    for (i, t) in glide_core::theme::builtin_themes().iter().enumerate() {
        add(icon::PALETTE, &format!("Theme: {}", t.name), "colors design look", None, Action::ApplyTheme(i));
    }
    add(icon::FILE_PLUS, "New presentation", "file blank", sc(&SC_NEW), Action::New);
    add(icon::FOLDER_OPEN, "Open…", "file", sc(&SC_OPEN), Action::Open);
    add(icon::FILE_PPT, "Import PowerPoint…", "pptx file", None, Action::ImportPptx);
    add(icon::FLOPPY_DISK, "Save", "file", sc(&SC_SAVE), Action::Save);
    add(icon::FLOPPY_DISK, "Save As…", "file", sc(&SC_SAVE_AS), Action::SaveAs);
    add(icon::FILE_HTML, "Export a web page (HTML)", "share browser", None, Action::ExportHtml);
    add(icon::FILE_PPT, "Export PowerPoint (Morph)", "share pptx", None, Action::ExportPptx);
    add(icon::FILE_PDF, "Export PDF", "share print", None, Action::ExportPdf);
    add(icon::FILE_IMAGE, "Export this view as PNG", "share image screenshot", None, Action::ExportPng);
    add(icon::ARROW_COUNTER_CLOCKWISE, "Undo", "", sc(&SC_UNDO), Action::Undo);
    add(icon::ARROW_CLOCKWISE, "Redo", "", sc(&SHOWN_REDO), Action::Redo);
    add(icon::COPY_SIMPLE, "Duplicate selection", "copy", sc(&SC_DUPLICATE), Action::Duplicate);
    add(icon::TRASH, "Delete selection", "remove", Some(delete_key().into()), Action::Delete);
    add(icon::SELECTION_ALL, "Select all", "", sc(&SC_SELECT_ALL), Action::SelectAll);
    add(icon::SELECTION_PLUS, "Group selection", "together", sc(&SC_GROUP), Action::Group);
    add(icon::SELECTION_SLASH, "Ungroup selection", "apart", sc(&SC_UNGROUP), Action::Ungroup);
    add(icon::PAINT_BRUSH, "Copy style", "format painter look", sc(&SC_COPY_STYLE), Action::CopyStyle);
    add(icon::PAINT_ROLLER, "Paste style", "format painter look", sc(&SC_PASTE_STYLE), Action::PasteStyle);
    add(icon::LINK, "Add or edit a link", "hyperlink url web", sc(&SC_LINK), Action::EditLink);
    add(icon::MAGNIFYING_GLASS, "Find and replace", "search text", sc(&SC_FIND), Action::ShowFind);
    add(icon::TEXT_AA, "Check spelling", "spell typo proofread", sc(&SC_SPELLING), Action::CheckSpelling);
    add(icon::TABLE, "Edit table or chart data", "rows columns values", None, Action::EditSmart);
    add(icon::ARROW_LINE_UP, "Bring to front", "order layer", sc(&SC_FRONT), Action::BringToFront);
    add(icon::ARROW_LINE_DOWN, "Send to back", "order layer", sc(&SC_BACK), Action::SendToBack);
    for (glyph, name, op) in ALIGN_OPS {
        add(glyph, name, "arrange", None, Action::Align(op));
    }
    add(icon::CORNERS_OUT, "Fit everything in view", "zoom overview", sc(&SC_FIT_ALL), Action::FitAll);
    add(icon::MAGNIFYING_GLASS_PLUS, "Zoom to selection", "", sc(&SC_FIT_SELECTION), Action::FitSelection);
    add(icon::ARROWS_CLOCKWISE, "Reset view", "zoom", sc(&SC_RESET_VIEW), Action::ResetView);
    add(icon::DOTS_NINE, "Toggle grid", "view", Some("G".into()), Action::ToggleGrid);
    add(icon::FRAME_CORNERS, "Toggle slide outlines", "view frame", None, Action::ToggleFrameOutlines);
    add(icon::SLIDESHOW, "Toggle the path strip", "view panel slides", None, Action::ToggleSlides);
    add(icon::SIDEBAR_SIMPLE, "Toggle the side panel", "view properties", None, Action::ToggleInspector);
    add(icon::NOTE, "Speaker notes", "write notes", None, Action::ToggleNotes);
    add(icon::SUN, "Light theme", "appearance color scheme", None, Action::SetTheme(ThemePreference::Light));
    add(icon::MOON, "Dark theme", "appearance color scheme", None, Action::SetTheme(ThemePreference::Dark));
    add(icon::CIRCLE_HALF, "Match the system theme", "appearance", None, Action::SetTheme(ThemePreference::System));
    add(icon::GEAR, if MAC { "Settings" } else { "Preferences" }, "options autosave trackpad theme settings preferences", sc(&SC_PREFS), Action::ShowPreferences);
    add(icon::HAND, "Toggle trackpad mode", "scroll pan zoom mouse", None, Action::ToggleTrackpad);
    add(icon::COMPASS, "Take the tour", "help guide learn first", None, Action::StartTour);
    add(icon::QUESTION, "Keyboard shortcuts", "help keys", sc(&SHOWN_HELP), Action::ToggleShortcuts);
    add(icon::INFO, "About GlideDeck", "version help", None, Action::ShowAbout);
    add(icon::ARROWS_CLOCKWISE, "Check for updates", "version", None, Action::CheckForUpdates);

    // Slides, found by their name or by the text on them.
    for i in 0..app.doc.path.len() {
        let Some(frame) = app.doc.step_frame(i) else { continue };
        let label = format!("Go to slide {}: {}", i + 1, frame.display_name());
        v.push(Command { glyph: icon::SLIDESHOW, label, keywords: slide_text(&app.doc, frame), shortcut: None, action: Action::GoToStep(i) });
    }
    v
}

/// The text of everything that sits inside a frame.
fn slide_text(doc: &glide_core::Document, frame: &glide_core::Element) -> String {
    let size = frame.kind.intrinsic_size().unwrap_or_default();
    let inv = frame.transform.affine().inverse();
    let mut out = String::new();
    for el in &doc.elements {
        let ElementKind::Text(t) = &el.kind else { continue };
        let local = inv.transform_point2(el.transform.position());
        if local.x.abs() <= size.x * 0.5 && local.y.abs() <= size.y * 0.5 {
            out.push_str(&t.content);
            out.push(' ');
        }
    }
    out
}

/// Every word of the query must appear in the label or keywords. Label
/// matches rank first, then matches at the start of a word.
fn score(cmd: &Command, words: &[String]) -> Option<u32> {
    let label = cmd.label.to_lowercase();
    let keys = cmd.keywords.to_lowercase();
    let mut total = 0;
    for w in words {
        let s = if label.starts_with(w.as_str()) {
            0
        } else if label.split(|c: char| !c.is_alphanumeric()).any(|part| part.starts_with(w.as_str())) {
            1
        } else if label.contains(w.as_str()) {
            2
        } else if keys.contains(w.as_str()) {
            3
        } else {
            return None;
        };
        total += s;
    }
    Some(total)
}

pub fn command_palette(app: &mut GlideDeckApp, ctx: &egui::Context) -> Vec<Action> {
    let mut out = Vec::new();
    if !app.palette.open {
        return out;
    }
    let p = theme::palette(ctx);
    let words: Vec<String> = app.palette.query.to_lowercase().split_whitespace().map(str::to_owned).collect();
    let mut matches: Vec<(u32, Command)> = commands(app, ctx).into_iter().filter_map(|c| score(&c, &words).map(|s| (s, c))).collect();
    // Stable: equal scores keep the curated order.
    matches.sort_by_key(|(s, _)| *s);
    matches.truncate(9);
    app.palette.selected = app.palette.selected.min(matches.len().saturating_sub(1));

    let (up, down, enter, escape) = ctx.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
    if down && !matches.is_empty() {
        app.palette.selected = (app.palette.selected + 1) % matches.len();
    }
    if up && !matches.is_empty() {
        app.palette.selected = (app.palette.selected + matches.len() - 1) % matches.len();
    }

    let mut run: Option<usize> = None;
    let width = 540.0;
    let area = egui::Area::new(egui::Id::new("command-search"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 58.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.surface)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(12)
                .shadow(egui::Shadow { offset: [0, 14], blur: 40, spread: 0, color: Color32::from_black_alpha(90) })
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.horizontal(|ui| {
                        ui.add_space(4.0);
                        ui.label(RichText::new(icon::MAGNIFYING_GLASS).size(17.0).color(p.text_muted));
                        let field = ui.add(
                            egui::TextEdit::singleline(&mut app.palette.query)
                                .hint_text("Search or run a command")
                                .frame(egui::Frame::NONE)
                                .font(egui::FontId::proportional(15.0))
                                .desired_width(f32::INFINITY),
                        );
                        if std::mem::take(&mut app.palette.focus) || !field.has_focus() {
                            field.request_focus();
                        }
                        if field.changed() {
                            app.palette.selected = 0;
                        }
                    });
                    ui.add_space(4.0);
                    ui.separator();
                    if matches.is_empty() {
                        ui.add_space(6.0);
                        ui.label(RichText::new("Nothing matches. Try another word, such as “export” or “theme”.").color(p.text_muted));
                        ui.add_space(6.0);
                    }
                    for (i, (_, cmd)) in matches.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), Sense::click());
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Run {}", cmd.label)));
                        let on = i == app.palette.selected;
                        if on || resp.hovered() {
                            ui.painter().rect_filled(rect, 7, if on { p.accent_soft } else { p.surface_alt });
                        }
                        let fg = if on { p.accent } else { p.text };
                        ui.painter().text(rect.left_center() + egui::vec2(12.0, 0.0), egui::Align2::LEFT_CENTER, cmd.glyph, egui::FontId::proportional(16.0), fg);
                        ui.painter().text(rect.left_center() + egui::vec2(40.0, 0.0), egui::Align2::LEFT_CENTER, &cmd.label, egui::FontId::proportional(13.5), fg);
                        if let Some(sc) = &cmd.shortcut {
                            ui.painter().text(rect.right_center() - egui::vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER, sc, egui::FontId::proportional(11.5), p.text_muted);
                        }
                        if resp.clicked() {
                            run = Some(i);
                        }
                    }
                    ui.add_space(2.0);
                    ui.label(RichText::new("↑ ↓ to move  ·  Enter to run  ·  Esc to close").size(11.0).color(p.text_muted));
                });
        });
    if enter && !matches.is_empty() {
        run = Some(app.palette.selected);
    }
    let clicked_away = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|pos| !area.response.rect.contains(pos)));
    if let Some(i) = run {
        out.push(matches.swap_remove(i).1.action);
        app.palette.open = false;
    } else if escape || clicked_away {
        app.palette.open = false;
    }
    out
}

// --- shortcut sheet ---------------------------------------------------------------------

pub fn shortcuts_window(app: &mut GlideDeckApp, ctx: &egui::Context) {
    let cmd = |s: &egui::KeyboardShortcut| key_text(ctx, s);
    let alt = alt_key();
    let rows: Vec<(String, &str)> = vec![
        (cmd(&SC_PALETTE), "Search or run a command"),
        ("Scroll / pinch".into(), "Zoom at cursor"),
        (format!("{alt} + scroll"), "Rotate view at cursor"),
        ("Space + drag · middle drag".into(), "Pan"),
        ("[  /  ]".into(), "Rotate view ∓15°"),
        ("Home / ".to_owned() + &cmd(&SC_FIT_ALL), "Fit all"),
        (cmd(&SC_FIT_SELECTION), "Zoom to selection"),
        (cmd(&SC_RESET_VIEW), "Reset view"),
        ("V H F R O T L A".into(), "Select, Hand, Slide, Rectangle, Ellipse, Text, Line, Arrow"),
        ("Drag with a tool".into(), "Draw the object"),
        (format!("{alt} while drawing a slide"), "Free shape instead of 16:9"),
        (cmd(&SC_FRAME_VIEW), "Empty slide from this view"),
        (if MAC { "Page Up / Page Down (Fn+↑ / Fn+↓)".into() } else { "Page Up / Page Down".into() }, "Previous / next slide"),
        (if MAC { cmd(&SC_PRESENT_MAC) + " / " + &cmd(&SC_PRESENT_HERE_MAC) + "  (or F5 / Shift+F5)" } else { cmd(&SC_PRESENT) + " / " + &cmd(&SC_PRESENT_HERE) }, "Present from start / current slide"),
        (cmd(&SHOWN_PRESENTER), "Presenter view: notes, next slide, timer"),
        (if MAC { "Shift or ⌘ + click".into() } else { "Shift or Ctrl + click".into() }, "Add to / toggle selection"),
        ("Arrows (Shift ×10)".into(), "Nudge selection"),
        (cmd(&SC_CUT) + " " + &cmd(&SC_COPY) + " " + &cmd(&SC_PASTE), "Cut, copy, paste (images & files too)"),
        (cmd(&SC_INSERT_IMAGE), "Insert image"),
        (cmd(&SC_ICONS), "Icon library"),
        (cmd(&SC_LAYOUTS), "New slide"),
        (cmd(&SC_INFOGRAPHIC), "New infographic from a list"),
        (format!("{alt} while dragging"), "Move without smart-guide snapping"),
        (cmd(&SC_DUPLICATE), "Duplicate"),
        (cmd(&SC_GROUP) + " / " + &cmd(&SC_UNGROUP), "Group / ungroup"),
        (cmd(&SC_COPY_STYLE) + " / " + &cmd(&SC_PASTE_STYLE), "Copy / paste style"),
        (cmd(&SC_FIND), "Find and replace"),
        (cmd(&SC_LINK), "Add or edit a link"),
        ("F7".into(), "Check spelling"),
        ("Right-click".into(), "Menu for the object or the canvas"),
        ("Double-click a grouped object".into(), "Select just that object"),
        (if MAC { "Delete".into() } else { "Delete / Backspace".into() }, "Delete selection"),
        (cmd(&SC_BOLD) + " " + &cmd(&SC_ITALIC) + " " + &cmd(&SC_UNDERLINE), "Bold, italic, underline"),
        (cmd(&SC_SMALLER) + " / " + &cmd(&SC_BIGGER), "Smaller / larger text"),
        (cmd(&SC_CLEAR_FORMAT), "Clear text formatting"),
        ("B / W (in the show)".into(), "Black / white screen"),
        ("L (in the show)".into(), "Laser pointer"),
        (cmd(&SC_UNDO) + " / " + &cmd(&SHOWN_REDO), "Undo / Redo"),
        (cmd(&SHOWN_HELP), "This list"),
        ("G".into(), "Toggle grid"),
    ];
    let mut open = app.show_shortcuts;
    egui::Window::new(RichText::new("Keyboard shortcuts").font(theme::semibold(15.0)))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            egui::Grid::new("shortcuts").num_columns(2).spacing([24.0, 8.0]).striped(true).show(ui, |ui| {
                for (k, v) in rows {
                    ui.label(RichText::new(k).font(theme::semibold(12.5)));
                    ui.label(v);
                    ui.end_row();
                }
            });
        });
    app.show_shortcuts = open;
}

/// The Arrange card for the selection: order, align, duplicate and delete.
pub(crate) fn arrange_card(app: &mut GlideDeckApp, ui: &mut egui::Ui, out: &mut Vec<Action>) {
    let p = theme::palette(ui.ctx());
    let n = app.selection.len();
    let (can_group, can_ungroup) = app.group_state();
    card(ui, "Arrange", |ui| {
        if can_group || can_ungroup {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let ctx = ui.ctx().clone();
                let key = |s| key_text(&ctx, s);
                if ui.add_enabled(can_group, egui::Button::new(RichText::new(format!("{}  Group", icon::SELECTION_PLUS)).size(12.5))).on_hover_text(format!("Keep these objects together ({})", key(&SC_GROUP))).clicked() {
                    out.push(Action::Group);
                }
                if ui.add_enabled(can_ungroup, egui::Button::new(RichText::new(format!("{}  Ungroup", icon::SELECTION_SLASH)).size(12.5))).on_hover_text(format!("Let the objects move separately again ({})", key(&SC_UNGROUP))).clicked() {
                    out.push(Action::Ungroup);
                }
            });
            ui.add_space(4.0);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
            let hint = if n == 1 { " (to its slide)" } else { "" };
            for (glyph, name, op) in ALIGN_OPS {
                let distribute = matches!(op, AlignOp::DistributeH | AlignOp::DistributeV);
                let tip = if distribute { name.to_owned() } else { format!("{name}{hint}") };
                if icon_button(ui, glyph, name, false, align_enabled(op, n), 28.0).on_hover_text(tip).clicked() {
                    out.push(Action::Align(op));
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            for (glyph, name, action) in [
                (icon::ARROW_LINE_UP, "Bring to front", Action::BringToFront),
                (icon::ARROW_LINE_DOWN, "Send to back", Action::SendToBack),
                (icon::MAGNIFYING_GLASS_PLUS, "Zoom to", Action::FitSelection),
                (icon::COPY, "Duplicate", Action::Duplicate),
            ] {
                if ui.button(RichText::new(format!("{glyph}  {name}")).size(12.5)).clicked() {
                    out.push(action);
                }
            }
            if ui.button(RichText::new(format!("{}  Delete", icon::TRASH)).size(12.5).color(p.danger)).clicked() {
                out.push(Action::Delete);
            }
        });
    });
}
