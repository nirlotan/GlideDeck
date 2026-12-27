//! Visual design: typography, palette and egui styling.
//!
//! The UI uses the platform's own modern UI typeface (Segoe UI Variable on
//! Windows 11, SF Pro on macOS) loaded from the local system — nothing is
//! downloaded — with Phosphor icons bundled into the binary.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak, RichText, Sense, Shadow, Stroke,
    TextStyle, Theme, Visuals,
};
use eframe::epaint::text::VariationCoords;
use std::sync::Arc;

pub use egui_phosphor::regular as icon;

/// The icon for a slide transition style.
pub fn transition_icon(style: glide_core::TransitionStyle) -> &'static str {
    use glide_core::TransitionStyle as T;
    match style {
        T::Smooth => icon::WAVE_SINE,
        T::Direct => icon::ARROW_RIGHT,
        T::Cut => icon::LIGHTNING,
        T::Swoop => icon::ARROW_ARC_RIGHT,
        T::Spin => icon::ARROWS_CLOCKWISE,
        T::Fade => icon::CIRCLE_HALF,
        T::Punch => icon::TARGET,
    }
}

/// The family names of the two heavier weights of the UI typeface. The regular
/// weight is egui's own proportional family.
pub const MEDIUM: &str = "ui-medium";
pub const SEMIBOLD: &str = "ui-semibold";

// The type scale. Every text size in the editor is one of these five steps;
// only display sizes (22 and up) and icons drawn by hand are written out.
/// Section captions, key hints, the words under the tool rail's icons.
pub const CAPTION: f32 = 11.0;
/// Secondary text: hints, shortcuts, small labels.
pub const SMALL: f32 = 12.0;
/// Labels, buttons, menus, fields.
pub const BODY: f32 = 13.0;
/// The title of a panel, a card or a window section.
pub const TITLE: f32 = 15.0;
/// The heading of a window.
pub const HEADING: f32 = 18.0;

/// Semantic colors for one theme.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Window background behind panels (also canvas surround).
    pub app_bg: Color32,
    /// Top bar, tool rail, side panel, path strip.
    pub surface: Color32,
    /// Hover fills, inputs, cards on surfaces.
    pub surface_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
}

/// Daylight: white panels on cool grey, one cobalt accent.
pub const LIGHT: Palette = Palette {
    app_bg: Color32::from_rgb(0xE9, 0xEC, 0xEB),
    surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface_alt: Color32::from_rgb(0xF1, 0xF3, 0xF2),
    border: Color32::from_rgb(0xDD, 0xE1, 0xDF),
    text: Color32::from_rgb(0x14, 0x18, 0x1A),
    text_muted: Color32::from_rgb(0x64, 0x6D, 0x71),
    accent: Color32::from_rgb(0x1F, 0x4F, 0xFF),
    accent_soft: Color32::from_rgb(0xE8, 0xEE, 0xFF),
    on_accent: Color32::WHITE,
    danger: Color32::from_rgb(0xD9, 0x2D, 0x20),
};

/// Flightpath: deep navy panels, one aqua accent.
pub const DARK: Palette = Palette {
    app_bg: Color32::from_rgb(0x0A, 0x11, 0x1D),
    surface: Color32::from_rgb(0x11, 0x1B, 0x2C),
    surface_alt: Color32::from_rgb(0x18, 0x25, 0x3B),
    border: Color32::from_rgb(0x22, 0x32, 0x4E),
    text: Color32::from_rgb(0xE6, 0xED, 0xF4),
    text_muted: Color32::from_rgb(0x8F, 0xA2, 0xB8),
    accent: Color32::from_rgb(0x35, 0xD0, 0xBA),
    accent_soft: Color32::from_rgb(0x12, 0x3A, 0x40),
    on_accent: Color32::from_rgb(0x06, 0x20, 0x1B),
    danger: Color32::from_rgb(0xF8, 0x71, 0x71),
};

pub fn palette(ctx: &egui::Context) -> Palette {
    if ctx.theme() == Theme::Dark { DARK } else { LIGHT }
}

/// The medium weight: menu titles, buttons, tabs.
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

/// The semibold weight: headings, captions, primary buttons.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

