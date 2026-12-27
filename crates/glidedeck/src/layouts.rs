//! Slide layouts: ready-made, themed slide content authored in a 1600 × 900
//! frame centred on the origin, plus the small element helpers that templates
//! share with them.

use glam::DVec2;
use glide_core::theme::ink_on;
use glide_core::{
    Aabb, Color, Document, Element, ElementKind, EllipseShape, Frame, Icon, IconStyle, ListStyle, RectShape, Shadow, Stroke, TextAlign,
    TextRole, Theme, Transform,
};

/// Layouts are authored in a 1600 × 900 frame centred on the origin.
pub const LAYOUT_W: f64 = 1600.0;
#[cfg(test)]
pub const LAYOUT_H: f64 = 900.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutKind {
    Title,
    Section,
    ThreePoints,
    BigNumber,
    Quote,
    Agenda,
    Timeline,
    ImageText,
    Comparison,
    Quadrants,
    Bento,
    Dashboard,
    Team,
    HubSpokes,
    Cycle,
    Venn,
    Pyramid,
    Process,
    Staircase,
    WindingRoad,
}

impl LayoutKind {
    /// Gallery order: grouped by [`LayoutKind::category`].
    pub const ALL: [LayoutKind; 20] = [
        LayoutKind::Title,
        LayoutKind::Section,
        LayoutKind::Quote,
        LayoutKind::BigNumber,
        LayoutKind::ImageText,
        LayoutKind::Agenda,
        LayoutKind::ThreePoints,
        LayoutKind::Comparison,
        LayoutKind::Quadrants,
        LayoutKind::Bento,
        LayoutKind::Dashboard,
        LayoutKind::Team,
        LayoutKind::HubSpokes,
        LayoutKind::Cycle,
        LayoutKind::Venn,
        LayoutKind::Pyramid,
        LayoutKind::Timeline,
        LayoutKind::Process,
        LayoutKind::Staircase,
        LayoutKind::WindingRoad,
    ];

    pub const CATEGORIES: [&'static str; 4] = ["Basics", "Grids", "Diagrams", "Flows"];

    pub fn label(self) -> &'static str {
        match self {
            LayoutKind::Title => "Title",
            LayoutKind::Section => "Section",
            LayoutKind::ThreePoints => "Three points",
            LayoutKind::BigNumber => "Big number",
            LayoutKind::Quote => "Quote",
            LayoutKind::Agenda => "Agenda",
            LayoutKind::Timeline => "Timeline",
            LayoutKind::ImageText => "Image + text",
            LayoutKind::Comparison => "Comparison",
            LayoutKind::Quadrants => "Quadrants",
            LayoutKind::Bento => "Bento grid",
            LayoutKind::Dashboard => "Dashboard",
            LayoutKind::Team => "Team",
            LayoutKind::HubSpokes => "Hub & spokes",
            LayoutKind::Cycle => "Cycle",
            LayoutKind::Venn => "Venn",
            LayoutKind::Pyramid => "Pyramid",
            LayoutKind::Process => "Process",
            LayoutKind::Staircase => "Staircase",
            LayoutKind::WindingRoad => "Winding road",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            LayoutKind::Title | LayoutKind::Section | LayoutKind::Quote | LayoutKind::BigNumber | LayoutKind::ImageText | LayoutKind::Agenda => "Basics",
            LayoutKind::ThreePoints | LayoutKind::Comparison | LayoutKind::Quadrants | LayoutKind::Bento | LayoutKind::Dashboard | LayoutKind::Team => "Grids",
            LayoutKind::HubSpokes | LayoutKind::Cycle | LayoutKind::Venn | LayoutKind::Pyramid => "Diagrams",
            LayoutKind::Timeline | LayoutKind::Process | LayoutKind::Staircase | LayoutKind::WindingRoad => "Flows",
        }
    }
}

// --- element helpers ---------------------------------------------------------------

pub(crate) fn at(x: f64, y: f64) -> Transform {
    Transform { x, y, scale: 1.0, rotation: 0.0 }
}

pub(crate) fn turned(x: f64, y: f64, rotation: f64) -> Transform {
    Transform { x, y, scale: 1.0, rotation }
}

pub(crate) fn text(theme: &Theme, role: TextRole, content: &str, size: Option<f64>, align: TextAlign, wrap: Option<f64>) -> ElementKind {
    let mut t = theme.text_style(role);
    t.content = content.into();
    if let Some(s) = size {
        t.font_size = s;
    }
    t.align = align;
    t.max_width = wrap;
    ElementKind::Text(t)
}

/// A bulleted text box.
pub(crate) fn bullets(theme: &Theme, content: &str, size: f64, wrap: f64) -> ElementKind {
    let mut kind = text(theme, TextRole::Body, content, Some(size), TextAlign::Left, Some(wrap));
    if let ElementKind::Text(t) = &mut kind {
        t.list = ListStyle::Bullet;
    }
    kind
}

