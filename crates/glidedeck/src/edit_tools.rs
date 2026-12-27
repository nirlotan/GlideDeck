//! Editing commands that work on the selection: group and ungroup, copy and
//! paste style, links, find and replace, and the canvas right-click menu.

use crate::app::*;
use crate::theme::{self, icon};
use eframe::egui::{self, RichText};
use glide_core::{Color, ElementKind, Gradient, LineEnd, Shadow, Stroke, TextAlign};

// --- groups -----------------------------------------------------------------------------

impl GlideDeckApp {
    /// The selected objects that can be grouped (slides group by containing).
    fn groupable(&self) -> Vec<String> {
        self.selection.iter().filter(|id| self.doc.get(id).is_some_and(|e| !e.kind.is_frame())).cloned().collect()
    }

    /// Whether Group and Ungroup apply to the selection.
    pub fn group_state(&self) -> (bool, bool) {
        let ids = self.groupable();
        let groups: Vec<Option<&str>> = ids.iter().filter_map(|id| self.doc.get(id)).map(|e| e.group.as_deref()).collect();
        let grouped = groups.iter().any(Option::is_some);
        // Already exactly one group: nothing to group again.
        let one_group = grouped && groups.iter().all(|g| *g == groups[0]) && groups[0].is_some_and(|g| self.doc.group_members(g).len() == ids.len());
        (ids.len() >= 2 && !one_group, grouped)
    }

    pub fn group_selection(&mut self) {
        let ids = self.groupable();
        if ids.len() < 2 {
            return;
        }
        let group = self.doc.generate_id("group");
        // Tables and charts that are merged into a bigger group become plain objects.
        let old: Vec<String> = ids.iter().filter_map(|id| self.doc.get(id)).filter_map(|e| e.group.clone()).collect();
        self.doc.smart.retain(|s| !old.contains(&s.group));
        for el in self.doc.elements.iter_mut().filter(|e| ids.contains(&e.id)) {
            el.group = Some(group.clone());
        }
        self.selection = ids;
    }

    pub fn ungroup_selection(&mut self) {
        let groups: Vec<String> = self.selection.iter().filter_map(|id| self.doc.get(id)).filter_map(|e| e.group.clone()).collect();
        if groups.is_empty() {
            return;
        }
        self.doc.smart.retain(|s| !groups.contains(&s.group));
        for el in self.doc.elements.iter_mut() {
            if el.group.as_ref().is_some_and(|g| groups.contains(g)) {
                el.group = None;
            }
        }
    }

    /// Grows the selection to whole groups: picking one member picks them all.
    pub fn select_whole_groups(&mut self) {
        self.selection = self.doc.with_groups(&self.selection);
    }
}

/// Drops table and chart descriptions whose objects are gone.
pub fn prune_smart(doc: &mut glide_core::Document) {
    if doc.smart.is_empty() {
        return;
    }
    let live: Vec<String> = doc.smart.iter().filter(|s| doc.elements.iter().any(|e| e.group.as_deref() == Some(s.group.as_str()))).map(|s| s.group.clone()).collect();
    if live.len() != doc.smart.len() {
        doc.smart.retain(|s| live.contains(&s.group));
    }
}

// --- copy and paste style ---------------------------------------------------------------

/// The look of an object, picked up with Copy style.
#[derive(Clone, Debug, PartialEq)]
pub struct StyleClip {
    opacity: f64,
    shadow: Option<Shadow>,
    shape: Option<(Option<Color>, Option<Gradient>, Option<Stroke>)>,
    corner_radius: Option<f64>,
    text: Option<TextLook>,
    line: Option<(Color, f64, LineEnd, LineEnd, bool)>,
    icon: Option<Color>,
}

#[derive(Clone, Debug, PartialEq)]
struct TextLook {
    family: String,
    size: f64,
    weight: u16,
    italic: bool,
    color: Color,
    align: TextAlign,
    line_height: f64,
}