/// A font file and where on its variation axes to draw it. A file without those
/// axes ignores them.
type Face = (&'static str, &'static [(&'static str, f32)]);

// The UI typeface in three weights, regular, medium and semibold: for each, the
// files to try, best first. A variable font gives all three from one file.

/// SF Pro at its text optical size, in the weights macOS itself uses.
#[cfg(target_os = "macos")]
const FACES: [&[Face]; 3] = [
    &[("/System/Library/Fonts/SFNS.ttf", &[("opsz", 17.0), ("wght", 400.0)]), ("/System/Library/Fonts/Helvetica.ttc", &[])],
    &[("/System/Library/Fonts/SFNS.ttf", &[("opsz", 17.0), ("wght", 510.0)])],
    &[("/System/Library/Fonts/SFNS.ttf", &[("opsz", 17.0), ("wght", 590.0)])],
];
/// Segoe UI Variable (Windows 11), else the Segoe UI files of older versions.
#[cfg(target_os = "windows")]
const FACES: [&[Face]; 3] = [
    &[(r"C:\Windows\Fonts\SegUIVar.ttf", &[("opsz", 10.5), ("wght", 400.0)]), (r"C:\Windows\Fonts\segoeui.ttf", &[])],
    &[(r"C:\Windows\Fonts\SegUIVar.ttf", &[("opsz", 10.5), ("wght", 500.0)])],
    &[(r"C:\Windows\Fonts\SegUIVar.ttf", &[("opsz", 10.5), ("wght", 600.0)]), (r"C:\Windows\Fonts\seguisb.ttf", &[]), (r"C:\Windows\Fonts\segoeuib.ttf", &[])],
];
/// Inter where it is installed, else DejaVu.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const FACES: [&[Face]; 3] = [
    &[
        ("/usr/share/fonts/truetype/inter/InterVariable.ttf", &[("wght", 400.0)]),
        ("/usr/share/fonts/truetype/inter/Inter-Regular.ttf", &[]),
        ("/usr/share/fonts/opentype/inter/Inter-Regular.otf", &[]),
        ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", &[]),
    ],
    &[
        ("/usr/share/fonts/truetype/inter/InterVariable.ttf", &[("wght", 500.0)]),
        ("/usr/share/fonts/truetype/inter/Inter-Medium.ttf", &[]),
        ("/usr/share/fonts/opentype/inter/Inter-Medium.otf", &[]),
    ],
    &[
        ("/usr/share/fonts/truetype/inter/InterVariable.ttf", &[("wght", 600.0)]),
        ("/usr/share/fonts/truetype/inter/Inter-SemiBold.ttf", &[]),
        ("/usr/share/fonts/opentype/inter/Inter-SemiBold.otf", &[]),
        ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", &[]),
    ],
];

fn read_first(paths: &[&str]) -> Option<Vec<u8>> {
    paths.iter().find_map(|p| std::fs::read(p).ok())
}

/// The first of `faces` whose file is there. A file is read once and shared by
/// every weight drawn from it (SF Pro is 8 MB); it stays for the life of the app.
fn load_face(faces: &[Face], files: &mut std::collections::HashMap<&'static str, Option<&'static [u8]>>) -> Option<FontData> {
    faces.iter().find_map(|&(path, coords)| {
        let bytes = (*files.entry(path).or_insert_with(|| std::fs::read(path).ok().map(|b| &*b.leak())))?;
        let tweak = FontTweak { coords: VariationCoords::new(coords.iter().copied()), ..Default::default() };
        Some(FontData::from_static(bytes).tweak(tweak))
    })
}

/// The UI typeface in its three weights, the script fallbacks and the icon fonts.
fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut files = std::collections::HashMap::new();
    let [regular, medium, semibold] = FACES.map(|faces| load_face(faces, &mut files));

    let mut regular_chain = fonts.families.entry(FontFamily::Proportional).or_default().clone();
    if let Some(data) = regular {
        fonts.font_data.insert("ui".into(), Arc::new(data));
        regular_chain.insert(0, "ui".into());
    }
    // A weight that is missing is drawn in the regular one.
    let mut heavier = |name: &str, data: Option<FontData>| {
        let mut chain = regular_chain.clone();
        if let Some(data) = data {
            fonts.font_data.insert(name.into(), Arc::new(data));
            chain.insert(0, name.into());
        }
        chain
    };
    let mut medium_chain = heavier("ui-medium", medium);
    let mut bold_chain = heavier("ui-bold", semibold);
    // Script fallbacks so every UI field can show Hebrew, Arabic, Indic and CJK
    // text (the primary UI face may not cover them). Loaded from local fonts.
    #[cfg(target_os = "windows")]
    let fallbacks: &[(&str, &[&str])] = &[
        ("fb-segoe", &[r"C:\Windows\Fonts\segoeui.ttf"]),
        ("fb-arial", &[r"C:\Windows\Fonts\arial.ttf"]),
        ("fb-indic", &[r"C:\Windows\Fonts\Nirmala.ttc"]),
        ("fb-thai", &[r"C:\Windows\Fonts\LeelawUI.ttf"]),
        ("fb-cjk", &[r"C:\Windows\Fonts\YuGothM.ttc", r"C:\Windows\Fonts\msyh.ttc"]),
        ("fb-korean", &[r"C:\Windows\Fonts\malgun.ttf"]),
        ("fb-symbols", &[r"C:\Windows\Fonts\seguisym.ttf"]),
    ];
    #[cfg(target_os = "macos")]
    let fallbacks: &[(&str, &[&str])] = &[
        ("fb-hebrew", &["/System/Library/Fonts/ArialHB.ttc", "/System/Library/Fonts/Supplemental/Arial Hebrew.ttc"]),
        ("fb-arabic", &["/System/Library/Fonts/GeezaPro.ttc", "/System/Library/Fonts/Supplemental/GeezaPro.ttc"]),
        ("fb-indic", &["/System/Library/Fonts/Kohinoor.ttc", "/System/Library/Fonts/Supplemental/DevanagariMT.ttc"]),
        ("fb-cjk", &["/System/Library/Fonts/Hiragino Sans GB.ttc", "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc"]),
        ("fb-korean", &["/System/Library/Fonts/AppleSDGothicNeo.ttc"]),
    ];
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let fallbacks: &[(&str, &[&str])] = &[
        ("fb-noto", &["/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf"]),
        ("fb-hebrew", &["/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf"]),
        ("fb-arabic", &["/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf"]),
        ("fb-cjk", &["/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"]),
    ];
    for (name, paths) in fallbacks {
        if let Some(bytes) = read_first(paths) {
            fonts.font_data.insert((*name).into(), Arc::new(FontData::from_owned(bytes)));
            regular_chain.push((*name).into());
            medium_chain.push((*name).into());
            bold_chain.push((*name).into());
        }
    }
    fonts.families.insert(FontFamily::Proportional, regular_chain);
    fonts.families.insert(FontFamily::Name(MEDIUM.into()), medium_chain);
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), bold_chain);
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    egui_phosphor::add_font_bytes_as_family(&mut fonts, "phosphor-light", egui_phosphor::bytes::light::FONT);
    egui_phosphor::add_font_bytes_as_family(&mut fonts, "phosphor-bold", egui_phosphor::bytes::bold::FONT);
    egui_phosphor::add_font_bytes_as_family(&mut fonts, "phosphor-fill", egui_phosphor::bytes::fill::FONT);

    // A serif face for theme previews (falls back to the UI font).
    let serif = read_first(&[
        r"C:\Windows\Fonts\georgia.ttf",
        "/System/Library/Fonts/Supplemental/Georgia.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
    ]);
    let mut serif_chain = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(bytes) = serif {
        fonts.font_data.insert("ui-serif".into(), Arc::new(FontData::from_owned(bytes)));
        serif_chain.insert(0, "ui-serif".into());
    }
    fonts.families.insert(FontFamily::Name("ui-serif".into()), serif_chain);
    // Icons must also resolve inside medium and semibold text.
    for family in [MEDIUM, SEMIBOLD] {
        if let Some(chain) = fonts.families.get_mut(&FontFamily::Name(family.into())) {
            chain.insert(1.min(chain.len()), "phosphor".into());
        }
    }
    fonts
}