/// Gives a text box a fixed color (and weight). The role is dropped so a theme
/// switch remaps the color through the theme slots instead of resetting it.
pub(crate) fn colored(mut kind: ElementKind, color: Color, weight: Option<u16>) -> ElementKind {
    if let ElementKind::Text(t) = &mut kind {
        t.color = color;
        t.role = None;
        if let Some(w) = weight {
            t.weight = w;
        }
    }
    kind
}

pub(crate) fn weighted(mut kind: ElementKind, weight: u16) -> ElementKind {
    if let ElementKind::Text(t) = &mut kind {
        t.weight = weight;
    }
    kind
}

pub(crate) fn named(kind: ElementKind, name: &str, t: Transform) -> Element {
    let mut e = Element::new(kind).with_transform(t);
    e.name = name.into();
    e
}

pub(crate) fn shadowed(mut el: Element, shadow: Shadow) -> Element {
    el.shadow = Some(shadow);
    el
}

pub(crate) fn card(theme: &Theme, w: f64, h: f64) -> ElementKind {
    rect(w, h, 28.0, theme.surface)
}

pub(crate) fn rect(w: f64, h: f64, corner_radius: f64, fill: Color) -> ElementKind {
    ElementKind::Rect(RectShape { width: w, height: h, corner_radius, fill: Some(fill), ..Default::default() })
}

pub(crate) fn circle(d: f64, fill: Option<Color>, stroke: Option<(Color, f64)>) -> ElementKind {
    ElementKind::Ellipse(EllipseShape { width: d, height: d, fill, stroke: stroke.map(|(color, width)| Stroke { color, width }), ..Default::default() })
}

pub(crate) fn icon(name: &str, size: f64, color: Color, style: IconStyle) -> ElementKind {
    ElementKind::Icon(Icon { name: name.into(), style, size, color })
}

pub(crate) fn tint(c: Color, alpha: u8) -> Color {
    Color::rgba(c.r(), c.g(), c.b(), alpha)
}

/// A straight line from `a` to `b`, drawn as a thin rotated pill.
pub(crate) fn connector(a: DVec2, b: DVec2, width: f64, color: Color) -> Element {
    let d = b - a;
    let mid = (a + b) * 0.5;
    named(rect(d.length(), width, width / 2.0, color), "Connector", turned(mid.x, mid.y, d.to_angle().to_degrees()))
}

/// Every layout and infographic keeps to these left and right margins,
/// unless it fills the slide.
pub(crate) const LEFT: f64 = -720.0;
pub(crate) const RIGHT: f64 = 720.0;

/// A faint fill that text can sit on. A tint of the heading color rather than
/// of an accent: it stays readable when the slide moves between a light and a
/// dark theme, and leaves the accent to the one thing that matters.
pub(crate) fn wash(theme: &Theme, alpha: u8) -> Color {
    tint(theme.heading, alpha)
}

/// A large figure. Always in the body font: many serif fonts have old-style
/// figures, which dance around the line when set this big.
pub(crate) fn figure(theme: &Theme, content: &str, size: f64, align: TextAlign, wrap: Option<f64>, color: Option<Color>) -> ElementKind {
    let mut kind = text(theme, TextRole::Body, content, Some(size), align, wrap);
    if let ElementKind::Text(t) = &mut kind {
        t.weight = 800;
        t.line_height = 1.0;
        if let Some(c) = color {
            t.color = c;
        }
    }
    kind
}

/// A label on an accent-colored shape. It keeps its role, and with it its
/// font; its color follows the shape's when the theme changes.
fn inked(mut kind: ElementKind, fill: Color) -> ElementKind {
    if let ElementKind::Text(t) = &mut kind {
        t.color = ink_on(fill);
    }
    kind
}

/// A layout being drawn. Positions are those of the left edge and the middle
/// of a line, so that everything lines up on the left.
struct Page<'a> {
    theme: &'a Theme,
    out: Vec<Element>,
}

impl Page<'_> {
    fn put(&mut self, name: &str, kind: ElementKind, x: f64, y: f64) {
        self.out.push(named(kind, name, at(x, y)));
    }

    /// Text in a box `w` wide.
    #[allow(clippy::too_many_arguments)]
    fn text(&mut self, name: &str, role: TextRole, content: &str, size: f64, x: f64, y: f64, w: f64) {
        let mut kind = text(self.theme, role, content, Some(size), TextAlign::Left, Some(w));
        if let (ElementKind::Text(t), TextRole::Heading) = (&mut kind, role) {
            t.weight = 700;
            t.line_height = 1.1;
        }
        self.put(name, kind, x + w / 2.0, y);
    }

    /// The slide's heading, in the same place on every layout.
    fn heading(&mut self, content: &str) {
        self.text("Heading", TextRole::Heading, content, 68.0, LEFT, -362.0, RIGHT - LEFT);
    }

    /// A figure whose own edge, not the space around it, is at `x`.
    #[allow(clippy::too_many_arguments)]
    fn figure(&mut self, name: &str, content: &str, size: f64, x: f64, y: f64, w: f64, color: Option<Color>) {
        self.put(name, figure(self.theme, content, size, TextAlign::Left, Some(w), color), x - size * 0.05 + w / 2.0, y);
    }

    fn icon(&mut self, name: &str, glyph: &str, size: f64, x: f64, y: f64, color: Color) {
        self.put(name, icon(glyph, size, color, IconStyle::Fill), x + size / 2.0, y);
    }

    /// A filled box by its top-left corner.
    #[allow(clippy::too_many_arguments)]
    fn block(&mut self, name: &str, x: f64, y: f64, w: f64, h: f64, radius: f64, fill: Color) {
        self.put(name, rect(w, h, radius, fill), x + w / 2.0, y + h / 2.0);
    }

    /// A hairline between parts.
    fn rule(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.block("Divider", x, y, w.max(2.0), h.max(2.0), 0.0, tint(self.theme.heading, 0x46));
    }

    /// A raised card for a grid of tiles.
    #[allow(clippy::too_many_arguments)]
    fn tile(&mut self, name: &str, x: f64, y: f64, w: f64, h: f64) {
        self.out.push(shadowed(named(card(self.theme, w, h), name, at(x + w / 2.0, y + h / 2.0)), Shadow::soft()));
    }
}