impl StyleClip {
    fn of(el: &glide_core::Element) -> StyleClip {
        let mut s = StyleClip { opacity: el.opacity, shadow: el.shadow, shape: None, corner_radius: None, text: None, line: None, icon: None };
        match &el.kind {
            ElementKind::Rect(r) => {
                s.shape = Some((r.fill, r.gradient, r.stroke.clone()));
                s.corner_radius = Some(r.corner_radius);
            }
            ElementKind::Ellipse(e) => s.shape = Some((e.fill, e.gradient, e.stroke.clone())),
            ElementKind::Frame(f) => {
                s.shape = Some((f.fill, None, f.border.clone()));
                s.corner_radius = Some(f.corner_radius);
            }
            ElementKind::Text(t) => {
                s.text = Some(TextLook { family: t.font_family.clone(), size: t.font_size, weight: t.weight, italic: t.italic, color: t.color, align: t.align, line_height: t.line_height });
            }
            ElementKind::Line(l) => s.line = Some((l.color, l.width, l.start, l.end, l.dashed)),
            ElementKind::Icon(i) => s.icon = Some(i.color),
            ElementKind::Image(m) | ElementKind::Video(m) => s.corner_radius = Some(m.corner_radius),
            ElementKind::Svg(_) | ElementKind::Audio(_) => {}
        }
        s
    }

    /// The one color that best stands for this look, for objects of another kind.
    fn main_color(&self) -> Option<Color> {
        self.text.as_ref().map(|t| t.color).or(self.icon).or(self.line.map(|l| l.0)).or(self.shape.as_ref().and_then(|s| s.0))
    }

    fn apply(&self, el: &mut glide_core::Element) {
        el.opacity = self.opacity;
        let main = self.main_color();
        match &mut el.kind {
            ElementKind::Rect(r) => {
                if let Some((fill, gradient, stroke)) = &self.shape {
                    (r.fill, r.gradient, r.stroke) = (*fill, *gradient, stroke.clone());
                } else if let Some(c) = main {
                    (r.fill, r.gradient) = (Some(c), None);
                }
                if let Some(c) = self.corner_radius {
                    r.corner_radius = c;
                }
                el.shadow = self.shadow;
            }
            ElementKind::Ellipse(e) => {
                if let Some((fill, gradient, stroke)) = &self.shape {
                    (e.fill, e.gradient, e.stroke) = (*fill, *gradient, stroke.clone());
                } else if let Some(c) = main {
                    (e.fill, e.gradient) = (Some(c), None);
                }
                el.shadow = self.shadow;
            }
            ElementKind::Frame(f) => {
                if let Some((fill, _, stroke)) = &self.shape {
                    (f.fill, f.border) = (*fill, stroke.clone());
                }
            }
            ElementKind::Text(t) => match &self.text {
                Some(look) => {
                    t.font_family = look.family.clone();
                    t.font_size = look.size;
                    t.weight = look.weight;
                    t.italic = look.italic;
                    t.color = look.color;
                    t.align = look.align;
                    t.line_height = look.line_height;
                    t.role = None;
                    t.normalize_spans();
                }
                None => {
                    if let Some(c) = main {
                        t.color = c;
                    }
                }
            },
            ElementKind::Line(l) => match self.line {
                Some((color, width, start, end, dashed)) => (l.color, l.width, l.start, l.end, l.dashed) = (color, width, start, end, dashed),
                None => {
                    if let Some(c) = main {
                        l.color = c;
                    }
                }
            },
            ElementKind::Icon(i) => {
                if let Some(c) = main {
                    i.color = c;
                }
            }
            ElementKind::Image(m) | ElementKind::Video(m) => {
                if let Some(c) = self.corner_radius {
                    m.corner_radius = c.min(m.width.min(m.height) / 2.0);
                }
                el.shadow = self.shadow;
            }
            ElementKind::Svg(_) | ElementKind::Audio(_) => {}
        }
    }
}

impl GlideDeckApp {
    pub fn copy_style(&mut self, ctx: &egui::Context) {
        let Some(el) = self.selection.first().and_then(|id| self.doc.get(id)) else { return };
        self.style_clip = Some(StyleClip::of(el));
        let key = crate::shell::key_text(ctx, &SC_PASTE_STYLE);
        self.notify(ctx, format!("Style copied. Select other objects and paste it with {key}"));
    }

    pub fn paste_style(&mut self, ctx: &egui::Context) {
        let Some(style) = self.style_clip.clone() else {
            self.notify(ctx, "Copy a style first: select an object and choose Edit → Copy style");
            return;
        };
        let ids = self.selection.clone();
        for el in self.doc.elements.iter_mut().filter(|e| ids.contains(&e.id) && !e.locked) {
            style.apply(el);
        }
    }
}