/// Installs the system UI font in its three weights and the icon fonts. The
/// files are read once, however many windows (or tests) ask.
pub fn install_fonts(ctx: &egui::Context) {
    static FONTS: std::sync::OnceLock<FontDefinitions> = std::sync::OnceLock::new();
    ctx.set_fonts(FONTS.get_or_init(font_definitions).clone());
}

fn visuals(p: &Palette, dark: bool) -> Visuals {
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    let r = CornerRadius::same(6);
    v.panel_fill = p.surface;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = p.surface_alt;
    v.text_edit_bg_color = Some(p.surface_alt);
    v.faint_bg_color = p.surface_alt;
    v.code_bg_color = p.surface_alt;
    v.hyperlink_color = p.accent;
    v.error_fg_color = p.danger;
    let shadow_alpha = if dark { 120 } else { 28 };
    v.window_shadow = Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(shadow_alpha) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(shadow_alpha) };
    v.selection.bg_fill = if dark { p.accent.gamma_multiply(0.35) } else { p.accent_soft };
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.slider_trailing_fill = true;

    let hover = if dark { Color32::from_rgb(0x22, 0x32, 0x4E) } else { Color32::from_rgb(0xE6, 0xEA, 0xE8) };
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.weak_bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = p.surface_alt;
    w.inactive.weak_bg_fill = p.surface_alt;
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = r;

    w.hovered.bg_fill = hover;
    w.hovered.weak_bg_fill = hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.border);
    w.hovered.fg_stroke = Stroke::new(1.5, p.text);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.accent_soft;
    w.active.weak_bg_fill = p.accent_soft;
    w.active.bg_stroke = Stroke::new(1.0, p.accent);
    w.active.fg_stroke = Stroke::new(1.5, p.accent);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;

    w.open = w.active;
    v
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_visuals_of(Theme::Light, visuals(&LIGHT, false));
    ctx.set_visuals_of(Theme::Dark, visuals(&DARK, true));
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        style.spacing.menu_margin = egui::Margin::same(6);
        style.spacing.window_margin = egui::Margin::same(14);
        style.spacing.slider_width = 120.0;
        style.spacing.combo_width = 120.0;
        style.text_styles = [
            (TextStyle::Small, FontId::new(SMALL, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(BODY, FontFamily::Proportional)),
            (TextStyle::Button, medium(BODY)),
            (TextStyle::Heading, semibold(HEADING)),
            (TextStyle::Monospace, FontId::new(SMALL, FontFamily::Monospace)),
        ]
        .into();
        style.interaction.tooltip_delay = 0.35;
    });
}