/// The content of a layout in layout-local coordinates (frame excluded).
///
/// They share one design: headings top left, one accent for what matters
/// most, and hairlines and space rather than boxes to keep things apart.
pub fn layout_elements(kind: LayoutKind, theme: &Theme) -> Vec<Element> {
    let accent = theme.accents[0];
    let accent_text = theme.accent_text();
    let ink = theme.heading;
    let mut p = Page { theme, out: Vec::new() };
    // `n` columns across the slide with `gap` between them: left edge and width.
    let column = |i: usize, n: usize, gap: f64| {
        let w = (RIGHT - LEFT + gap) / n as f64 - gap;
        (LEFT + (w + gap) * i as f64, w)
    };
    match kind {
        LayoutKind::Title => {
            p.put("Title", text(theme, TextRole::Title, "Your big idea", Some(148.0), TextAlign::Center, None), 0.0, -40.0);
            p.put("Accent bar", rect(120.0, 10.0, 0.0, accent), 0.0, -190.0);
            p.put("Subtitle", text(theme, TextRole::Subtitle, "A subtitle that sets the scene", Some(44.0), TextAlign::Center, None), 0.0, 110.0);
        }
        LayoutKind::Section => {
            p.figure("Number", "01", 300.0, LEFT, -165.0, 900.0, Some(accent_text));
            p.rule(LEFT, 30.0, RIGHT - LEFT, 2.0);
            p.text("Heading", TextRole::Heading, "Section title", 104.0, LEFT, 125.0, RIGHT - LEFT);
            p.text("Subtitle", TextRole::Subtitle, "What this part of the story is about", 40.0, LEFT, 235.0, RIGHT - LEFT);
        }
        LayoutKind::Quote => {
            p.icon("Quote mark", "quotes", 130.0, LEFT, -250.0, accent);
            p.text("Quote", TextRole::Quote, "Simplicity is the ultimate sophistication — and the best stories zoom in on exactly one idea.", 72.0, LEFT, 10.0, 1340.0);
            p.text("Attribution", TextRole::Caption, "— Someone worth quoting", 34.0, LEFT, 240.0, 1340.0);
        }
        LayoutKind::BigNumber => {
            p.text("Label", TextRole::Caption, "The number that matters", 40.0, LEFT, -300.0, RIGHT - LEFT);
            p.figure("Number", "87%", 440.0, LEFT, -40.0, RIGHT - LEFT, Some(accent_text));
            p.text("Caption", TextRole::Subtitle, "of teams shipped faster after switching", 52.0, LEFT, 255.0, 1200.0);
        }
        LayoutKind::ImageText => {
            // The picture fills its half of the slide.
            p.block("Image placeholder", 40.0, -450.0, 760.0, 900.0, 0.0, wash(theme, 0x0E));
            p.put("Image icon", icon("image", 120.0, tint(theme.muted, 0xB0), IconStyle::Light), 420.0, -30.0);
            p.put("Hint", text(theme, TextRole::Caption, "Paste or drop an image here", Some(28.0), TextAlign::Center, None), 420.0, 75.0);
            p.text("Heading", TextRole::Heading, "A picture\nand a point", 80.0, LEFT, -150.0, 660.0);
            p.put("Points", bullets(theme, "Lead with the visual\nKeep each line short\nOne idea per slide", 40.0, 660.0), LEFT + 330.0, 80.0);
        }
        LayoutKind::Agenda => {
            p.text("Heading", TextRole::Heading, "Agenda", 104.0, LEFT, -335.0, RIGHT - LEFT);
            for (i, item) in ["Where we are", "What we learned", "Where we go next", "Questions"].iter().enumerate() {
                let top = AGENDA_TOP + AGENDA_ROW * i as f64;
                if i == 0 {
                    p.block("Rule", LEFT, top - 3.0, RIGHT - LEFT, 6.0, 0.0, ink);
                } else {
                    p.rule(LEFT, top - 1.0, RIGHT - LEFT, 2.0);
                }
                p.figure("Number", &(i + 1).to_string(), 72.0, LEFT, top + AGENDA_ROW / 2.0, 130.0, Some(accent_text));
                p.text("Item", TextRole::Heading, item, 56.0, LEFT + 170.0, top + AGENDA_ROW / 2.0, 900.0);
            }
        }
        LayoutKind::ThreePoints => {
            p.heading("Three things to remember");
            let items = [("lightning", "Fast", "Explain the first point in a sentence or two."), ("shield-check", "Safe", "Back it up with a short, concrete detail."), ("heart", "Loved", "Close with why it matters to the audience.")];
            for (i, (glyph, title, body)) in items.iter().enumerate() {
                let (x, w) = column(i, 3, 80.0);
                if i > 0 {
                    p.rule(x - 41.0, -160.0, 2.0, 470.0);
                }
                p.icon(&format!("Icon {}", i + 1), glyph, 120.0, x, -100.0, accent);
                p.text("Card title", TextRole::Heading, title, 60.0, x, 60.0, w);
                p.text("Card body", TextRole::Body, body, 34.0, x, 185.0, w);
            }
        }
        LayoutKind::Comparison => {
            p.heading("Two ways forward");
            let sides = [
                ("check-circle", "Option A", "Faster to ship\nProven technology\nLower upfront cost"),
                ("rocket-launch", "Option B", "Bigger long-term upside\nNew capabilities\nRoom to grow"),
            ];
            p.rule(-1.0, -210.0, 2.0, 600.0);
            for (i, (glyph, title, body)) in sides.iter().enumerate() {
                let (x, w) = column(i, 2, 200.0);
                p.icon(&format!("Icon {}", i + 1), glyph, 100.0, x, -150.0, if i == 0 { ink } else { accent });
                p.text("Card title", TextRole::Heading, title, 64.0, x, -20.0, w);
                p.put("Points", bullets(theme, body, 40.0, w), x + w / 2.0, 170.0);
            }
            p.put("VS badge", circle(110.0, Some(accent), Some((theme.background, 14.0))), 0.0, 90.0);
            p.put("VS", inked(figure(theme, "vs", 40.0, TextAlign::Center, None, None), accent), 0.0, 88.0);
        }
        LayoutKind::Quadrants => {
            p.heading("SWOT at a glance");
            let cells = [
                ("trend-up", "Strengths", "What we do better than anyone else, and why it lasts."),
                ("warning", "Weaknesses", "Where we are still catching up, honestly stated."),
                ("lightbulb", "Opportunities", "Openings in the market we can move on this year."),
                ("lightning", "Threats", "Risks and competitors we need to watch closely."),
            ];
            p.rule(-1.0, -240.0, 2.0, 640.0);
            p.rule(LEFT, 79.0, RIGHT - LEFT, 2.0);
            for (i, (glyph, title, body)) in cells.iter().enumerate() {
                let (x, w) = column(i % 2, 2, 120.0);
                let top = if i < 2 { -240.0 } else { 120.0 };
                p.icon(&format!("Icon {}", i + 1), glyph, 72.0, x, top + 46.0, accent);
                p.text("Quadrant title", TextRole::Heading, title, 52.0, x + 100.0, top + 46.0, w - 100.0);
                p.text("Quadrant body", TextRole::Body, body, 34.0, x, top + 160.0, w);
            }
        }
        LayoutKind::Bento => {
            let gap = 24.0;
            let (cw, rh) = ((RIGHT - LEFT - 3.0 * gap) / 4.0, (810.0 - 2.0 * gap) / 3.0);
            // (column, row, column span, row span) → left, top, width, height
            let cell = |c: f64, r: f64, cs: f64, rs: f64| (LEFT + c * (cw + gap), -405.0 + r * (rh + gap), cs * cw + (cs - 1.0) * gap, rs * rh + (rs - 1.0) * gap);
            const PAD: f64 = 40.0;
            // The main tile is the only one in color.
            let (x, y, w, h) = cell(0.0, 0.0, 2.0, 2.0);
            p.block("Hero tile", x, y, w, h, 28.0, accent);
            let label = |role: TextRole, content: &str, size: f64, w: f64| {
                let mut kind = inked(text(theme, role, content, Some(size), TextAlign::Left, Some(w)), accent);
                if let ElementKind::Text(t) = &mut kind {
                    t.weight = if role == TextRole::Heading { 700 } else { 600 };
                    t.line_height = if role == TextRole::Heading { 1.1 } else { 1.3 };
                }
                kind
            };
            let tw = w - 2.0 * PAD;
            p.put("Hero icon", icon("sparkle", 110.0, ink_on(accent), IconStyle::Fill), x + PAD + 55.0, y + PAD + 55.0);
            p.put("Eyebrow", label(TextRole::Body, "New in 2026", 28.0, tw), x + w / 2.0, y + h - 315.0);
            p.put("Heading", label(TextRole::Heading, "The headline\nfeature", 64.0, tw), x + w / 2.0, y + h - 218.0);
            p.put("Body", label(TextRole::Body, "One sentence that says why it matters to the people in the room.", 32.0, tw), x + w / 2.0, y + h - 95.0);
            // Wide tile: icon + title.
            let (x, y, w, h) = cell(2.0, 0.0, 2.0, 1.0);
            p.tile("Wide tile", x, y, w, h);
            p.icon("Icon", "lightning", 80.0, x + PAD, y + h / 2.0, accent);
            p.text("Tile title", TextRole::Heading, "Instant", 48.0, x + PAD + 116.0, y + h / 2.0 - 30.0, w - 2.0 * PAD - 116.0);
            p.text("Tile body", TextRole::Body, "Opens in under a second", 30.0, x + PAD + 116.0, y + h / 2.0 + 32.0, w - 2.0 * PAD - 116.0);
            // Number tile.
            let (x, y, w, h) = cell(2.0, 1.0, 1.0, 1.0);
            p.tile("Number tile", x, y, w, h);
            p.figure("Number", "4×", 120.0, x + PAD, y + 100.0, w - 2.0 * PAD, None);
            p.text("Number caption", TextRole::Body, "faster exports", 30.0, x + PAD, y + h - 58.0, w - 2.0 * PAD);
            // Tall tile.
            let (x, y, w, h) = cell(3.0, 1.0, 1.0, 2.0);
            p.tile("Tall tile", x, y, w, h);
            p.icon("Icon", "shield-check", 100.0, x + PAD, y + PAD + 50.0, accent);
            p.text("Tile title", TextRole::Heading, "Private", 48.0, x + PAD, y + h - 250.0, w - 2.0 * PAD);
            p.text("Tile body", TextRole::Body, "Everything stays on your device. No accounts, no tracking.", 30.0, x + PAD, y + h - 122.0, w - 2.0 * PAD);
            // Small tile.
            let (x, y, w, h) = cell(0.0, 2.0, 1.0, 1.0);
            p.tile("Small tile", x, y, w, h);
            p.icon("Icon", "heart", 80.0, x + PAD, y + PAD + 40.0, accent);
            p.text("Tile title", TextRole::Heading, "Loved by all", 40.0, x + PAD, y + h - 62.0, w - 2.0 * PAD);
            // Wide bottom tile.
            let (x, y, w, h) = cell(1.0, 2.0, 2.0, 1.0);
            p.tile("Banner tile", x, y, w, h);
            p.text("Tile title", TextRole::Heading, "Fits how you work", 48.0, x + PAD, y + h / 2.0 - 34.0, w - 2.0 * PAD);
            p.text("Tile body", TextRole::Body, "Images, video, SVG and PowerPoint export", 30.0, x + PAD, y + h / 2.0 + 34.0, w - 2.0 * PAD);
        }
        LayoutKind::Dashboard => {
            p.heading("Quarter at a glance");
            p.put("Period", text(theme, TextRole::Caption, "Q3 · 2026", Some(34.0), TextAlign::Right, Some(300.0)), RIGHT - 150.0, -356.0);
            let kpis = [("Revenue", "$4.2M", "+18% vs last quarter"), ("Active users", "128k", "+9% vs last quarter"), ("NPS", "62", "+4 points"), ("Churn", "1.8%", "−0.6 points")];
            for (i, (label, number, delta)) in kpis.iter().enumerate() {
                let (x, w) = column(i, 4, 40.0);
                p.block("KPI accent", x, -250.0, w, 6.0, 0.0, if i == 0 { accent } else { ink });
                p.text("KPI label", TextRole::Body, label, 30.0, x, -200.0, w);
                p.figure("KPI value", number, 90.0, x, -110.0, w, None);
                p.text("KPI delta", TextRole::Caption, delta, 28.0, x, -22.0, w);
            }
            p.text("Chart title", TextRole::Heading, "Monthly active users", 36.0, LEFT, 85.0, 900.0);
            let heights = [70.0, 95.0, 85.0, 120.0, 110.0, 140.0, 130.0, 165.0, 150.0, 185.0, 175.0, 215.0];
            for (j, h) in heights.iter().enumerate() {
                let (x, w) = column(j, heights.len(), 20.0);
                let fill = if j == heights.len() - 1 { accent } else { tint(theme.muted, 0x60) };
                p.block("Bar", x, 390.0 - h, w, *h, 0.0, fill);
            }
        }
        LayoutKind::Team => {
            p.heading("Meet the team");
            let people = [
                ("Avery Chen", "Founder & CEO", "Sets the vision and keeps us honest."),
                ("Sam Rivera", "Head of Design", "Turns complex ideas into simple screens."),
                ("Noa Levi", "Lead Engineer", "Builds the engine under the hood."),
                ("Jordan Park", "Growth", "Brings the story to new audiences."),
            ];
            for (i, (name, role, bio)) in people.iter().enumerate() {
                let (x, w) = column(i, 4, 48.0);
                p.block("Avatar", x, -230.0, w, 320.0, 24.0, wash(theme, 0x0E));
                p.put("Avatar icon", icon("user", 150.0, tint(theme.muted, 0xB0), IconStyle::Fill), x + w / 2.0, -70.0);
                p.text("Name", TextRole::Heading, name, 42.0, x, 145.0, w);
                p.text("Role", TextRole::Caption, role, 30.0, x, 198.0, w);
                p.text("Bio", TextRole::Body, bio, 30.0, x, 292.0, w);
            }
        }
        LayoutKind::HubSpokes => {
            let spokes = [("users-three", "People"), ("flow-arrow", "Process"), ("cube", "Product"), ("stack", "Platform"), ("handshake", "Partners"), ("tag", "Pricing")];
            let place = |k: usize| {
                let a = (k as f64 * 60.0).to_radians();
                DVec2::new(a.cos() * 560.0, a.sin() * 285.0)
            };
            for k in 0..spokes.len() {
                p.out.push(connector(DVec2::ZERO, place(k), 5.0, tint(ink, 0x66)));
            }
            p.put("Hub", circle(340.0, Some(accent), Some((theme.background, 16.0))), 0.0, 0.0);
            let mut hub = inked(text(theme, TextRole::Heading, "Core idea", Some(56.0), TextAlign::Center, Some(270.0)), accent);
            if let ElementKind::Text(t) = &mut hub {
                t.weight = 700;
                t.line_height = 1.1;
            }
            p.put("Heading", hub, 0.0, 0.0);
            for (k, (glyph, label)) in spokes.iter().enumerate() {
                let c = place(k);
                p.put("Spoke", circle(160.0, Some(theme.background), Some((ink, 5.0))), c.x, c.y);
                p.put("Spoke icon", icon(glyph, 76.0, ink, IconStyle::Fill), c.x, c.y);
                let y = if c.y < -1.0 { c.y - 116.0 } else { c.y + 116.0 };
                p.put("Spoke label", weighted(text(theme, TextRole::Body, label, Some(34.0), TextAlign::Center, None), 700), c.x, y);
            }
        }
        LayoutKind::Cycle => {
            let (c, r) = (DVec2::new(0.0, 15.0), 285.0);
            let nodes = [("calendar-check", "Plan"), ("hammer", "Build"), ("chart-bar", "Measure"), ("lightbulb", "Learn"), ("sliders-horizontal", "Adjust")];
            let n = nodes.len() as f64;
            let angle = |k: f64| (-90.0 + k * 360.0 / n).to_radians();
            p.put("Ring", circle(r * 2.0, None, Some((tint(ink, 0x66), 5.0))), c.x, c.y);
            p.put("Heading", weighted(text(theme, TextRole::Heading, "The loop", Some(68.0), TextAlign::Center, None), 700), c.x, c.y - 24.0);
            p.put("Caption", text(theme, TextRole::Caption, "Repeat every sprint", Some(32.0), TextAlign::Center, None), c.x, c.y + 44.0);
            for (k, (glyph, label)) in nodes.iter().enumerate() {
                // Halfway to the next one, the way round.
                let half = angle(k as f64 + 0.5);
                let head = c + DVec2::from_angle(half) * r;
                p.out.push(named(icon("caret-right", 68.0, ink, IconStyle::Fill), "Arrow", turned(head.x, head.y, half.to_degrees() + 90.0)));
                let dir = DVec2::from_angle(angle(k as f64));
                let q = c + dir * r;
                p.put("Node", circle(148.0, Some(accent), Some((theme.background, 14.0))), q.x, q.y);
                p.put("Node icon", icon(glyph, 70.0, ink_on(accent), IconStyle::Fill), q.x, q.y);
                let kind = |align| weighted(text(theme, TextRole::Body, label, Some(40.0), align, Some(260.0)), 700);
                match dir.x {
                    x if x > 0.1 => p.put("Node label", kind(TextAlign::Left), q.x + 96.0 + 130.0, q.y),
                    x if x < -0.1 => p.put("Node label", kind(TextAlign::Right), q.x - 96.0 - 130.0, q.y),
                    _ => p.put("Node label", kind(TextAlign::Left), q.x + 96.0 + 130.0, q.y - 20.0),
                }
            }
        }
        LayoutKind::Venn => {
            p.text("Heading", TextRole::Heading, "Where ideas meet", 80.0, LEFT, -90.0, 560.0);
            p.text("Note", TextRole::Subtitle, "Great products sit where all three overlap.", 36.0, LEFT, 65.0, 480.0);
            let o = DVec2::new(330.0, 0.0);
            let sets = [(DVec2::new(-140.0, -115.0), "Desirable", DVec2::new(-215.0, -190.0)), (DVec2::new(140.0, -115.0), "Feasible", DVec2::new(215.0, -190.0)), (DVec2::new(0.0, 125.0), "Viable", DVec2::new(0.0, 245.0))];
            for (i, (q, _, _)) in sets.iter().enumerate() {
                p.put(&format!("Set {}", i + 1), circle(500.0, Some(wash(theme, 0x12)), Some((accent, 5.0))), o.x + q.x, o.y + q.y);
            }
            for (_, label, q) in sets {
                p.put("Set label", weighted(text(theme, TextRole::Heading, label, Some(42.0), TextAlign::Center, None), 700), o.x + q.x, o.y + q.y);
            }
            p.put("Sweet spot icon", icon("sparkle", 62.0, accent, IconStyle::Fill), o.x, o.y - 82.0);
            p.put("Sweet spot", weighted(text(theme, TextRole::Body, "Sweet spot", Some(28.0), TextAlign::Center, None), 700), o.x, o.y - 26.0);
        }
        LayoutKind::Pyramid => {
            p.text("Heading", TextRole::Heading, "What matters most", 80.0, LEFT, -90.0, 560.0);
            p.text("Body", TextRole::Subtitle, "Start from the vision at the top. Every layer below holds up the one above it.", 36.0, LEFT, 90.0, 520.0);
            for (i, label) in ["Vision", "Strategy", "Goals", "Daily work"].iter().enumerate() {
                let (w, y) = (300.0 + i as f64 * 150.0, -285.0 + i as f64 * 190.0);
                let fill = if i == 0 { accent } else { wash(theme, 0x1E - 5 * i as u8) };
                p.put(&format!("Tier {}", i + 1), rect(w, 178.0, 0.0, fill), 340.0, y);
                let label = weighted(text(theme, TextRole::Heading, label, Some(46.0), TextAlign::Center, None), 700);
                p.put("Tier label", if i == 0 { inked(label, accent) } else { label }, 340.0, y);
            }
        }
        LayoutKind::Timeline => {
            p.heading("The road so far");
            p.block("Line", LEFT, 57.0, RIGHT - LEFT, 6.0, 3.0, accent);
            for (i, (year, label)) in [("2023", "First prototype"), ("2024", "Private beta"), ("2025", "Public launch"), ("2026", "What’s next")].iter().enumerate() {
                let (x, w) = column(i, 4, 40.0);
                p.put("Milestone", circle(44.0, Some(accent), Some((theme.background, 10.0))), x + 22.0, 60.0);
                p.figure("Year", year, 100.0, x, -40.0, w, None);
                p.text("Milestone label", TextRole::Body, label, 38.0, x, 140.0, w);
            }
        }
        LayoutKind::Process => {
            p.heading("How it works");
            let steps = [
                ("magnifying-glass", "Discover", "Listen to users and map the problem."),
                ("lightbulb", "Design", "Sketch options and pick the strongest."),
                ("gear", "Build", "Ship small, testable increments."),
                ("rocket-launch", "Launch", "Release, measure and iterate."),
            ];
            let d = 150.0;
            let (last, _) = column(3, 4, 56.0);
            p.block("Line", LEFT + d / 2.0, -83.0, last - LEFT, 6.0, 0.0, tint(ink, 0x66));
            for (i, (glyph, title, body)) in steps.iter().enumerate() {
                let (x, w) = column(i, 4, 56.0);
                p.put("Step badge", circle(d, Some(accent), Some((theme.background, 14.0))), x + d / 2.0, -80.0);
                p.put(&format!("Icon {}", i + 1), icon(glyph, 72.0, ink_on(accent), IconStyle::Fill), x + d / 2.0, -80.0);
                p.text("Step label", TextRole::Caption, &format!("Step {}", i + 1), 30.0, x, 45.0, w);
                p.text("Card title", TextRole::Heading, title, 52.0, x, 98.0, w);
                p.text("Card body", TextRole::Body, body, 32.0, x, 195.0, w);
            }
        }
        LayoutKind::Staircase => {
            p.text("Heading", TextRole::Heading, "Step by step", 80.0, LEFT, -350.0, 800.0);
            p.text("Subtitle", TextRole::Subtitle, "Each step builds on the last.", 38.0, LEFT, -270.0, 800.0);
            let steps = [("Idea", "Sketch it"), ("Prototype", "Make it real"), ("Pilot", "Test with users"), ("Launch", "Ship it"), ("Scale", "Grow it")];
            let w = LAYOUT_W / steps.len() as f64;
            for (i, (title, body)) in steps.iter().enumerate() {
                let (x, h) = (-LAYOUT_W / 2.0 + w * i as f64, 220.0 + i as f64 * 115.0);
                let top = 450.0 - h;
                let last = i + 1 == steps.len();
                p.block(&format!("Step {}", i + 1), x, top, w, h, 0.0, if last { accent } else { wash(theme, 0x0C + 4 * i as u8) });
                p.text("Step title", TextRole::Heading, title, 48.0, x + 36.0, top + 66.0, w - 56.0);
                p.text("Step body", TextRole::Body, body, 32.0, x + 36.0, top + 126.0, w - 56.0);
                if last {
                    for e in p.out.iter_mut().rev().take(2) {
                        e.kind = inked(e.kind.clone(), accent);
                        e.kind = weighted(e.kind.clone(), if e.name == "Step body" { 600 } else { 700 });
                    }
                }
            }
            p.icon("Flag", "flag-banner", 90.0, 800.0 - w + 36.0, 360.0, ink_on(accent));
        }
        LayoutKind::WindingRoad => {
            p.heading("Our journey");
            let stops = [("2022", "The spark"), ("2023", "First customers"), ("2024", "Series A"), ("2025", "Going global"), ("2026", "What’s next")];
            let pos = |k: usize| DVec2::new(-584.0 + k as f64 * 292.0, if k.is_multiple_of(2) { -20.0 } else { 130.0 });
            // The road: an eased S-curve through every stop.
            let mut points = vec![DVec2::new(-780.0, 130.0)];
            points.extend((0..stops.len()).map(pos));
            points.push(DVec2::new(780.0, 130.0));
            const PIECES: usize = 8;
            for w in points.windows(2) {
                let on = |s: usize| {
                    let t = s as f64 / PIECES as f64;
                    DVec2::new(w[0].x + (w[1].x - w[0].x) * t, w[0].y + (w[1].y - w[0].y) * (1.0 - (std::f64::consts::PI * t).cos()) / 2.0)
                };
                for s in 0..PIECES {
                    let (a, b) = (on(s), on(s + 1));
                    let (d, mid) = (b - a, (a + b) / 2.0);
                    p.out.push(named(rect(d.length() + 26.0, 26.0, 13.0, accent), "Road", turned(mid.x, mid.y, d.to_angle().to_degrees())));
                }
            }
            for (k, (year, label)) in stops.iter().enumerate() {
                let q = pos(k);
                p.put("Milestone", circle(76.0, Some(theme.background), Some((accent, 12.0))), q.x, q.y);
                let (year_y, label_y) = if k.is_multiple_of(2) { (q.y - 152.0, q.y - 86.0) } else { (q.y + 92.0, q.y + 156.0) };
                p.put("Year", figure(theme, year, 76.0, TextAlign::Center, None, None), q.x, year_y);
                p.put("Milestone label", text(theme, TextRole::Body, label, Some(34.0), TextAlign::Center, Some(300.0)), q.x, label_y);
            }
        }
    }
    p.out
}