// --- links ------------------------------------------------------------------------------

#[derive(Default)]
pub struct LinkDialog {
    pub open: bool,
    text: String,
    focus: bool,
}

/// A link as it is stored: `#3` for a slide, otherwise a web or mail address.
pub fn normalize_link(text: &str) -> Option<String> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    if let Some(n) = t.strip_prefix('#').or_else(|| t.to_lowercase().strip_prefix("slide ").map(|_| &t[6..])) {
        return n.trim().parse::<usize>().ok().filter(|n| *n >= 1).map(|n| format!("#{n}"));
    }
    if t.contains("://") || t.to_lowercase().starts_with("mailto:") {
        return Some(t.to_owned());
    }
    if t.contains('@') && !t.contains('/') {
        return Some(format!("mailto:{t}"));
    }
    Some(format!("https://{t}"))
}

/// What a link does, in words.
pub fn describe_link(link: &str) -> String {
    match link.strip_prefix('#') {
        Some(n) => format!("Goes to slide {n}"),
        None => format!("Opens {link}"),
    }
}

impl GlideDeckApp {
    pub fn open_link_dialog(&mut self) {
        let current = self.selection.first().and_then(|id| self.doc.get(id)).and_then(|e| e.link.clone()).unwrap_or_default();
        self.link_dialog = LinkDialog { open: true, text: current, focus: true };
    }
}

pub fn link_window(app: &mut GlideDeckApp, ctx: &egui::Context) {
    if !app.link_dialog.open {
        return;
    }
    let p = theme::palette(ctx);
    let mut open = true;
    let (mut save, mut remove) = (false, false);
    egui::Window::new(RichText::new("Link").font(theme::semibold(15.0)))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -60.0))
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new("A click on this object in the show, the web page or PowerPoint opens the link.").size(12.0).color(p.text_muted));
            ui.add_space(6.0);
            let field = ui.add(egui::TextEdit::singleline(&mut app.link_dialog.text).hint_text("example.com, name@example.com, or #3 for slide 3").desired_width(f32::INFINITY));
            if std::mem::take(&mut app.link_dialog.focus) {
                field.request_focus();
            }
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let preview = normalize_link(&app.link_dialog.text);
            ui.label(RichText::new(preview.as_deref().map(describe_link).unwrap_or_else(|| "No link".into())).size(11.5).color(p.text_muted));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                save = ui.button(RichText::new("Save link").font(theme::semibold(12.5))).clicked() || enter;
                remove = ui.button("Remove link").clicked();
            });
        });
    if save || remove {
        let link = if remove { None } else { normalize_link(&app.link_dialog.text) };
        let ids = app.selection.clone();
        for el in app.doc.elements.iter_mut().filter(|e| ids.contains(&e.id)) {
            el.link = link.clone();
        }
        app.link_dialog.open = false;
    } else if !open {
        app.link_dialog.open = false;
    }
}

// --- find and replace -------------------------------------------------------------------

/// Where a match is: in a text box, or in a slide's speaker notes.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Text { id: String, range: std::ops::Range<usize> },
    Notes { step: usize, range: std::ops::Range<usize> },
}

#[derive(Default)]
pub struct FindState {
    pub open: bool,
    pub query: String,
    pub replace: String,
    pub match_case: bool,
    current: usize,
    focus: bool,
    /// The query whose current match is already on screen.
    revealed: String,
}

