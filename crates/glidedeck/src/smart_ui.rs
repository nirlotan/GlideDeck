//! Tables and charts: the dialog that describes one, and the code that
//! builds it out of ordinary boxes, text and lines as a group. Changing the
//! data redraws the group in place.

use crate::app::*;
use crate::theme::{self, icon};
use eframe::egui::{self, DragValue, RichText};
use glam::DVec2;
use glide_core::smart::{Chart, ChartKind, Smart, SmartKind, Table};
use glide_core::{Color, Element, ElementKind, EllipseShape, LineShape, RectShape, Stroke, TextAlign, TextBlock, TextRole, Theme, Transform};

const MAX_ROWS: usize = 20;
const MAX_COLS: usize = 8;
const MAX_POINTS: usize = 12;

/// Which kind of built object the selection belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmartWhat {
    Table,
    Chart,
}

impl SmartWhat {
    pub fn title(self) -> &'static str {
        match self {
            SmartWhat::Table => "Table",
            SmartWhat::Chart => "Chart",
        }
    }

    pub fn edit_label(self) -> &'static str {
        match self {
            SmartWhat::Table => "Edit table…",
            SmartWhat::Chart => "Edit chart data…",
        }
    }
}

fn selected_group(app: &GlideDeckApp) -> Option<&Smart> {
    let group = app.selection.iter().filter_map(|id| app.doc.get(id)).find_map(|e| e.group.as_deref())?;
    app.doc.smart.iter().find(|s| s.group == group)
}

/// The table or chart the selection is part of.
pub fn selected_smart(app: &GlideDeckApp) -> Option<SmartWhat> {
    selected_group(app).map(|s| match s.kind {
        SmartKind::Table(_) => SmartWhat::Table,
        SmartKind::Chart(_) => SmartWhat::Chart,
    })
}

#[derive(Clone, Debug, PartialEq)]
enum Content {
    Table { rows: usize, cols: usize, header: bool, cells: Vec<Vec<String>> },
    Chart(Chart),
}

/// The table or chart dialog.
#[derive(Clone, Debug, PartialEq)]
pub struct SmartDialog {
    /// The group being edited; `None` while describing a new one.
    target: Option<String>,
    content: Content,
}

impl SmartDialog {
    pub fn new_table() -> Self {
        let mut cells = vec![vec![String::new(); MAX_COLS]; MAX_ROWS];
        for (c, cell) in cells[0].iter_mut().enumerate().take(3) {
            *cell = format!("Column {}", c + 1);
        }
        SmartDialog { target: None, content: Content::Table { rows: 3, cols: 3, header: true, cells } }
    }

    pub fn new_chart() -> Self {
        SmartDialog { target: None, content: Content::Chart(Chart::sample()) }
    }
}

/// Opens the dialog on the selected table or chart.
pub fn edit_selected(app: &mut GlideDeckApp) {
    let Some(smart) = selected_group(app).cloned() else { return };
    let content = match &smart.kind {
        SmartKind::Chart(c) => Content::Chart(c.clone()),
        SmartKind::Table(t) => {
            // The cell texts live in the table's text boxes, in reading order.
            let texts: Vec<String> = app
                .doc
                .elements
                .iter()
                .filter(|e| e.group.as_deref() == Some(smart.group.as_str()))
                .filter_map(|e| match &e.kind {
                    ElementKind::Text(t) => Some(t.content.clone()),
                    _ => None,
                })
                .collect();
            let mut cells = vec![vec![String::new(); MAX_COLS]; MAX_ROWS];
            for (i, text) in texts.into_iter().enumerate().take(t.rows * t.cols) {
                cells[i / t.cols.max(1)][i % t.cols.max(1)] = text;
            }
            Content::Table { rows: t.rows, cols: t.cols, header: t.header, cells }
        }
    };
    app.smart_dialog = Some(SmartDialog { target: Some(smart.group), content });
}

// --- building ---------------------------------------------------------------------------

/// One object of a table or chart, placed in the box's own coordinates
/// (origin at the centre of the box, y down).
struct Part {
    kind: ElementKind,
    at: DVec2,
    rotation: f64,
    name: String,
}

fn part(kind: ElementKind, at: DVec2, name: impl Into<String>) -> Part {
    Part { kind, at, rotation: 0.0, name: name.into() }
}

fn rect(w: f64, h: f64, radius: f64, fill: Color) -> ElementKind {
    ElementKind::Rect(RectShape { width: w, height: h, corner_radius: radius, fill: Some(fill), gradient: None, stroke: None })
}

