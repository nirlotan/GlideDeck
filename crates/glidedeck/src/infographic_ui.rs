//! The "Bullets to infographic" window: a list on the left, every style drawn
//! live with it on the right. The same window turns a text box into an
//! infographic and changes the style or the list of an existing one.

use crate::app::GlideDeckApp;
use crate::galleries::{card_frame, icon_family, live_preview, new_slide_height, new_slide_tabs};
use crate::infographic::{self, InfographicStyle, ListSource, Misfit};
use crate::theme::{self, icon};
use eframe::egui::{self, Color32, FontId, RichText, Sense};
use glam::DVec2;
use glide_core::outline::{parse, Outline};
use glide_core::{Document, IconStyle, Step};
use std::hash::{DefaultHasher, Hash, Hasher};

/// What the previews show until there is a list.
const EXAMPLE: &str = "Four steps to a great talk\n- Pick one idea: Say it in a single sentence.\n- Tell a story: People remember people.\n- Cut 50% of the text: Your voice does the rest.\n- Practice aloud: 3 times is plenty.";

const HINT: &str = "My heading\n- First point: a few words about it\n- Second point: more words\n- Third point";

/// Where a chosen style goes.
#[derive(Clone, Debug)]
enum Target {
    NewSlide,
    /// A text box; `here` redraws its slide instead of adding one.
    Convert { source: ListSource, here: bool },
    Restyle { frame: String, style: InfographicStyle },
}

#[derive(Clone, Debug)]
pub struct InfographicDialog {
    pub source: String,
    /// Icons chosen by hand, by the bullet's title.
    icons: Vec<(String, String)>,
    target: Target,
    /// How each style takes the list, for the list and theme of the stamp.
    fits: (u64, Vec<Option<Misfit>>),
    focus: bool,
}

impl InfographicDialog {
    fn new(outline: Option<&Outline>, target: Target) -> Self {
        InfographicDialog {
            source: outline.map(Outline::to_text).unwrap_or_default(),
            icons: outline.map(|o| o.bullets.iter().filter_map(|b| Some((title_of(b), b.icon.clone()?))).collect()).unwrap_or_default(),
            target,
            fits: (0, Vec::new()),
            focus: true,
        }
    }

    /// The list as typed, with the chosen icons.
    fn outline(&self) -> Outline {
        let mut o = parse(&self.source);
        let mut icons = self.icons.clone();
        for b in &mut o.bullets {
            if let Some(k) = icons.iter().position(|(title, _)| *title == title_of(b)) {
                b.icon = Some(icons.remove(k).1);
            }
        }
        o
    }
}