/// Byte ranges of every match of `needle` in `hay`, not overlapping.
pub fn find_all(hay: &str, needle: &str, match_case: bool) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    if needle.is_empty() {
        return out;
    }
    let same = |a: char, b: char| if match_case { a == b } else { a == b || a.to_lowercase().eq(b.to_lowercase()) };
    let chars: Vec<(usize, char)> = hay.char_indices().collect();
    let pat: Vec<char> = needle.chars().collect();
    let mut i = 0;
    while i + pat.len() <= chars.len() {
        if pat.iter().enumerate().all(|(k, c)| same(chars[i + k].1, *c)) {
            let end = chars.get(i + pat.len()).map(|c| c.0).unwrap_or(hay.len());
            out.push(chars[i].0..end);
            i += pat.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Every match in the document: text boxes in stacking order, then speaker notes.
pub fn find_in_document(doc: &glide_core::Document, query: &str, match_case: bool) -> Vec<Found> {
    let mut out = Vec::new();
    for el in &doc.elements {
        if let ElementKind::Text(t) = &el.kind {
            out.extend(find_all(&t.content, query, match_case).into_iter().map(|range| Found::Text { id: el.id.clone(), range }));
        }
    }
    for (step, s) in doc.path.iter().enumerate() {
        out.extend(find_all(&s.notes, query, match_case).into_iter().map(|range| Found::Notes { step, range }));
    }
    out
}

/// Replaces one match. Formatting on the surrounding text is kept.
pub fn replace_one(doc: &mut glide_core::Document, found: &Found, with: &str) {
    match found {
        Found::Text { id, range } => {
            if let Some(ElementKind::Text(t)) = doc.get_mut(id).map(|e| &mut e.kind)
                && t.content.is_char_boundary(range.start)
                && t.content.is_char_boundary(range.end)
            {
                let mut s = t.content.clone();
                s.replace_range(range.clone(), with);
                t.set_content(s);
            }
        }
        Found::Notes { step, range } => {
            if let Some(s) = doc.path.get_mut(*step)
                && s.notes.is_char_boundary(range.start)
                && s.notes.is_char_boundary(range.end)
            {
                s.notes.replace_range(range.clone(), with);
            }
        }
    }
}

/// Replaces every match; returns how many.
pub fn replace_all(doc: &mut glide_core::Document, query: &str, with: &str, match_case: bool) -> usize {
    let mut n = 0;
    // Back to front within each text, so earlier ranges stay valid.
    let mut found = find_in_document(doc, query, match_case);
    found.reverse();
    for f in &found {
        replace_one(doc, f, with);
        n += 1;
    }
    n
}

impl GlideDeckApp {
    pub fn show_find(&mut self) {
        self.find.open = true;
        self.find.focus = true;
    }

    pub(crate) fn reveal(&mut self, found: &Found) {
        match found {
            Found::Text { id, .. } => {
                self.selection = vec![id.clone()];
                self.fit_selection();
            }
            Found::Notes { step, .. } => {
                self.go_to_step(*step);
                self.show_inspector = true;
                self.side_tab = SideTab::Slide;
            }
        }
    }
}

pub fn find_window(app: &mut GlideDeckApp, ctx: &egui::Context) {
    if !app.find.open {
        return;
    }
    let p = theme::palette(ctx);
    let found = find_in_document(&app.doc, &app.find.query, app.find.match_case);
    if !found.is_empty() {
        app.find.current %= found.len();
    }
    let mut open = true;
    let (mut go, mut replace, mut all): (Option<isize>, bool, bool) = (None, false, false);
    egui::Window::new(RichText::new("Find and replace").font(theme::semibold(15.0)))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-330.0, 64.0))
        .show(ctx, |ui| {
            ui.set_width(330.0);
            egui::Grid::new("find-grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label(RichText::new("Find").color(p.text_muted));
                let field = ui.add(egui::TextEdit::singleline(&mut app.find.query).hint_text("Text on slides or in speaker notes").desired_width(250.0));
                if std::mem::take(&mut app.find.focus) {
                    field.request_focus();
                }
                if field.changed() {
                    app.find.current = 0;
                    app.find.revealed.clear();
                }
                if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    go = Some(1);
                    field.request_focus();
                }
                ui.end_row();
                ui.label(RichText::new("Replace").color(p.text_muted));
                ui.add(egui::TextEdit::singleline(&mut app.find.replace).hint_text("Replace with").desired_width(250.0));
                ui.end_row();
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut app.find.match_case, "Match case");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let count = match (app.find.query.is_empty(), found.len()) {
                        (true, _) => String::new(),
                        (false, 0) => "No matches".to_owned(),
                        (false, n) => format!("{} of {n}", app.find.current + 1),
                    };
                    ui.label(RichText::new(count).size(12.0).color(p.text_muted));
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let any = !found.is_empty();
                if ui.add_enabled(any, egui::Button::new(format!("{}  Previous", icon::CARET_UP))).clicked() {
                    go = Some(-1);
                }
                if ui.add_enabled(any, egui::Button::new(format!("{}  Next", icon::CARET_DOWN))).clicked() {
                    go = Some(1);
                }
                replace = ui.add_enabled(any, egui::Button::new("Replace")).clicked();
                all = ui.add_enabled(any, egui::Button::new("Replace all")).clicked();
            });
        });
    if all {
        let n = replace_all(&mut app.doc, &app.find.query.clone(), &app.find.replace.clone(), app.find.match_case);
        app.notify(ctx, if n == 1 { "Replaced 1 match".to_owned() } else { format!("Replaced {n} matches") });
    } else if replace && !found.is_empty() {
        let with = app.find.replace.clone();
        replace_one(&mut app.doc, &found[app.find.current], &with);
        // The next match slides into this position; show it.
        let after = find_in_document(&app.doc, &app.find.query, app.find.match_case);
        if !after.is_empty() {
            app.find.current %= after.len();
            let f = after[app.find.current].clone();
            app.reveal(&f);
        }
    } else if let Some(d) = go
        && !found.is_empty()
    {
        let n = found.len() as isize;
        // The first Next shows the current match; later ones move on.
        let moved = app.find.revealed == app.find.query;
        let next = if moved { (app.find.current as isize + d).rem_euclid(n) as usize } else { app.find.current };
        app.find.current = next;
        app.find.revealed = app.find.query.clone();
        let f = found[next].clone();
        app.reveal(&f);
    }
    if !open {
        app.find.open = false;
    }
}