/// The rows of the agenda layout; the lecture template puts slides in them.
pub(crate) const AGENDA_TOP: f64 = -220.0;
pub(crate) const AGENDA_ROW: f64 = 152.0;

/// Places a layout as a new frame on the canvas: the frame is centred at
/// `center` with world `width` and `rotation` (degrees). Returns the frame id.
pub fn place_layout(doc: &mut Document, kind: LayoutKind, theme: &Theme, center: DVec2, width: f64, rotation: f64) -> String {
    let s = width / LAYOUT_W;
    let mut frame = Element::new(ElementKind::Frame(Frame::widescreen(LAYOUT_W)))
        .with_transform(Transform { x: center.x, y: center.y, scale: s, rotation });
    frame.name = format!("{} {}", kind.label(), doc.elements.iter().filter(|e| e.kind.is_frame()).count() + 1);
    let frame_id = doc.add(frame);
    place_local(doc, layout_elements(kind, theme), center, s, rotation);
    frame_id
}

/// Adds elements authored in a local space, mapped by `center`, scale `s` and
/// `rotation` (degrees) into the world.
pub(crate) fn place_local(doc: &mut Document, elements: Vec<Element>, center: DVec2, s: f64, rotation: f64) {
    let rot = DVec2::from_angle(rotation.to_radians());
    for mut el in elements {
        let world = center + rot.rotate(el.transform.position() * s);
        el.transform = Transform { x: world.x, y: world.y, scale: el.transform.scale * s, rotation: el.transform.rotation + rotation };
        doc.add(el);
    }
}

