//! Settings kept between sessions, the Preferences window and the guided tour.

use crate::app::*;
use crate::theme::{self, icon};
use eframe::egui::{self, Color32, RichText, ThemePreference};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What GlideDeck remembers about how this person likes to work. AutoSave
/// keeps its own switch next to the recovery copies it guards.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Scrolling pans and pinching zooms, for trackpads.
    pub trackpad: bool,
    /// "light", "dark" or "system"; unset until the user picks one.
    theme: Option<String>,
    /// The tour has been shown (or skipped) once.
    pub tour_seen: bool,
    #[serde(skip)]
    dir: Option<PathBuf>,
}

impl Prefs {
    pub fn load() -> Self {
        // Tests never read or write the real settings, and never start the tour.
        if cfg!(test) {
            return Prefs { tour_seen: true, ..Default::default() };
        }
        Self::load_from(crate::recent::settings_dir())
    }

    pub fn load_from(dir: Option<PathBuf>) -> Self {
        let mut p: Prefs = dir
            .as_ref()
            .and_then(|d| std::fs::read(d.join("preferences.json")).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        p.dir = dir;
        p
    }

    fn save(&self) {
        if let Some(d) = &self.dir {
            let _ = std::fs::create_dir_all(d);
            let _ = std::fs::write(d.join("preferences.json"), serde_json::to_vec_pretty(self).unwrap_or_default());
        }
    }

    pub fn theme_preference(&self) -> Option<ThemePreference> {
        match self.theme.as_deref()? {
            "light" => Some(ThemePreference::Light),
            "dark" => Some(ThemePreference::Dark),
            "system" => Some(ThemePreference::System),
            _ => None,
        }
    }

    pub fn set_theme(&mut self, t: ThemePreference) {
        let name = match t {
            ThemePreference::Light => "light",
            ThemePreference::Dark => "dark",
            ThemePreference::System => "system",
        };
        if self.theme.as_deref() != Some(name) {
            self.theme = Some(name.to_owned());
            self.save();
        }
    }

    pub fn set_trackpad(&mut self, on: bool) {
        if self.trackpad != on {
            self.trackpad = on;
            self.save();
        }
    }

    pub fn set_tour_seen(&mut self) {
        if !self.tour_seen {
            self.tour_seen = true;
            self.save();
        }
    }
}

/// What this OS calls the window: Settings on a Mac, Preferences elsewhere.
pub fn window_name() -> &'static str {
    if MAC { "Settings" } else { "Preferences" }
}

pub fn preferences_window(app: &mut GlideDeckApp, ctx: &egui::Context) {
    if !app.show_prefs {
        return;
    }
    let p = theme::palette(ctx);
    let mut open = true;
    let mut actions = Vec::new();
    egui::Window::new(RichText::new(window_name()).font(theme::semibold(theme::TITLE)))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -40.0))
        .show(ctx, |ui| {
            ui.set_width(400.0);
            let note = |ui: &mut egui::Ui, text: &str| {
                ui.label(RichText::new(text).size(theme::SMALL).color(p.text_muted));
            };
            theme::caption(ui, "Saving");
            let mut autosave = app.autosave.enabled;
            if ui.checkbox(&mut autosave, "AutoSave").changed() {
                actions.push(Action::ToggleAutosave);
            }
            note(ui, "Saves a presentation that has a file a moment after each change. Unsaved work is always kept for recovery after a crash.");
            ui.add_space(10.0);

            theme::caption(ui, "Moving around the canvas");
            let mut trackpad = app.scroll_pans;
            if ui.checkbox(&mut trackpad, "Trackpad mode").changed() {
                actions.push(Action::ToggleTrackpad);
            }
            let zoom_key = if MAC { "⌘" } else { "Ctrl" };
            note(ui, &format!("On: scrolling with two fingers pans, and pinching or {zoom_key} + scroll zooms. Off: the mouse wheel zooms at the pointer."));
            ui.add_space(10.0);

            theme::caption(ui, "Appearance");
            let pref = ui.ctx().options(|o| o.theme_preference);
            ui.horizontal(|ui| {
                for (t, glyph, label) in [(ThemePreference::Light, icon::SUN, "Light"), (ThemePreference::Dark, icon::MOON, "Dark"), (ThemePreference::System, icon::CIRCLE_HALF, "Match the system")] {
                    if ui.add(egui::Button::selectable(pref == t, format!("{glyph}  {label}"))).clicked() {
                        actions.push(Action::SetTheme(t));
                    }
                }
            });
            note(ui, "The look of GlideDeck's own window. A presentation's colors come from its theme, on the Design tab.");
            ui.add_space(10.0);

            theme::caption(ui, "Help");
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Take the tour", icon::COMPASS)).clicked() {
                    actions.push(Action::StartTour);
                }
                if ui.button(format!("{}  Check for updates…", icon::ARROWS_CLOCKWISE)).clicked() {
                    actions.push(Action::CheckForUpdates);
                }
            });
        });
    if actions.iter().any(|a| matches!(a, Action::StartTour | Action::CheckForUpdates)) {
        open = false;
    }
    for a in actions {
        app.perform(ctx, a);
    }
    app.show_prefs = open;
}

// --- the guided tour --------------------------------------------------------------------

/// Where the parts of the window are, as laid out this frame.
#[derive(Clone, Copy, Debug)]
pub struct UiRects {
    pub top: egui::Rect,
    pub strip: egui::Rect,
    pub rail: egui::Rect,
    pub side: egui::Rect,
}

impl Default for UiRects {
    fn default() -> Self {
        UiRects { top: egui::Rect::NOTHING, strip: egui::Rect::NOTHING, rail: egui::Rect::NOTHING, side: egui::Rect::NOTHING }
    }
}