/// What a bullet is known by: its title, or its text when it has none.
fn title_of(b: &glide_core::outline::Bullet) -> String {
    let s = if b.title.is_empty() { &b.text } else { &b.title };
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The infographic slide the selection is on (or is).
pub fn selected_infographic(app: &GlideDeckApp) -> Option<String> {
    let id = app.selection.first()?;
    let el = app.doc.get(id)?;
    if !el.kind.is_frame() && !infographic::is_part(&el.name) {
        return None;
    }
    let frame = infographic::slide_of(&app.doc, id)?;
    infographic::read(&app.doc, &frame).map(|_| frame)
}

/// The selected text box, if it reads as a list and isn't in an infographic.
pub fn selected_list(app: &GlideDeckApp) -> Option<ListSource> {
    let [id] = app.selection.as_slice() else { return None };
    if infographic::is_part(&app.doc.get(id)?.name) && selected_infographic(app).is_some() {
        return None;
    }
    infographic::list_source(&app.doc, id)
}

/// Opens the window for a new slide, with the list put aside if there is one,
/// or closes it.
pub fn toggle(app: &mut GlideDeckApp) {
    app.infographic = match app.infographic {
        Some(_) => None,
        None => Some(app.infographic_draft.take().unwrap_or_else(|| InfographicDialog::new(None, Target::NewSlide))),
    };
    app.show_layouts = false;
}

/// Closes the window, keeping a list typed for a new slide for next time.
pub fn put_aside(app: &mut GlideDeckApp) {
    if let Some(mut d) = app.infographic.take()
        && matches!(d.target, Target::NewSlide)
    {
        d.focus = true;
        app.infographic_draft = Some(d);
    }
    if app.icon_picker.bullet.take().is_some() {
        app.icon_picker.open = false;
    }
}

/// Opens the window on the selection: an infographic to change, or a text box
/// to turn into one. Returns false if it is neither.
pub fn open_selected(app: &mut GlideDeckApp) -> bool {
    app.stop_text_edit();
    if let Some(frame) = selected_infographic(app)
        && let Some((style, outline)) = infographic::read(&app.doc, &frame)
    {
        app.infographic = Some(InfographicDialog::new(Some(&outline), Target::Restyle { frame, style }));
    } else if let Some(source) = selected_list(app) {
        let here = source.alone;
        app.infographic = Some(InfographicDialog::new(Some(&source.outline.clone()), Target::Convert { source, here }));
    } else {
        return false;
    }
    true
}

/// Gives bullet `index` of the open window an icon picked in the icon library.
pub fn set_icon(app: &mut GlideDeckApp, index: usize, name: String) {
    let Some(d) = &mut app.infographic else { return };
    let outline = d.outline();
    let Some(b) = outline.bullets.get(index) else { return };
    let title = title_of(b);
    // The nth bullet of that title has the nth icon of that title.
    let nth = outline.bullets[..index].iter().filter(|o| title_of(o) == title && o.icon.is_some()).count();
    match d.icons.iter_mut().filter(|(t, _)| *t == title).nth(nth) {
        Some(slot) => slot.1 = name,
        None => d.icons.push((title, name)),
    }
}

/// Puts the list on the canvas in `style`.
fn apply(app: &mut GlideDeckApp, ctx: &egui::Context, target: &Target, style: InfographicStyle, outline: &Outline) -> Result<(), Misfit> {
    app.stop_text_edit();
    let redrawn = match target {
        Target::Restyle { frame, .. } => Some((frame.clone(), Vec::new())),
        Target::Convert { source, here: true } => source.frame.clone().map(|f| (f, source.parts.clone())),
        _ => None,
    };
    if let Some((frame, replace)) = redrawn {
        infographic::redraw(&mut app.doc, &frame, style, outline, &mut app.renderer.text, &replace)?;
        app.selection = vec![frame];
        app.notify(ctx, format!("{} infographic", style.label()));
        return Ok(());
    }
    if let Target::Convert { source, .. } = target
        && let Some(step) = source.frame.as_ref().and_then(|f| app.doc.path.iter().position(|s| s.frame == *f))
    {
        app.current_step = Some(step);
    }
    let slot = app.new_slide_slot();
    let id = infographic::place(&mut app.doc, style, outline, &mut app.renderer.text, slot)?;
    app.insert_step(&id);
    if let Some(i) = app.current_step {
        app.go_to_step(i);
    }
    Ok(())
}

pub fn infographic_window(app: &mut GlideDeckApp, ctx: &egui::Context, frame: &eframe::Frame) {
    // The slide being changed may have been deleted or undone.
    let gone = match app.infographic.as_ref().map(|d| &d.target) {
        None => return,
        Some(Target::Restyle { frame, .. }) => app.doc.get(frame).is_none(),
        Some(Target::Convert { source, .. }) => app.doc.get(&source.parts[0]).is_none(),
        Some(Target::NewSlide) => false,
    };
    if gone {
        app.infographic = None;
        return;
    }
    let Some(mut d) = app.infographic.take() else { return };
    let p = theme::palette(ctx);
    let ppp = ctx.pixels_per_point();
    let deck_theme = app.theme();
    let typed = d.outline();
    let example = typed.bullets.is_empty() && typed.title.is_empty();
    let shown = if example { parse(EXAMPLE) } else { typed.clone() };

    // Everything the previews depend on.
    let mut h = DefaultHasher::new();
    format!("{shown:?}{deck_theme:?}{ppp}").hash(&mut h);
    let stamp = h.finish();
    if d.fits.0 != stamp {
        let text = &mut app.renderer.text;
        d.fits = (stamp, InfographicStyle::ALL.iter().map(|s| infographic::build(*s, &shown, &deck_theme, text).err()).collect());
    }

    let title = match d.target {
        Target::NewSlide => "New slide",
        Target::Convert { .. } => "Turn into infographic",
        Target::Restyle { .. } => "Change infographic",
    };
    let screen = ctx.content_rect();
    let size = egui::vec2(224.0, 126.0);
    const LIST_WIDTH: f32 = 300.0;
    let cols = (((screen.width() - LIST_WIDTH - 90.0) / (size.x + 12.0)).floor() as usize).clamp(1, 3);
    let height = new_slide_height(ctx);
    let new_slide = matches!(d.target, Target::NewSlide);
    let mut elsewhere = None;
    let mut open = true;
    let mut chosen = None;
    egui::Window::new(RichText::new(format!("{}  {title}", if new_slide { icon::FRAME_CORNERS } else { icon::SPARKLE })).font(theme::semibold(theme::TITLE)))
        .id(egui::Id::new("infographic-window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            if new_slide {
                elsewhere = new_slide_tabs(ui, false);
            }
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(egui::vec2(LIST_WIDTH, height), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(LIST_WIDTH);
                    ui.label(RichText::new("Your list").font(theme::semibold(theme::BODY)));
                    let icons_height = 34.0 * typed.bullets.len().clamp(1, 8).div_ceil(2) as f32 + 34.0;
                    let options = if matches!(d.target, Target::Convert { .. }) { 58.0 } else { 0.0 };
                    let field = (height - icons_height - options - 96.0).max(120.0);
                    egui::ScrollArea::vertical().id_salt("infographic-list").max_height(field).min_scrolled_height(field).auto_shrink([false, true]).show(ui, |ui| {
                        let r = crate::bidi::multiline(ui, "infographic-source", &mut d.source, |e| {
                            e.hint_text(HINT).desired_width(f32::INFINITY).desired_rows((field / 18.0) as usize)
                        });
                        if std::mem::take(&mut d.focus) {
                            r.request_focus();
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new("One bullet per line. “Title: text” adds a sentence to a bullet, and a first line above the bullets is the heading.").size(theme::SMALL).color(p.text_muted));
                    if !typed.bullets.is_empty() {
                        ui.add_space(6.0);
                        ui.label(RichText::new("Icons, click to change").size(theme::SMALL).color(p.text_muted));
                        let icons = crate::icon_match::pick(&typed.bullets);
                        egui::Grid::new("infographic-icons").num_columns(2).spacing([6.0, 4.0]).show(ui, |ui| {
                            for (i, (b, name)) in typed.bullets.iter().zip(&icons).enumerate().take(8) {
                                if icon_button(ui, name, &title_of(b), i).clicked() {
                                    app.icon_picker.open = true;
                                    app.icon_picker.replace = None;
                                    app.icon_picker.style = IconStyle::Fill;
                                    app.icon_picker.bullet = Some(i);
                                }
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                    }
                    if let Target::Convert { source, here } = &mut d.target
                        && source.frame.is_some()
                    {
                        ui.add_space(6.0);
                        ui.radio_value(here, true, "Replace the list on this slide");
                        ui.radio_value(here, false, "Add a new slide");
                    }
                });
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    let note = match (example, &d.target) {
                        (true, _) => "An example. Type or paste a list to see your own words.".to_owned(),
                        (_, Target::NewSlide) => format!("Click a style to add the slide, in the colors of “{}”.", deck_theme.name),
                        _ => format!("Click a style to use it, in the colors of “{}”.", deck_theme.name),
                    };
                    ui.label(RichText::new(note).color(p.text_muted));
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().id_salt("infographic-styles").max_height(height - 28.0).min_scrolled_height(height - 28.0).auto_shrink([false, true]).show(ui, |ui| {
                        ui.set_width(cols as f32 * (size.x + 12.0));
                        egui::Grid::new("infographic-grid").num_columns(cols).spacing([12.0, 10.0]).show(ui, |ui| {
                            for (i, style) in InfographicStyle::ALL.into_iter().enumerate() {
                                let misfit = d.fits.1.get(i).copied().flatten();
                                let current = matches!(&d.target, Target::Restyle { style: s, .. } if *s == style);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    if style_card(app, ui, frame, style, misfit, current, size, ppp, stamp, &shown, &deck_theme).clicked() && misfit.is_none() {
                                        chosen = Some(style);
                                    }
                                });
                                if i % cols == cols - 1 {
                                    ui.end_row();
                                }
                            }
                        });
                    });
                });
            });
        });
    if let Some(style) = chosen {
        match apply(app, ctx, &d.target, style, &shown) {
            Ok(()) => {
                app.icon_picker.bullet = None;
                return;
            }
            Err(why) => app.notify(ctx, why.reason()),
        }
    }
    if let Some(action) = elsewhere {
        app.infographic = Some(d);
        put_aside(app);
        app.perform(ctx, action);
        return;
    }
    if open {
        app.infographic = Some(d);
    } else if app.icon_picker.bullet.take().is_some() {
        app.icon_picker.open = false;
    }
}