fn label(theme: &Theme, text: &str, size: f64, color: Color, align: TextAlign, width: f64, bold: bool) -> ElementKind {
    let mut t: TextBlock = theme.text_style(TextRole::Body);
    // Not a theme role: a theme change must not resize the labels.
    t.role = None;
    t.set_content(text.to_owned());
    t.font_size = size;
    t.color = color;
    t.align = align;
    t.max_width = Some(width.max(1.0));
    t.line_height = 1.15;
    if bold {
        t.weight = 700;
    }
    ElementKind::Text(t)
}

/// Black or white, whichever reads better on `on`.
fn readable_on(on: Color) -> Color {
    let lum = 0.299 * on.r() as f64 + 0.587 * on.g() as f64 + 0.114 * on.b() as f64;
    if lum > 150.0 { Color::rgb(0x14, 0x16, 0x1A) } else { Color::rgb(0xFF, 0xFF, 0xFF) }
}

fn faint(c: Color, alpha: u8) -> Color {
    Color::rgba(c.r(), c.g(), c.b(), alpha)
}

fn table_parts(theme: &Theme, t: &Table, cells: &[Vec<String>], w: f64, h: f64) -> Vec<Part> {
    let (rows, cols) = (t.rows.max(1), t.cols.max(1));
    let (cw, rh) = (w / cols as f64, h / rows as f64);
    let line = (rh * 0.03).clamp(1.0, 3.0);
    let mut parts = vec![Part {
        kind: ElementKind::Rect(RectShape { width: w, height: h, corner_radius: rh * 0.18, fill: Some(theme.surface), gradient: None, stroke: Some(Stroke { color: faint(theme.muted, 150), width: line }) }),
        at: DVec2::ZERO,
        rotation: 0.0,
        name: "Table".into(),
    }];
    if t.header {
        parts.push(part(rect(w, rh, rh * 0.18, theme.accents[0]), DVec2::new(0.0, -h / 2.0 + rh / 2.0), "Header row"));
    }
    for r in 1..rows {
        parts.push(part(rect(w, line, 0.0, faint(theme.muted, 120)), DVec2::new(0.0, -h / 2.0 + r as f64 * rh), "Row line"));
    }
    for c in 1..cols {
        parts.push(part(rect(line, h, 0.0, faint(theme.muted, 120)), DVec2::new(-w / 2.0 + c as f64 * cw, 0.0), "Column line"));
    }
    let pad = cw * 0.08;
    for r in 0..rows {
        for c in 0..cols {
            let text = cells.get(r).and_then(|row| row.get(c)).map(String::as_str).unwrap_or("");
            let header = t.header && r == 0;
            let color = if header { readable_on(theme.accents[0]) } else { theme.text };
            let at = DVec2::new(-w / 2.0 + (c as f64 + 0.5) * cw, -h / 2.0 + (r as f64 + 0.5) * rh);
            parts.push(part(label(theme, text, rh * 0.36, color, TextAlign::Left, cw - 2.0 * pad, header), at, format!("Cell {}{}", (b'A' + c as u8) as char, r + 1)));
        }
    }
    parts
}

fn number(v: f64) -> String {
    if v.fract().abs() < 1e-9 { format!("{v:.0}") } else { format!("{v:.1}") }
}