#[derive(Clone, Copy)]
enum Spot {
    Whole,
    Rail,
    Canvas,
    Strip,
    Side,
    Top,
}

const TOUR: [(Spot, &str, &str); 6] = [
    (Spot::Whole, "Welcome to GlideDeck", "Your presentation is one big canvas. Slides are frames on it, and the show flies a camera from one frame to the next."),
    (Spot::Rail, "Add slides and objects", "Slide opens ready-made layouts, and turns a list you type into an infographic. Pick text, a box, a line or an arrow and drag on the canvas to draw it."),
    (Spot::Canvas, "Move around", "Scroll to zoom and hold Space while dragging to pan. Right-click an object, or the empty canvas, for the things you can do there."),
    (Spot::Strip, "The path", "The strip lists your slides in the order the show visits them. Drag one to change the order, click one to go there."),
    (Spot::Side, "Slide, Design, Animate", "Camera moves and speaker notes for the slide, colors and sizes for what you selected, and animations inside a slide."),
    (Spot::Top, "Search, then present", "Search finds every command and every slide. When you are ready, Present starts the show."),
];

/// The tour: one card at a time, next to the part of the window it explains.
pub fn tour(app: &mut GlideDeckApp, ctx: &egui::Context) {
    let Some(step) = app.tour else { return };
    let p = theme::palette(ctx);
    let screen = ctx.content_rect();
    let step = step.min(TOUR.len() - 1);
    let (spot, title, body) = TOUR[step];
    let r = app.ui_rects;
    let known = |rect: egui::Rect| rect.is_finite() && rect.width() > 1.0 && rect.height() > 1.0;
    // The part to point at, and where the card goes next to it.
    let (target, anchor, pos) = match spot {
        Spot::Rail if known(r.rail) => (Some(r.rail), egui::Align2::LEFT_TOP, r.rail.right_top() + egui::vec2(14.0, 30.0)),
        Spot::Strip if known(r.strip) => (Some(r.strip), egui::Align2::CENTER_BOTTOM, r.strip.center_top() - egui::vec2(0.0, 14.0)),
        Spot::Side if known(r.side) => (Some(r.side), egui::Align2::RIGHT_TOP, r.side.left_top() + egui::vec2(-14.0, 30.0)),
        Spot::Top if known(r.top) => (Some(r.top), egui::Align2::CENTER_TOP, r.top.center_bottom() + egui::vec2(0.0, 14.0)),
        Spot::Canvas if known(app.canvas_rect) => (Some(app.canvas_rect.shrink(6.0)), egui::Align2::CENTER_CENTER, app.canvas_rect.center()),
        _ => (None, egui::Align2::CENTER_CENTER, screen.center()),
    };

    // Dim everything except the part being explained.
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("tour-dim")));
    let dim = Color32::from_black_alpha(110);
    match target {
        Some(t) => {
            painter.rect_filled(egui::Rect::from_min_max(screen.min, egui::pos2(screen.max.x, t.min.y)), 0, dim);
            painter.rect_filled(egui::Rect::from_min_max(egui::pos2(screen.min.x, t.max.y), screen.max), 0, dim);
            painter.rect_filled(egui::Rect::from_min_max(egui::pos2(screen.min.x, t.min.y), egui::pos2(t.min.x, t.max.y)), 0, dim);
            painter.rect_filled(egui::Rect::from_min_max(egui::pos2(t.max.x, t.min.y), egui::pos2(screen.max.x, t.max.y)), 0, dim);
            painter.rect_stroke(t, 8, egui::Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
        }
        None => {
            painter.rect_filled(screen, 0, dim);
        }
    }

    let (mut next, mut back, mut done) = (false, false, false);
    egui::Area::new(egui::Id::new("tour-card")).order(egui::Order::Foreground).pivot(anchor).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::new()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(12)
            .shadow(egui::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(90) })
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(330.0);
                ui.label(RichText::new(format!("{} of {}", step + 1, TOUR.len())).size(theme::CAPTION).color(p.text_muted));
                ui.label(RichText::new(title).font(theme::semibold(theme::TITLE)));
                ui.add_space(4.0);
                ui.label(RichText::new(body).size(theme::BODY));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let last = step + 1 == TOUR.len();
                    let go = egui::Button::new(RichText::new(if last { "Done" } else { "Next" }).color(p.on_accent).font(theme::semibold(theme::BODY))).fill(p.accent).min_size(egui::vec2(72.0, 28.0));
                    if ui.add(go).clicked() {
                        if last { done = true } else { next = true }
                    }
                    if step > 0 && ui.button("Back").clicked() {
                        back = true;
                    }
                    if !last {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            done |= ui.add(egui::Button::new(RichText::new("Skip the tour").size(theme::SMALL).color(p.text_muted)).frame(false)).clicked();
                        });
                    }
                });
            });
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        done = true;
    }
    app.tour = if done {
        app.prefs.set_tour_seen();
        None
    } else if next {
        Some(step + 1)
    } else if back {
        Some(step - 1)
    } else {
        Some(step)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_round_trip_through_their_file() {
        let dir = std::env::temp_dir().join(format!("glidedeck-prefs-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = Prefs::load_from(Some(dir.clone()));
        assert!(!p.trackpad && !p.tour_seen && p.theme_preference().is_none(), "a first run starts from the defaults");
        p.set_trackpad(true);
        p.set_theme(ThemePreference::Dark);
        p.set_tour_seen();
        let again = Prefs::load_from(Some(dir.clone()));
        assert!(again.trackpad && again.tour_seen);
        assert_eq!(again.theme_preference(), Some(ThemePreference::Dark));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