/// A bullet's icon and the start of its title.
fn icon_button(ui: &mut egui::Ui, name: &str, title: &str, i: usize) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(146.0, 28.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Change icon {}", i + 1)));
    ui.painter().rect_filled(rect, 7, if resp.hovered() { p.accent_soft } else { p.surface_alt });
    if let Some((_, glyph)) = glide_render::ICONS.iter().find(|(n, _)| *n == name) {
        ui.painter().text(rect.left_center() + egui::vec2(16.0, 0.0), egui::Align2::CENTER_CENTER, glyph.to_string(), FontId::new(theme::HEADING, icon_family(IconStyle::Fill)), p.accent);
    }
    let mut job = egui::text::LayoutJob::simple_singleline(title.to_owned(), FontId::proportional(theme::SMALL), p.text);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 38.0);
    crate::bidi::split_rtl_sections(&mut job);
    let galley = ui.painter().layout_job(job);
    let (galley, _) = crate::bidi::reorder(galley, rect.width() - 38.0);
    let at = egui::pos2(rect.left() + 32.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, p.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[allow(clippy::too_many_arguments)]
fn style_card(
    app: &mut GlideDeckApp,
    ui: &mut egui::Ui,
    frame: &eframe::Frame,
    style: InfographicStyle,
    misfit: Option<Misfit>,
    current: bool,
    size: egui::Vec2,
    ppp: f32,
    stamp: u64,
    shown: &Outline,
    deck_theme: &glide_core::Theme,
) -> egui::Response {
    let p = theme::palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(size, if misfit.is_none() { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, misfit.is_none(), format!("Use style {}", style.label())));
    // A style that can't hold the list shows the example, dimmed.
    let (outline, stamp) = if misfit.is_some() { (parse(EXAMPLE), stamp ^ 1) } else { (shown.clone(), stamp) };
    let th = deck_theme.clone();
    let tex = live_preview(app, frame, &format!("infographic:{}", style.id()), stamp, size, ppp, move |text| {
        let mut doc = Document::new("preview");
        glide_core::theme::apply_theme(&mut doc, &th);
        if let Ok(id) = infographic::place(&mut doc, style, &outline, text, (DVec2::ZERO, crate::design::LAYOUT_W, 0.0)) {
            doc.path.push(Step::new(id));
        }
        doc
    });
    if let Some(tex) = tex {
        let tint = if misfit.is_some() { Color32::from_white_alpha(60) } else { Color32::WHITE };
        egui::Image::new(egui::load::SizedTexture::new(tex, size)).corner_radius(8).tint(tint).paint_at(ui, rect);
    }
    card_frame(ui, rect, misfit.is_none() && resp.hovered(), current);
    if let Some(why) = misfit {
        let font = theme::semibold(theme::SMALL);
        let galley = ui.painter().layout_no_wrap(why.reason(), font, p.text);
        let badge = egui::Rect::from_center_size(rect.center(), galley.size() + egui::vec2(20.0, 12.0));
        ui.painter().rect_filled(badge, 8, p.surface);
        ui.painter().galley(badge.min + egui::vec2(10.0, 6.0), galley, p.text);
    }
    let name = if current { format!("{}  (now)", style.label()) } else { style.label().to_owned() };
    let muted = misfit.is_some();
    ui.label(RichText::new(name).font(theme::semibold(theme::SMALL)).color(if muted { p.text_muted } else { p.text }));
    ui.label(RichText::new(style.blurb()).size(theme::SMALL).color(p.text_muted));
    if muted { resp } else { resp.on_hover_cursor(egui::CursorIcon::PointingHand) }
}