// --- canvas right-click menu ------------------------------------------------------------

fn item(ui: &mut egui::Ui, glyph: &str, text: &str, shortcut: Option<String>, enabled: bool) -> bool {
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

/// The menu a right-click on the canvas opens: what you can do with the
/// selection, or with the empty spot under the pointer.
pub fn context_menu(app: &mut GlideDeckApp, ui: &mut egui::Ui, out: &mut Vec<Action>) {
    ui.set_min_width(230.0);
    let ctx = ui.ctx().clone();
    let sc = |s: &egui::KeyboardShortcut| Some(crate::shell::key_text(&ctx, s));
    let has_sel = !app.selection.is_empty();
    let (can_group, can_ungroup) = app.group_state();
    if has_sel {
        if item(ui, icon::SCISSORS, "Cut", sc(&SC_CUT), true) {
            out.push(Action::Cut);
        }
        if item(ui, icon::COPY, "Copy", sc(&SC_COPY), true) {
            out.push(Action::Copy);
        }
    }
    if item(ui, icon::CLIPBOARD, "Paste", sc(&SC_PASTE), true) {
        out.push(Action::Paste);
    }
    if !has_sel {
        ui.separator();
        if item(ui, icon::LAYOUT, "New slide…", sc(&SC_LAYOUTS), true) {
            out.push(Action::ShowLayouts);
        }
        if item(ui, icon::SELECTION, "Empty slide from this view", sc(&SC_FRAME_VIEW), true) {
            out.push(Action::FrameFromView);
        }
        if item(ui, icon::SELECTION_ALL, "Select all", sc(&SC_SELECT_ALL), true) {
            out.push(Action::SelectAll);
        }
        if item(ui, icon::CORNERS_OUT, "Fit everything", sc(&SC_FIT_ALL), true) {
            out.push(Action::FitAll);
        }
        return;
    }
    if item(ui, icon::COPY_SIMPLE, "Duplicate", sc(&SC_DUPLICATE), true) {
        out.push(Action::Duplicate);
    }
    if item(ui, icon::TRASH, "Delete", Some(crate::shell::delete_key().into()), true) {
        out.push(Action::Delete);
    }
    ui.separator();
    if item(ui, icon::PAINT_BRUSH, "Copy style", sc(&SC_COPY_STYLE), true) {
        out.push(Action::CopyStyle);
    }
    if item(ui, icon::PAINT_ROLLER, "Paste style", sc(&SC_PASTE_STYLE), app.style_clip.is_some()) {
        out.push(Action::PasteStyle);
    }
    ui.separator();
    if item(ui, icon::SELECTION_PLUS, "Group", sc(&SC_GROUP), can_group) {
        out.push(Action::Group);
    }
    if item(ui, icon::SELECTION_SLASH, "Ungroup", sc(&SC_UNGROUP), can_ungroup) {
        out.push(Action::Ungroup);
    }
    if item(ui, icon::ARROW_LINE_UP, "Bring to front", sc(&SC_FRONT), true) {
        out.push(Action::BringToFront);
    }
    if item(ui, icon::ARROW_LINE_DOWN, "Send to back", sc(&SC_BACK), true) {
        out.push(Action::SendToBack);
    }
    ui.separator();
    if crate::infographic_ui::selected_infographic(app).is_some() {
        if item(ui, icon::SPARKLE, "Change infographic…", None, true) {
            out.push(Action::EditInfographic);
        }
        ui.separator();
    } else if crate::infographic_ui::selected_list(app).is_some() {
        if item(ui, icon::SPARKLE, "Turn into infographic…", None, true) {
            out.push(Action::EditInfographic);
        }
        ui.separator();
    }
    let linked = app.selection.first().and_then(|id| app.doc.get(id)).is_some_and(|e| e.link.is_some());
    if item(ui, icon::LINK, if linked { "Edit link…" } else { "Add link…" }, None, true) {
        out.push(Action::EditLink);
    }
    let locked = app.selection.iter().filter_map(|id| app.doc.get(id)).all(|e| e.locked);
    if item(ui, if locked { icon::LOCK_OPEN } else { icon::LOCK }, if locked { "Unlock" } else { "Lock" }, None, true) {
        let ids = app.selection.clone();
        for el in app.doc.elements.iter_mut().filter(|e| ids.contains(&e.id)) {
            el.locked = !locked;
        }
    }
    if item(ui, icon::MAGNIFYING_GLASS_PLUS, "Zoom to selection", sc(&SC_FIT_SELECTION), true) {
        out.push(Action::FitSelection);
    }
    if item(ui, icon::FRAME_CORNERS, "Make a slide of the selection", None, app.selection.iter().any(|id| app.doc.get(id).is_some_and(|e| !e.kind.is_frame()))) {
        app.frame_around_selection();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glide_core::{Document, Element, Step, TextBlock};

    #[test]
    fn find_matches_without_case_and_replaces_keeping_format() {
        assert_eq!(find_all("Hello hello HELLO", "hello", false), vec![0..5, 6..11, 12..17]);
        assert_eq!(find_all("Hello hello", "hello", true), vec![6..11]);
        assert_eq!(find_all("aaa", "aa", true), vec![0..2], "matches do not overlap");
        assert_eq!(find_all("שלום עולם", "עולם", false), vec![9..17]);
        assert!(find_all("abc", "", false).is_empty());

        let mut doc = Document::new("t");
        let mut t = TextBlock::new("Big plans, big results");
        t.format_range(4..9, |s| s.bold = Some(true));
        let id = doc.add(Element::new(ElementKind::Text(t)));
        let frame = doc.add(Element::new(ElementKind::Frame(glide_core::Frame::widescreen(100.0))));
        let mut step = Step::new(&frame);
        step.notes = "Mention the big number".into();
        doc.path.push(step);
        assert_eq!(find_in_document(&doc, "big", false).len(), 3);
        assert_eq!(replace_all(&mut doc, "big", "bold", false), 3);
        let ElementKind::Text(t) = &doc.get(&id).unwrap().kind else { panic!() };
        assert_eq!(t.content, "bold plans, bold results");
        assert_eq!(&t.content[t.spans[0].start..t.spans[0].end], "plans", "the bold word is still the bold word");
        assert_eq!(doc.path[0].notes, "Mention the bold number");
    }

    #[test]
    fn links_are_normalized() {
        assert_eq!(normalize_link(" example.com/a "), Some("https://example.com/a".into()));
        assert_eq!(normalize_link("http://x.org"), Some("http://x.org".into()));
        assert_eq!(normalize_link("me@example.com"), Some("mailto:me@example.com".into()));
        assert_eq!(normalize_link("#4"), Some("#4".into()));
        assert_eq!(normalize_link("slide 2"), Some("#2".into()));
        assert_eq!(normalize_link("#0"), None);
        assert_eq!(normalize_link("  "), None);
        assert_eq!(describe_link("#4"), "Goes to slide 4");
    }
}