/// A small uppercase-style section caption.
pub fn caption(ui: &mut egui::Ui, text: &str) {
    let p = palette(ui.ctx());
    ui.label(RichText::new(text.to_uppercase()).font(semibold(CAPTION)).color(p.text_muted).extra_letter_spacing(0.5));
}

// --- menus ------------------------------------------------------------------------------
//
// Every menu in the app is drawn with these: the top bar's menus, Export and
// Present, right-click menus and the small menus in the panels.

/// The width of a menu; a longer row widens it.
pub const MENU_WIDTH: f32 = 240.0;
const MENU_ROW: f32 = 28.0;

/// Sets up an open menu, or a submenu: one width, taller rows, a soft hover.
/// Call it first inside the menu.
pub fn menu_frame(ui: &mut egui::Ui) {
    ui.set_min_width(MENU_WIDTH);
    let spacing = ui.spacing_mut();
    spacing.button_padding = egui::vec2(8.0, 0.0);
    spacing.item_spacing = egui::vec2(8.0, 2.0);
    let widgets = &mut ui.visuals_mut().widgets;
    for w in [&mut widgets.hovered, &mut widgets.active] {
        w.corner_radius = CornerRadius::same(6);
        w.bg_stroke = Stroke::NONE;
    }
    // A row whose submenu is open looks hovered, not pressed.
    widgets.open = widgets.hovered;
}

/// A row before its shortcut, tick or caret: a muted icon column, then the label.
fn menu_button<'a>(glyph: &str, glyph_color: Color32, label: &str) -> egui::Button<'a> {
    let glyph = RichText::new(glyph).font(FontId::proportional(15.0)).color(glyph_color);
    let label = RichText::new(label).font(FontId::proportional(BODY));
    egui::Button::new((glyph, label)).gap(10.0).min_size(egui::vec2(0.0, MENU_ROW))
}