/// Where a new slide goes after `anchor`: the same size and rotation, one
/// slide-width further along, skipping past frames already there.
/// Returns (center, width, rotation in degrees).
pub fn slot_after(doc: &Document, anchor: &Element) -> (DVec2, f64, f64) {
    let size = anchor.kind.intrinsic_size().unwrap_or_default() * anchor.transform.scale.abs();
    let rotation = anchor.transform.rotation;
    let dir = DVec2::from_angle(rotation.to_radians());
    (free_spot(doc, anchor.transform.position() + dir * size.x * 1.15, size.x, rotation), size.x, rotation)
}

/// Steps a 16:9 slide of `width` along its rotation from `center` until it no
/// longer overlaps a frame of similar size.
pub fn free_spot(doc: &Document, mut center: DVec2, width: f64, rotation: f64) -> DVec2 {
    let step = DVec2::from_angle(rotation.to_radians()) * width * 1.15;
    let half = DVec2::new(width, width * 9.0 / 16.0) * 0.5;
    for _ in 0..40 {
        let candidate = Aabb::from_center_half(center, half);
        let overlaps = doc.elements.iter().filter(|e| e.kind.is_frame()).any(|f| {
            let b = f.world_aabb(f.kind.intrinsic_size().unwrap_or_default());
            b.intersects(&candidate) && b.size().x < width * 4.0
        });
        if !overlaps {
            break;
        }
        center += step;
    }
    center
}