fn chart_parts(theme: &Theme, chart: &Chart, w: f64, h: f64) -> Vec<Part> {
    let n = chart.len();
    let mut parts = vec![part(rect(w, h, h * 0.04, theme.surface), DVec2::ZERO, "Chart")];
    if n == 0 {
        return parts;
    }
    let accent = theme.accents[0];
    let font = h * 0.045;
    let max = chart.values.iter().take(n).fold(0.0_f64, |m, v| m.max(*v)).max(1e-9);
    let share = |v: f64| (v.max(0.0) / max).clamp(0.0, 1.0);
    let axis = faint(theme.muted, 170);
    match chart.kind {
        ChartKind::Column | ChartKind::Line => {
            let (left, right, top, bottom) = (-w / 2.0 + w * 0.07, w / 2.0 - w * 0.07, -h / 2.0 + h * 0.14, h / 2.0 - h * 0.16);
            let (pw, ph) = (right - left, bottom - top);
            let slot = pw / n as f64;
            parts.push(part(rect(pw, (h * 0.006).max(1.0), 0.0, axis), DVec2::new((left + right) / 2.0, bottom), "Axis"));
            let points: Vec<DVec2> = (0..n).map(|i| DVec2::new(left + (i as f64 + 0.5) * slot, bottom - ph * share(chart.values[i]))).collect();
            if chart.kind == ChartKind::Column {
                for (i, p) in points.iter().enumerate() {
                    let bar = (bottom - p.y).max(h * 0.004);
                    parts.push(part(rect(slot * 0.62, bar, (slot * 0.06).min(bar / 2.0), accent), DVec2::new(p.x, bottom - bar / 2.0), format!("Bar {}", chart.labels[i])));
                }
            } else {
                for pair in points.windows(2) {
                    let d = pair[1] - pair[0];
                    let mut line = part(ElementKind::Line(LineShape::new(d.length(), accent, h * 0.012)), (pair[0] + pair[1]) / 2.0, "Line");
                    line.rotation = d.y.atan2(d.x).to_degrees();
                    parts.push(line);
                }
                let dot = h * 0.035;
                for (i, p) in points.iter().enumerate() {
                    parts.push(part(ElementKind::Ellipse(EllipseShape { width: dot, height: dot, fill: Some(accent), gradient: None, stroke: None }), *p, format!("Point {}", chart.labels[i])));
                }
            }
            for (i, p) in points.iter().enumerate() {
                parts.push(part(label(theme, &number(chart.values[i]), font, theme.text, TextAlign::Center, slot * 0.95, true), DVec2::new(p.x, p.y - font * 1.1), "Value"));
                parts.push(part(label(theme, &chart.labels[i], font, theme.muted, TextAlign::Center, slot * 0.95, false), DVec2::new(p.x, bottom + font * 1.2), "Label"));
            }
        }
        ChartKind::Bar => {
            let names = w * 0.22;
            let (left, right, top, bottom) = (-w / 2.0 + w * 0.05 + names, w / 2.0 - w * 0.12, -h / 2.0 + h * 0.08, h / 2.0 - h * 0.08);
            let (pw, ph) = (right - left, bottom - top);
            let slot = ph / n as f64;
            parts.push(part(rect((h * 0.006).max(1.0), ph, 0.0, axis), DVec2::new(left, (top + bottom) / 2.0), "Axis"));
            for i in 0..n {
                let y = top + (i as f64 + 0.5) * slot;
                let bar = (pw * share(chart.values[i])).max(w * 0.004);
                parts.push(part(rect(bar, slot * 0.6, (slot * 0.08).min(bar / 2.0), accent), DVec2::new(left + bar / 2.0, y), format!("Bar {}", chart.labels[i])));
                parts.push(part(label(theme, &chart.labels[i], font, theme.muted, TextAlign::Right, names * 0.92, false), DVec2::new(left - names / 2.0 - w * 0.01, y), "Label"));
                parts.push(part(label(theme, &number(chart.values[i]), font, theme.text, TextAlign::Left, w * 0.1, true), DVec2::new(left + bar + w * 0.06, y), "Value"));
            }
        }
    }
    parts
}

/// Turns parts into grouped elements inside the box whose centre, scale and rotation `base` gives.
fn place(parts: Vec<Part>, base: Transform, group: &str) -> Vec<Element> {
    let affine = base.affine();
    parts
        .into_iter()
        .map(|p| {
            let at = affine.transform_point2(p.at);
            let mut el = Element::new(p.kind).with_transform(Transform { x: at.x, y: at.y, scale: base.scale, rotation: base.rotation + p.rotation });
            el.name = p.name;
            el.group = Some(group.to_owned());
            el
        })
        .collect()
}

fn smart_kind(content: &Content) -> SmartKind {
    match content {
        Content::Chart(c) => SmartKind::Chart(c.clone()),
        Content::Table { rows, cols, header, .. } => SmartKind::Table(Table { rows: *rows, cols: *cols, header: *header }),
    }
}

fn parts_for(theme: &Theme, content: &Content, w: f64, h: f64) -> Vec<Part> {
    match content {
        Content::Chart(c) => chart_parts(theme, c, w, h),
        Content::Table { rows, cols, header, cells } => table_parts(theme, &Table { rows: *rows, cols: *cols, header: *header }, cells, w, h),
    }
}