fn menu_hint(ui: &egui::Ui, text: &str) -> RichText {
    RichText::new(text).font(FontId::proportional(SMALL)).color(palette(ui.ctx()).text_muted)
}

/// A command in a menu: icon, label and the shortcut, if it has one. Choosing
/// it closes the menu; the response says whether it was chosen.
pub fn menu_row(ui: &mut egui::Ui, glyph: &str, label: &str, shortcut: Option<&str>, enabled: bool) -> egui::Response {
    let mut button = menu_button(glyph, palette(ui.ctx()).text_muted, label);
    if let Some(shortcut) = shortcut {
        button = button.right_text(menu_hint(ui, shortcut));
    }
    let response = ui.add_enabled(enabled, button);
    if response.clicked() {
        ui.close();
    }
    response
}

/// An option in a menu that is on or off: a tick in the icon column when on.
pub fn menu_check(ui: &mut egui::Ui, label: &str, shortcut: Option<&str>, on: bool) -> egui::Response {
    let p = palette(ui.ctx());
    // When off, the tick is still there, unseen, so the labels line up.
    let mut button = menu_button(icon::CHECK, if on { p.accent } else { Color32::TRANSPARENT }, label);
    if let Some(shortcut) = shortcut {
        button = button.right_text(menu_hint(ui, shortcut));
    }
    let response = ui.add(button);
    if response.clicked() {
        ui.close();
    }
    response
}

/// A row that opens a submenu.
pub fn menu_submenu(ui: &mut egui::Ui, glyph: &str, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    let caret = RichText::new(icon::CARET_RIGHT).font(FontId::proportional(SMALL)).color(palette(ui.ctx()).text_muted);
    let button = menu_button(glyph, palette(ui.ctx()).text_muted, label).right_text(caret);
    egui::containers::menu::SubMenuButton::from_button(button).ui(ui, |ui| {
        menu_frame(ui);
        add(ui)
    });
}

/// A hairline between groups of rows, inset to the rows' text.
pub fn menu_separator(ui: &mut egui::Ui) {
    // While a menu measures itself a hairline asks for no width, or it would stretch the menu.
    let width = if ui.is_sizing_pass() { 0.0 } else { ui.available_width() };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 7.0), Sense::hover());
    ui.painter().hline(rect.x_range().shrink(8.0), rect.center().y, Stroke::new(1.0, palette(ui.ctx()).border));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lays out `text` in `font` once the fonts are installed.
    fn width(ctx: &egui::Context, text: &str, font: FontId) -> f32 {
        let mut width = 0.0;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            width = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE).size().x;
        });
        output.textures_delta.clear();
        width
    }

    #[test]
    fn the_three_weights_differ() {
        let ctx = egui::Context::default();
        apply(&ctx);
        let word = "Hamburgefonstiv";
        let (regular, medium, semibold) = (width(&ctx, word, FontId::proportional(BODY)), width(&ctx, word, medium(BODY)), width(&ctx, word, semibold(BODY)));
        assert!(regular <= medium && medium <= semibold, "heavier is never narrower: {regular} {medium} {semibold}");
        // The system font of a Mac is always there, so there the weights are known to be real.
        #[cfg(target_os = "macos")]
        assert!(regular < medium && medium < semibold, "three real weights: {regular} {medium} {semibold}");
    }

    #[test]
    fn every_weight_shows_icons_and_other_scripts() {
        let ctx = egui::Context::default();
        apply(&ctx);
        for font in [FontId::proportional(BODY), medium(BODY), semibold(BODY)] {
            // A Phosphor icon is as wide as the text is tall; the box drawn for a missing glyph is narrower.
            let icon = width(&ctx, icon::CHECK, font.clone());
            assert!(icon > BODY * 0.9, "{font:?} draws icons ({icon} wide)");
            // A Mac always has a Hebrew face to fall back on: the letter is not drawn as the missing-glyph box.
            #[cfg(target_os = "macos")]
            assert!((width(&ctx, "\u{5E9}", font.clone()) - width(&ctx, "\u{10FFFD}", font.clone())).abs() > 0.1, "{font:?} draws Hebrew");
        }
    }
}