/// Builds what the dialog describes: a new group in the middle of the view,
/// or the edited group redrawn where it stands.
fn apply(app: &mut GlideDeckApp, dialog: &SmartDialog) {
    let theme = app.theme();
    let kind = smart_kind(&dialog.content);
    let existing = dialog.target.as_ref().map(|g| (g.clone(), app.doc.group_members(g))).filter(|(_, m)| !m.is_empty());
    let (group, base, size) = match &existing {
        Some((group, members)) => {
            // The first object of the group is its backing box: it gives the place and the size.
            let backing = app.doc.get(&members[0]).cloned();
            let size = backing.as_ref().and_then(|b| b.kind.intrinsic_size()).unwrap_or(DVec2::new(720.0, 440.0));
            (group.clone(), backing.map(|b| b.transform).unwrap_or_default(), size)
        }
        None => {
            let size = match &dialog.content {
                Content::Chart(_) => DVec2::new(720.0, 440.0),
                Content::Table { rows, cols, .. } => DVec2::new(*cols as f64 * 200.0, *rows as f64 * 64.0),
            };
            let vp = app.viewport();
            let fit = (vp.x * 0.62 / size.x).min(vp.y * 0.62 / size.y).min(1.0);
            let base = Transform { x: app.camera.center.x, y: app.camera.center.y, scale: fit / app.camera.zoom, rotation: app.camera.rotation.to_degrees() };
            let prefix = if matches!(kind, SmartKind::Chart(_)) { "chart" } else { "table" };
            (app.doc.generate_id(prefix), base, size)
        }
    };
    // A table keeps its cell size when rows or columns are added.
    let size = match (&existing, &dialog.content, app.doc.smart.iter().find(|s| s.group == group).map(|s| &s.kind)) {
        (Some(_), Content::Table { rows, cols, .. }, Some(SmartKind::Table(old))) => {
            DVec2::new(size.x * *cols as f64 / old.cols.max(1) as f64, size.y * *rows as f64 / old.rows.max(1) as f64)
        }
        _ => size,
    };
    if let Some((_, members)) = &existing {
        for id in members {
            app.doc.remove(id);
        }
    }
    app.doc.smart.retain(|s| s.group != group);
    app.selection.clear();
    for el in place(parts_for(&theme, &dialog.content, size.x, size.y), base, &group) {
        let id = app.doc.add(el);
        app.selection.push(id);
    }
    app.doc.smart.push(Smart { group, kind });
    app.tool = Tool::Select;
}

// --- the dialog -------------------------------------------------------------------------

pub fn smart_window(app: &mut GlideDeckApp, ctx: &egui::Context) {
    let Some(mut dialog) = app.smart_dialog.take() else { return };
    let p = theme::palette(ctx);
    let editing = dialog.target.is_some();
    let is_table = matches!(dialog.content, Content::Table { .. });
    let title = match (is_table, editing) {
        (true, false) => "Insert a table",
        (true, true) => "Edit table",
        (false, false) => "Insert a chart",
        (false, true) => "Edit chart data",
    };
    let mut open = true;
    let (mut ok, mut cancel) = (false, false);
    egui::Window::new(RichText::new(title).font(theme::semibold(theme::TITLE)))
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -30.0))
        .show(ctx, |ui| {
            match &mut dialog.content {
                Content::Table { rows, cols, header, cells } => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Rows").color(p.text_muted));
                        ui.add(DragValue::new(rows).range(1..=MAX_ROWS));
                        ui.add_space(8.0);
                        ui.label(RichText::new("Columns").color(p.text_muted));
                        ui.add(DragValue::new(cols).range(1..=MAX_COLS));
                        ui.add_space(8.0);
                        ui.checkbox(header, "Header row");
                    });
                    ui.add_space(6.0);
                    egui::ScrollArea::both().max_height(320.0).max_width(640.0).show(ui, |ui| {
                        egui::Grid::new("table-cells").spacing([4.0, 4.0]).show(ui, |ui| {
                            for (r, row) in cells.iter_mut().enumerate().take(*rows) {
                                for (c, cell) in row.iter_mut().enumerate().take(*cols) {
                                    let hint = if *header && r == 0 { format!("Heading {}", c + 1) } else { String::new() };
                                    crate::bidi::singleline(ui, ("table-cell", r, c), cell, |e| e.hint_text(hint).desired_width(120.0));
                                }
                                ui.end_row();
                            }
                        });
                    });
                }
                Content::Chart(chart) => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Kind").color(p.text_muted));
                        for k in ChartKind::ALL {
                            ui.selectable_value(&mut chart.kind, k, k.label());
                        }
                    });
                    ui.add_space(6.0);
                    let mut remove = None;
                    egui::Grid::new("chart-data").num_columns(3).spacing([6.0, 4.0]).show(ui, |ui| {
                        ui.label(RichText::new("Label").size(theme::SMALL).color(p.text_muted));
                        ui.label(RichText::new("Value").size(theme::SMALL).color(p.text_muted));
                        ui.end_row();
                        let n = chart.len();
                        for i in 0..n {
                            crate::bidi::singleline(ui, ("chart-label", i), &mut chart.labels[i], |e| e.desired_width(170.0));
                            ui.add(DragValue::new(&mut chart.values[i]).speed(0.5).range(0.0..=f64::MAX).max_decimals(2));
                            if ui.add_enabled(n > 1, egui::Button::new(icon::TRASH).frame(false)).on_hover_text("Remove this row").clicked() {
                                remove = Some(i);
                            }
                            ui.end_row();
                        }
                    });
                    if let Some(i) = remove {
                        chart.labels.remove(i);
                        chart.values.remove(i);
                    }
                    if ui.add_enabled(chart.len() < MAX_POINTS, egui::Button::new(format!("{}  Add a row", icon::PLUS))).clicked() {
                        chart.labels.push(format!("Item {}", chart.len() + 1));
                        chart.values.push(10.0);
                        chart.values.truncate(chart.labels.len());
                    }
                }
            }
            ui.add_space(6.0);
            let note = if editing {
                "Updating redraws it in the theme's colors, at the place and size it has now."
            } else if is_table {
                "The table is a group of boxes and text: resize it by a corner, or double-click a cell to change its text."
            } else {
                "The chart is a group of shapes and text: resize it by a corner, and come back here to change the numbers."
            };
            ui.label(RichText::new(note).size(theme::SMALL).color(p.text_muted));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let label = match (is_table, editing) {
                    (true, false) => "Insert table",
                    (true, true) => "Update table",
                    (false, false) => "Insert chart",
                    (false, true) => "Update chart",
                };
                ok = ui.add(egui::Button::new(RichText::new(label).color(p.on_accent).font(theme::semibold(theme::BODY))).fill(p.accent).min_size(egui::vec2(110.0, 28.0))).clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
    if ok {
        apply(app, &dialog);
    } else if open && !cancel {
        app.smart_dialog = Some(dialog);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme() -> Theme {
        glide_core::theme::default_theme()
    }

    #[test]
    fn a_table_has_a_text_box_for_every_cell_in_reading_order() {
        let t = Table { rows: 3, cols: 2, header: true };
        let cells = vec![vec!["Name".to_owned(), "Score".to_owned()], vec!["Ada".to_owned(), "9".to_owned()], vec!["Lin".to_owned(), String::new()]];
        let parts = table_parts(&theme(), &t, &cells, 400.0, 180.0);
        let texts: Vec<&str> = parts.iter().filter_map(|p| if let ElementKind::Text(t) = &p.kind { Some(t.content.as_str()) } else { None }).collect();
        assert_eq!(texts, ["Name", "Score", "Ada", "9", "Lin", ""]);
        assert!(matches!(parts[0].kind, ElementKind::Rect(_)), "the backing box comes first");
        // Every part stays inside the table's box.
        assert!(parts.iter().all(|p| p.at.x.abs() <= 200.0 && p.at.y.abs() <= 90.0));
    }

    #[test]
    fn chart_bars_are_proportional_to_their_values() {
        let chart = Chart { kind: ChartKind::Column, labels: vec!["a".into(), "b".into()], values: vec![10.0, 20.0] };
        let parts = chart_parts(&theme(), &chart, 720.0, 440.0);
        let bars: Vec<f64> = parts.iter().filter(|p| p.name.starts_with("Bar ")).filter_map(|p| if let ElementKind::Rect(r) = &p.kind { Some(r.height) } else { None }).collect();
        assert_eq!(bars.len(), 2);
        assert!((bars[1] / bars[0] - 2.0).abs() < 1e-9, "twice the value, twice the bar");

        let line = Chart { kind: ChartKind::Line, ..chart.clone() };
        let parts = chart_parts(&theme(), &line, 720.0, 440.0);
        assert_eq!(parts.iter().filter(|p| matches!(p.kind, ElementKind::Line(_))).count(), 1, "two points, one segment");
        assert!(chart_parts(&theme(), &Chart::default(), 720.0, 440.0).len() == 1, "no data: just the box");
    }

    #[test]
    fn placing_keeps_parts_together_under_scale_and_rotation() {
        let base = Transform { x: 100.0, y: 50.0, scale: 2.0, rotation: 90.0 };
        let els = place(vec![part(rect(10.0, 10.0, 0.0, Color::rgb(0, 0, 0)), DVec2::new(10.0, 0.0), "p")], base, "g1");
        let pos = els[0].transform.position();
        assert!((pos - DVec2::new(100.0, 70.0)).length() < 1e-9, "10 to the right, doubled, turned a quarter: got {pos:?}");
        assert_eq!(els[0].group.as_deref(), Some("g1"));
        assert_eq!(els[0].transform.scale, 2.0);
    }
}
