//! Infographic slides: a heading and a few bullets drawn as one of eleven
//! styles, out of ordinary shapes, icons and text in the theme's own colors
//! and fonts.
//!
//! What a part is, is in its name: `Heading`, `Bullet 2 title`,
//! `Bloom: petal`. That is how a slide is read back to change its style,
//! also after it was duplicated, edited or opened in another version.

use crate::layouts::{at, circle, figure, icon, named, place_local, rect, text, tint, turned, wash, LAYOUT_W, LEFT, RIGHT};
use glam::DVec2;
use glide_core::outline::{key_number, Bullet, Outline};
use glide_core::theme::{default_theme, ink_on};
use glide_core::{Color, Document, Element, ElementKind, Frame, IconStyle, ListStyle, TextAlign, TextRole, Theme, Transform};
use glide_render::{local_size, TextEngine};

/// Smallest text a style shrinks to, in slide units (a slide is 1600 × 900).
const MIN_TITLE: f64 = 22.0;
const MIN_BODY: f64 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InfographicStyle {
    MetroLine,
    Bloom,
    Sunrise,
    Skyline,
    Folders,
    NumberWall,
    Poster,
    Bubbles,
    Chapters,
    Chain,
    Switchback,
}

/// Why a style can't show a list.
#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Misfit {
    TooFew(usize),
    TooMany(usize),
    TooLong,
}

impl Misfit {
    pub fn reason(self) -> String {
        match self {
            Misfit::TooFew(n) => format!("Needs at least {n} bullets"),
            Misfit::TooMany(n) => format!("Holds up to {n} bullets"),
            Misfit::TooLong => "Shorten the text to fit".to_owned(),
        }
    }
}

impl InfographicStyle {
    pub const ALL: [InfographicStyle; 11] = [
        InfographicStyle::MetroLine,
        InfographicStyle::Bloom,
        InfographicStyle::Sunrise,
        InfographicStyle::Skyline,
        InfographicStyle::Folders,
        InfographicStyle::NumberWall,
        InfographicStyle::Poster,
        InfographicStyle::Bubbles,
        InfographicStyle::Chapters,
        InfographicStyle::Chain,
        InfographicStyle::Switchback,
    ];

    pub fn label(self) -> &'static str {
        match self {
            InfographicStyle::MetroLine => "Metro line",
            InfographicStyle::Bloom => "Bloom",
            InfographicStyle::Sunrise => "Sunrise",
            InfographicStyle::Skyline => "Skyline",
            InfographicStyle::Folders => "Folders",
            InfographicStyle::NumberWall => "Number wall",
            InfographicStyle::Poster => "Poster",
            InfographicStyle::Bubbles => "Bubbles",
            InfographicStyle::Chapters => "Chapters",
            InfographicStyle::Chain => "Chain",
            InfographicStyle::Switchback => "Switchback",
        }
    }

    pub fn id(self) -> String {
        self.label().to_lowercase().replace(' ', "-")
    }

    pub fn from_id(s: &str) -> Option<InfographicStyle> {
        let want = s.trim().to_lowercase().replace([' ', '_'], "-");
        Self::ALL.into_iter().find(|k| k.id() == want)
    }

    pub fn blurb(self) -> &'static str {
        match self {
            InfographicStyle::MetroLine => "Steps in order, as stops on a route",
            InfographicStyle::Bloom => "Equal parts of one idea",
            InfographicStyle::Sunrise => "One big theme with its points in orbit",
            InfographicStyle::Skyline => "Growth, or points that build up",
            InfographicStyle::Folders => "Topics or categories",
            InfographicStyle::NumberWall => "Bullets with figures, set very large",
            InfographicStyle::Poster => "Words only, in big type",
            InfographicStyle::Bubbles => "Priorities, biggest first",
            InfographicStyle::Chapters => "Equal points, numbered in columns",
            InfographicStyle::Chain => "Equal points, linked one to the next",
            InfographicStyle::Switchback => "Equal points along a winding path",
        }
    }

    /// The fewest and the most bullets it holds.
    pub fn range(self) -> (usize, usize) {
        match self {
            InfographicStyle::MetroLine | InfographicStyle::Skyline | InfographicStyle::Folders | InfographicStyle::Chapters | InfographicStyle::Chain => (2, 6),
            InfographicStyle::Bloom => (3, 8),
            InfographicStyle::Sunrise | InfographicStyle::Bubbles => (2, 7),
            InfographicStyle::NumberWall | InfographicStyle::Poster => (2, 8),
            InfographicStyle::Switchback => (4, 8),
        }
    }
}

// --- drawing helpers --------------------------------------------------------------------

/// Which edge of a text block its y is.
#[derive(Clone, Copy, PartialEq)]
enum Hang {
    Top,
    Middle,
    Bottom,
}

/// What a text is drawn on.
#[derive(Clone, Copy, PartialEq)]
enum Ground {
    Slide,
    /// A faint [`wash`]: the theme's own text colors, none muted.
    Wash,
    Solid(Color),
}

impl Ground {
    fn ink(self) -> Option<Color> {
        if let Ground::Solid(c) = self { Some(ink_on(c)) } else { None }
    }
}

/// Where a bullet's words go and how big they may be.
struct Words {
    x: f64,
    y: f64,
    w: f64,
    max_h: f64,
    title: f64,
    body: f64,
    align: TextAlign,
    hang: Hang,
    on: Ground,
}

/// Texts that share one size on a slide: a long bullet makes them all smaller.
#[derive(Clone, Copy)]
enum Group {
    Heading,
    Words,
    Title,
    Body,
}

struct Sheet<'a> {
    style: InfographicStyle,
    theme: &'a Theme,
    text: &'a mut TextEngine,
    icons: Vec<String>,
    out: Vec<Element>,
    too_long: bool,
    /// Per [`Group`], the share of the wanted size to start from, and the
    /// smallest that was needed.
    share: [f64; 4],
    least: [f64; 4],
    /// The first pass only finds the sizes.
    measuring: bool,
}

impl Sheet<'_> {
    /// The color of bullet `i`: the four accents, then the heading color.
    fn color(&self, i: usize) -> Color {
        let a = self.theme.accents;
        [a[0], a[1], a[2], a[3], self.theme.heading][i % 5]
    }

    fn part(&mut self, what: &str, kind: ElementKind, t: Transform) {
        self.out.push(named(kind, &format!("{}: {what}", self.style.label()), t));
    }

    /// A rectangle by its top-left corner.
    #[allow(clippy::too_many_arguments)]
    fn block(&mut self, what: &str, x: f64, y: f64, w: f64, h: f64, radius: f64, fill: Color) {
        self.part(what, rect(w, h, radius, fill), at(x + w / 2.0, y + h / 2.0));
    }

    fn icon(&mut self, i: usize, x: f64, y: f64, size: f64, color: Color) {
        let kind = icon(&self.icons[i], size, color, IconStyle::Fill);
        self.out.push(named(kind, &format!("Bullet {} icon", i + 1), at(x, y)));
    }

    /// Keeps a bullet's icon on a slide that doesn't show it, so a chosen
    /// icon is still there after switching to a style that does.
    fn keep_icon(&mut self, i: usize, x: f64, y: f64) {
        self.icon(i, x, y, 60.0, self.theme.accents[0]);
        if let Some(e) = self.out.last_mut() {
            e.hidden = true;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn styled(&self, content: &str, role: TextRole, size: f64, align: TextAlign, w: Option<f64>, color: Option<Color>, weight: u16) -> ElementKind {
        let mut kind = text(self.theme, role, content, Some(size), align, w);
        if let ElementKind::Text(t) = &mut kind {
            t.weight = weight;
            t.line_height = if role.is_display() { 1.1 } else { 1.34 };
            if let Some(c) = color {
                t.color = c;
            }
        }
        kind
    }

    fn figure(&self, content: &str, size: f64, color: Option<Color>) -> ElementKind {
        figure(self.theme, content, size, TextAlign::Left, None, color)
    }

    /// A numeral with its left edge at `x`, nudged so the figure itself, not
    /// the space around it, lines up with the words below.
    fn number(&mut self, content: &str, x: f64, y: f64, size: f64, color: Option<Color>) {
        let kind = self.figure(content, size, color);
        let w = local_size(self.text, &kind).x;
        self.part("number", kind, at(x - size * 0.05 + w / 2.0, y));
    }

    /// The width of the widest word, which must not be broken.
    fn widest_word(&mut self, content: &str, role: TextRole, size: f64, weight: u16) -> f64 {
        let words = content.split_whitespace().collect::<Vec<_>>().join("\n");
        let kind = self.styled(&words, role, size, TextAlign::Left, None, None, weight);
        local_size(self.text, &kind).x
    }

    /// The narrowest wrap that takes no more lines than `w` does, so lines
    /// come out even and no word is left alone on the last one.
    fn even_width(&mut self, content: &str, role: TextRole, size: f64, w: f64, weight: u16) -> f64 {
        let height = |s: &mut Self, w: Option<f64>| {
            let kind = s.styled(content, role, size, TextAlign::Left, w, None, weight);
            local_size(s.text, &kind).y
        };
        let full = height(self, Some(w));
        if self.measuring || full <= height(self, None) + 1.0 {
            return w;
        }
        let (mut low, mut high) = (self.widest_word(content, role, size, weight).max(w * 0.4).min(w), w);
        for _ in 0..6 {
            let mid = (low + high) / 2.0;
            if height(self, Some(mid)) <= full + 1.0 { high = mid } else { low = mid }
        }
        // A little room, as other programs measure fonts slightly differently.
        (high * 1.03).min(w)
    }

    /// One text at the largest size that fits `w` × `h`: the text, its height
    /// and the width it wraps at.
    #[allow(clippy::too_many_arguments)]
    fn fitted(&mut self, group: Group, content: &str, role: TextRole, max: f64, min: f64, w: f64, h: f64, align: TextAlign, color: Option<Color>, weight: u16) -> (ElementKind, f64, f64) {
        let g = group as usize;
        let mut size = (max * self.share[g]).max(min);
        loop {
            let kind = self.styled(content, role, size, align, Some(w), color, weight);
            let height = local_size(self.text, &kind).y;
            let fits = height <= h && self.widest_word(content, role, size, weight) <= w;
            if fits || size <= min {
                self.too_long |= !fits;
                self.least[g] = self.least[g].min(size / max);
                let even = self.even_width(content, role, size, w, weight);
                return (self.styled(content, role, size, align, Some(even), color, weight), height, even);
            }
            size = (size * 0.94).max(min);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn heading(&mut self, content: &str, x: f64, y: f64, w: f64, h: f64, size: f64, hang: Hang, align: TextAlign, on: Ground) {
        if content.is_empty() {
            return;
        }
        let (kind, height, even) = self.fitted(Group::Heading, content, TextRole::Heading, size, 32.0, w, h, align, on.ink(), 700);
        let y = if hang == Hang::Middle { y } else { y + height / 2.0 };
        self.out.push(named(kind, "Heading", at(middle(x, w, even, align), y)));
    }

    /// The heading of the styles that have it on top of the slide.
    fn top_heading(&mut self, content: &str) {
        self.heading(content, LEFT, -400.0, RIGHT - LEFT, 96.0, 68.0, Hang::Top, TextAlign::Left, Ground::Slide);
    }

    /// A bullet's title with its text beneath, shrunk together until they fit.
    /// Returns the top and bottom edges.
    fn words(&mut self, i: usize, b: &Bullet, p: Words) -> (f64, f64) {
        let ink = p.on.ink();
        // Small print on a colored shape is bolder, to stay readable.
        let (body_role, body_weight) = match p.on {
            Ground::Slide => (TextRole::Subtitle, 400),
            Ground::Wash => (TextRole::Body, 400),
            Ground::Solid(_) => (TextRole::Body, 600),
        };
        let g = Group::Words as usize;
        let mut k = self.share[g];
        let (parts, height, gap) = loop {
            let (ts, bs) = ((p.title * k).max(MIN_TITLE), (p.body * k).max(MIN_BODY));
            let mut parts = Vec::new();
            let mut fits = true;
            for (what, content, role, size, weight) in [("title", &b.title, TextRole::Heading, ts, 700), ("text", &b.text, body_role, bs, body_weight)] {
                if content.is_empty() {
                    continue;
                }
                let kind = self.styled(content, role, size, p.align, Some(p.w), ink, weight);
                let h = local_size(self.text, &kind).y;
                fits &= self.widest_word(content, role, size, weight) <= p.w;
                parts.push((what, content, role, size, weight, h));
            }
            let gap = if parts.len() == 2 { bs * 0.3 } else { 0.0 };
            let height = parts.iter().map(|p| p.5).sum::<f64>() + gap;
            fits &= height <= p.max_h;
            if fits || (ts <= MIN_TITLE && bs <= MIN_BODY) {
                self.too_long |= !fits;
                break (parts, height, gap);
            }
            k *= 0.95;
        };
        self.least[g] = self.least[g].min(k);
        let top = match p.hang {
            Hang::Top => p.y,
            Hang::Middle => p.y - height / 2.0,
            Hang::Bottom => p.y - height,
        };
        let mut y = top;
        for (what, content, role, size, weight, h) in parts {
            let even = self.even_width(content, role, size, p.w, weight);
            let kind = self.styled(content, role, size, p.align, Some(even), ink, weight);
            self.out.push(named(kind, &format!("Bullet {} {what}", i + 1), at(middle(p.x, p.w, even, p.align), y + h / 2.0)));
            y += h + gap;
        }
        (top, top + height)
    }
}

/// The centre of a text `even` wide, aligned within `x .. x + w`.
fn middle(x: f64, w: f64, even: f64, align: TextAlign) -> f64 {
    match align {
        TextAlign::Center => x + w / 2.0,
        TextAlign::Right => x + w - even / 2.0,
        _ => x + even / 2.0,
    }
}

// --- the styles -------------------------------------------------------------------------

fn metro_line(s: &mut Sheet, o: &Outline) {
    let (n, accent) = (o.bullets.len(), s.theme.accents[0]);
    s.top_heading(&o.title);
    const W: f64 = 22.0;
    let gap = 1440.0 / n as f64;
    let rise = (gap * 0.42).min(150.0);
    let (high, low) = (55.0 - rise / 2.0, 55.0 + rise / 2.0);
    let stop = |i: usize| DVec2::new(LEFT + gap * (i as f64 + 0.5), if i.is_multiple_of(2) { low } else { high });
    // The route: flat through each stop, at 45° between them.
    let mut route = vec![DVec2::new(-789.0, low)];
    for i in 0..n {
        route.push(stop(i));
        if i + 1 < n {
            let (a, b) = (stop(i), stop(i + 1));
            let mid = (a.x + b.x) / 2.0;
            route.extend([DVec2::new(mid - rise / 2.0, a.y), DVec2::new(mid + rise / 2.0, b.y)]);
        }
    }
    route.push(DVec2::new(789.0, stop(n - 1).y));
    for w in route.windows(2) {
        let (d, mid) = (w[1] - w[0], (w[0] + w[1]) / 2.0);
        s.part("track", rect(d.length() + W, W, W / 2.0, accent), turned(mid.x, mid.y, d.to_angle().to_degrees()));
    }
    for (i, b) in o.bullets.iter().enumerate() {
        let p = stop(i);
        s.part("stop", circle(100.0, Some(s.theme.background), Some((accent, 12.0))), at(p.x, p.y));
        s.icon(i, p.x, p.y, 50.0, s.theme.heading);
        // Stops alternate, so the words may reach over the neighbours' columns.
        let w = (gap * 1.55).min(2.0 * (740.0 - p.x.abs())).min(430.0);
        let below = i.is_multiple_of(2);
        s.words(i, b, Words {
            x: p.x - w / 2.0,
            y: if below { p.y + 76.0 } else { p.y - 72.0 },
            w,
            max_h: if below { 420.0 - low - 76.0 } else { high - 72.0 + 290.0 },
            title: 40.0,
            body: 28.0,
            align: TextAlign::Center,
            hang: if below { Hang::Top } else { Hang::Bottom },
            on: Ground::Slide,
        });
    }
}

fn bloom(s: &mut Sheet, o: &Outline) {
    let n = o.bullets.len();
    let cy = 20.0;
    // Petal size and distance from the heart: neighbours just touch.
    let (size, r) = match n {
        3 => (400.0, 215.0),
        4 => (370.0, 205.0),
        5 => (350.0, 205.0),
        6 => (312.0, 208.0),
        7 => (288.0, 230.0),
        _ => (266.0, 240.0),
    };
    s.heading(&o.title, LEFT, -400.0, 440.0, 140.0, 56.0, Hang::Top, TextAlign::Left, Ground::Slide);
    let turn = 360.0 / n as f64;
    let angle = |i: usize| (-90.0 + turn / 2.0 + turn * i as f64).to_radians();
    // Five colors around a ring of six would put the first next to itself.
    let color = |s: &Sheet, i: usize| if i > 0 && i + 1 == n && i.is_multiple_of(5) { s.color(2) } else { s.color(i) };
    // The drop's tip points up; turn it toward the heart.
    let petal = |s: &mut Sheet, what: &str, a: f64, c: Color| {
        let dir = DVec2::from_angle(a);
        let p = DVec2::new(0.0, cy) + dir * r;
        s.part(what, icon("drop-simple", size, c, IconStyle::Fill), turned(p.x, p.y, (-dir.x).atan2(dir.y).to_degrees()));
        p + dir * (size * 0.105)
    };
    // A second, faint row of petals shows between the first.
    for i in 0..n {
        let c = wash(s.theme, 0x12);
        petal(s, "back petal", angle(i) - (turn / 2.0).to_radians(), c);
    }
    for i in 0..n {
        let c = color(s, i);
        let q = petal(s, "petal", angle(i), c);
        s.icon(i, q.x, q.y, size * 0.27, ink_on(c));
    }
    s.part("heart", circle(if n > 6 { 150.0 } else { 116.0 }, Some(s.theme.background), None), at(0.0, cy));
    let count = s.figure(&n.to_string(), 60.0, Some(s.theme.accent_text()));
    s.part("count", count, at(0.0, cy));

    let (right, mut left): (Vec<usize>, Vec<usize>) = (0..n).partition(|i| angle(*i).cos() > 1e-6);
    left.reverse();
    for (ids, side, top) in [(right, 1.0, -330.0), (left, -1.0, if o.title.is_empty() { -330.0 } else { -170.0 })] {
        let natural = |i: usize| (cy + angle(i).sin() * (r + 95.0)).clamp(top, 350.0);
        let (first, last) = (natural(ids[0]), natural(ids[ids.len() - 1]));
        let step = if ids.len() > 1 { (last - first) / (ids.len() - 1) as f64 } else { 0.0 };
        for (k, &i) in ids.iter().enumerate() {
            let y = first + step * k as f64;
            let w = 312.0;
            let (from, to) = s.words(i, &o.bullets[i], Words {
                x: if side > 0.0 { RIGHT - w + 12.0 } else { LEFT - 12.0 },
                y,
                w,
                max_h: if ids.len() > 1 { (step.abs() - 22.0).min(180.0) } else { 180.0 },
                title: 37.0,
                body: 26.0,
                align: if side > 0.0 { TextAlign::Left } else { TextAlign::Right },
                hang: Hang::Middle,
                on: Ground::Slide,
            });
            // As tall as the words beside it.
            s.block("marker", side * 398.0 - 3.0, from + 4.0, 6.0, to - from - 8.0, 3.0, color(s, i));
        }
    }
}

fn sunrise(s: &mut Sheet, o: &Outline) {
    let (n, accent) = (o.bullets.len(), s.theme.accents[0]);
    let (cx, orbit) = (-362.0, 430.0_f64);
    // Light falling off around the sun; the points sit on its last ring.
    s.part("glow", circle(orbit * 2.0, Some(tint(accent, 0x1C)), None), at(cx, 0.0));
    s.part("glow", circle(762.0, Some(tint(accent, 0x2E)), None), at(cx, 0.0));
    s.part("sun", circle(654.0, Some(accent), None), at(cx, 0.0));
    if o.title.is_empty() {
        let count = s.figure(&n.to_string(), 320.0, Some(ink_on(accent)));
        s.part("count", count, at(cx, 0.0));
    } else {
        s.heading(&o.title, cx - 250.0, 0.0, 500.0, 390.0, 80.0, Hang::Middle, TextAlign::Center, Ground::Solid(accent));
    }
    let reach = orbit * (20.0 * (n - 1) as f64).min(64.0).to_radians().sin() * 0.9;
    let step = 2.0 * reach / (n - 1) as f64;
    let d = (step * 0.74).min(100.0);
    for (i, b) in o.bullets.iter().enumerate() {
        let y = -reach + step * i as f64;
        let x = cx + (orbit * orbit - y * y).sqrt();
        s.part("planet", circle(d, Some(accent), Some((s.theme.background, 8.0))), at(x, y));
        s.icon(i, x, y, d * 0.5, ink_on(accent));
        let left = x + d / 2.0 + 30.0;
        s.words(i, b, Words { x: left, y, w: 740.0 - left, max_h: (step - 14.0).min(190.0), title: 44.0, body: 29.0, align: TextAlign::Left, hang: Hang::Middle, on: Ground::Slide });
    }
}

fn skyline(s: &mut Sheet, o: &Outline) {
    let (n, accent) = (o.bullets.len(), s.theme.accents[0]);
    let w = 1600.0 / n as f64;
    let height = |i: usize| 430.0 + 370.0 * i as f64 / (n - 1) as f64;
    for (i, b) in o.bullets.iter().enumerate() {
        let (x, top) = (-800.0 + w * i as f64, 450.0 - height(i));
        // One color that gathers strength, and is itself at the last tower.
        let on = if i + 1 == n { Ground::Solid(accent) } else { Ground::Wash };
        let fill = if i + 1 == n { accent } else { wash(s.theme, 0x0C + (0x10 * i / (n - 1)) as u8) };
        s.block("tower", x, top, w, height(i), 0.0, fill);
        let size = 150.0;
        s.number(&(i + 1).to_string(), x + 34.0, top + 106.0, size, on.ink());
        let mark = on.ink().unwrap_or(s.theme.heading);
        s.icon(i, x + w - 68.0, top + 76.0, 60.0, mark);
        s.words(i, b, Words { x: x + 34.0, y: top + 202.0, w: w - 58.0, max_h: height(i) - 202.0 - 26.0, title: 40.0, body: 27.0, align: TextAlign::Left, hang: Hang::Top, on });
    }
    // The heading fills the sky to the left of the towers that reach up to it.
    let first_tall = (0..n).find(|i| 450.0 - height(*i) < -175.0).unwrap_or(n - 1);
    let from = -800.0 + 34.0;
    s.heading(&o.title, from, -400.0, w * first_tall as f64 - 34.0 - 40.0, 210.0, 80.0, Hang::Top, TextAlign::Left, Ground::Slide);
}

fn folders(s: &mut Sheet, o: &Outline) {
    let n = o.bullets.len();
    const TAB: f64 = 58.0;
    const FLOOR: f64 = 414.0;
    let top_edge = if o.title.is_empty() { -400.0 } else { -278.0 };
    // The front folder shows a little more than the ones behind it.
    let pitch = ((FLOOR - 24.0 - top_edge) / n as f64).min(230.0);
    let top = FLOOR - 24.0 - pitch * n as f64;
    s.top_heading(&o.title);
    let names: Vec<&String> = o.bullets.iter().map(|b| if b.title.is_empty() { &b.text } else { &b.title }).collect();
    for (i, b) in o.bullets.iter().enumerate() {
        let (y, c) = (top + pitch * i as f64, s.color(i));
        // The tab is as wide as its icon and title.
        let probe = s.styled(names[i], TextRole::Heading, 31.0, TextAlign::Left, None, None, 700);
        let w = (local_size(s.text, &probe).x + 116.0).clamp(230.0, 700.0);
        let x = LEFT + (RIGHT - LEFT - w) * i as f64 / (n - 1) as f64;
        s.block("tab", x, y, w, 120.0, 24.0, c);
        s.block("folder", LEFT, y + TAB, RIGHT - LEFT, FLOOR - y - TAB, 24.0, c);
        s.icon(i, x + 46.0, y + 34.0, 36.0, ink_on(c));
        let (tab, _, even) = s.fitted(Group::Title, names[i], TextRole::Heading, 31.0, MIN_TITLE, w - 98.0, 42.0, TextAlign::Left, Some(ink_on(c)), 700);
        s.out.push(named(tab, &format!("Bullet {} title", i + 1), at(x + 76.0 + even / 2.0, y + 34.0)));
        // What shows of the folder, above the next one's tab.
        let (from, to) = (y + TAB, if i + 1 < n { y + pitch } else { FLOOR });
        if !b.text.is_empty() && !b.title.is_empty() {
            let size = if pitch > 150.0 { 40.0 } else { 31.0 };
            let (body, _, even) = s.fitted(Group::Body, &b.text, TextRole::Body, size, MIN_BODY, RIGHT - LEFT - 80.0, to - from - 8.0, TextAlign::Left, Some(ink_on(c)), 600);
            s.out.push(named(body, &format!("Bullet {} text", i + 1), at(LEFT + 40.0 + even / 2.0, (from + to) / 2.0)));
        }
    }
}

fn number_wall(s: &mut Sheet, o: &Outline) {
    let titled = !o.title.is_empty();
    let rows: &[&[f64]] = match o.bullets.len() + titled as usize {
        2 => &[&[760.0, 840.0]],
        3 => &[&[560.0, 480.0, 560.0]],
        4 => &[&[860.0, 740.0], &[700.0, 900.0]],
        5 => &[&[900.0, 700.0], &[500.0, 600.0, 500.0]],
        6 => &[&[640.0, 420.0, 540.0], &[480.0, 560.0, 560.0]],
        7 => &[&[640.0, 440.0, 520.0], &[380.0, 440.0, 380.0, 400.0]],
        8 => &[&[480.0, 360.0, 380.0, 380.0], &[380.0, 420.0, 380.0, 420.0]],
        _ => &[&[600.0, 460.0, 540.0], &[480.0, 580.0, 540.0], &[560.0, 500.0, 540.0]],
    };
    let h = 900.0 / rows.len() as f64;
    let mut cells = rows.iter().enumerate().flat_map(|(r, widths)| {
        widths.iter().scan(-800.0, move |x, w| {
            let cell = (*x, -450.0 + h * r as f64, *w);
            *x += w;
            Some(cell)
        })
    });
    const PAD: f64 = 42.0;
    if titled && let Some((x, y, w)) = cells.next() {
        s.heading(&o.title, x + PAD, y + PAD, w - 2.0 * PAD, h - 2.0 * PAD, 76.0, Hang::Top, TextAlign::Left, Ground::Slide);
    }
    for (i, (b, (x, y, w))) in o.bullets.iter().zip(cells).enumerate() {
        let c = s.color(i);
        s.block("tile", x, y, w, h, 0.0, c);
        // The words sit in the lower part, the number or icon stands on them.
        let words_h = if h < 400.0 { 142.0 } else { 186.0 };
        let floor = y + h - words_h;
        let tallest = (h - words_h - 34.0).min(250.0);
        let size = tallest * 0.8;
        let (ix, iy) = (x + PAD + size * 0.42, floor - 26.0 - size * 0.42);
        match key_number(b) {
            Some(number) => {
                let full = s.figure(&number, tallest, None);
                let k = ((w - 2.0 * PAD + tallest * 0.1) / local_size(s.text, &full).x).min(1.0);
                let size = tallest * k;
                let kind = s.figure(&number, size, Some(ink_on(c)));
                let measured = local_size(s.text, &kind);
                s.out.push(named(kind, &format!("Bullet {} number", i + 1), at(x + PAD - size * 0.05 + measured.x / 2.0, floor - 6.0 - measured.y / 2.0)));
                s.keep_icon(i, ix, iy);
            }
            None => s.icon(i, ix, iy, size, ink_on(c)),
        }
        s.words(i, b, Words { x: x + PAD, y: floor, w: w - PAD - 26.0, max_h: words_h - 20.0, title: 38.0, body: 27.0, align: TextAlign::Left, hang: Hang::Top, on: Ground::Solid(c) });
    }
}

fn poster(s: &mut Sheet, o: &Outline) {
    let n = o.bullets.len();
    let titled = !o.title.is_empty();
    let ink = s.theme.heading;
    if titled {
        s.heading(&o.title, LEFT, -410.0, RIGHT - LEFT, 150.0, 104.0, Hang::Top, TextAlign::Left, Ground::Slide);
    }
    let top = if titled { -232.0 } else { -405.0 };
    let row = (420.0 - top) / n as f64;
    for (i, b) in o.bullets.iter().enumerate() {
        let y = top + row * i as f64;
        let mid = y + row / 2.0 + 1.0;
        // One strong line opens the list, hairlines divide it.
        if i == 0 {
            s.block("rule", LEFT, y - 3.0, RIGHT - LEFT, 6.0, 0.0, ink);
        } else {
            s.block("rule", LEFT, y - 1.0, RIGHT - LEFT, 2.0, 0.0, tint(ink, 0x52));
        }
        let accent = s.theme.accent_text();
        s.number(&format!("{:02}", i + 1), LEFT, mid, (row * 0.5).min(70.0), Some(accent));
        let both = !b.title.is_empty() && !b.text.is_empty();
        let (w, only) = (if both { 730.0 } else { 1270.0 }, if b.title.is_empty() { &b.text } else { &b.title });
        let (title, _, even) = s.fitted(Group::Title, only, TextRole::Heading, (row * 0.54).clamp(MIN_TITLE, 66.0), MIN_TITLE, w, row - 8.0, TextAlign::Left, None, 700);
        s.out.push(named(title, &format!("Bullet {} title", i + 1), at(-550.0 + even / 2.0, mid)));
        if both {
            let (body, _, even) = s.fitted(Group::Body, &b.text, TextRole::Body, 28.0, MIN_BODY, 490.0, row - 10.0, TextAlign::Left, None, 400);
            s.out.push(named(body, &format!("Bullet {} text", i + 1), at(230.0 + even / 2.0, mid)));
        }
        s.keep_icon(i, 0.0, mid);
    }
}

/// Bubble centres and diameters, biggest first, packed tight and clear of a
/// heading at the top left.
fn bubble_spots(n: usize) -> &'static [(f64, f64, f64)] {
    match n {
        2 => &[(-330.0, 100.0, 630.0), (330.0, -10.0, 574.0)],
        3 => &[(-461.0, 76.0, 581.0), (484.0, -153.0, 528.0), (78.0, 174.0, 488.0)],
        4 => &[(-481.0, 62.0, 540.0), (505.0, 171.0, 492.0), (13.0, 190.0, 454.0), (227.0, -207.0, 421.0)],
        5 => &[(-490.0, 47.0, 522.0), (94.0, -180.0, 475.0), (372.0, 198.0, 438.0), (548.0, -200.0, 407.0), (-66.0, 230.0, 375.0)],
        6 => &[(-508.0, 29.0, 487.0), (530.0, -166.0, 443.0), (65.0, -213.0, 409.0), (-108.0, 228.0, 379.0), (574.0, 242.0, 350.0), (243.0, 123.0, 326.0)],
        _ => &[
            (-516.0, 182.0, 470.0),
            (502.0, -203.0, 428.0),
            (554.0, 218.0, 395.0),
            (93.0, -234.0, 366.0),
            (-104.0, 248.0, 338.0),
            (203.0, 102.0, 314.0),
            (-208.0, -66.0, 296.0),
        ],
    }
}

fn bubbles(s: &mut Sheet, o: &Outline) {
    s.heading(&o.title, LEFT, -404.0, 550.0, 160.0, 68.0, Hang::Top, TextAlign::Left, Ground::Slide);
    for (i, (b, &(x, y, d))) in o.bullets.iter().zip(bubble_spots(o.bullets.len())).enumerate() {
        let c = s.color(i);
        s.part("bubble", circle(d, Some(c), None), at(x, y));
        let (mark, gap) = (d * 0.18, d * 0.03);
        // Icon and words are centred together, so the words go in first.
        let from = s.out.len();
        let w = d * 0.76;
        let (_, end) = s.words(i, b, Words { x: x - w / 2.0, y: 0.0, w, max_h: d * 0.7 - mark - gap, title: d * 0.098, body: d * 0.064, align: TextAlign::Center, hang: Hang::Top, on: Ground::Solid(c) });
        let top = y - (mark + gap + end) / 2.0 - d * 0.015;
        for e in &mut s.out[from..] {
            e.transform.y += top + mark + gap;
        }
        s.icon(i, x, top + mark / 2.0, mark, ink_on(c));
    }
}

// The next three are for lists where no point outranks another: every
// bullet gets the same size, shape and color, and only the order shows.

fn chapters(s: &mut Sheet, o: &Outline) {
    let (n, accent) = (o.bullets.len(), s.theme.accent_text());
    s.top_heading(&o.title);
    let top = if o.title.is_empty() { -390.0 } else { -230.0 };
    const GAP: f64 = 56.0;
    let w = (RIGHT - LEFT + GAP) / n as f64 - GAP;
    for (i, b) in o.bullets.iter().enumerate() {
        let x = LEFT + (w + GAP) * i as f64;
        if i > 0 {
            s.block("divider", x - GAP / 2.0 - 1.0, top, 2.0, 410.0 - top, 0.0, tint(s.theme.heading, 0x46));
        }
        s.number(&(i + 1).to_string(), x, top + 92.0, 230.0, Some(accent));
        s.words(i, b, Words { x, y: top + 232.0, w, max_h: 410.0 - 100.0 - (top + 232.0), title: 42.0, body: 28.0, align: TextAlign::Left, hang: Hang::Top, on: Ground::Slide });
        s.icon(i, x + 32.0, 376.0, 68.0, s.theme.heading);
    }
}

fn chain(s: &mut Sheet, o: &Outline) {
    let (n, accent) = (o.bullets.len(), s.theme.accents[0]);
    s.top_heading(&o.title);
    // Links overlap by a seventh; each overlap is a deeper tone of the same wash.
    const STEP: f64 = 0.86;
    let d = ((RIGHT - LEFT) / (1.0 + STEP * (n - 1) as f64)).min(400.0);
    let pitch = d * STEP;
    let cy = if o.title.is_empty() { -90.0 } else { -60.0 };
    let x = |i: usize| pitch * (i as f64 - (n - 1) as f64 / 2.0);
    for i in 0..n {
        s.part("link", circle(d, Some(wash(s.theme, 0x12)), Some((accent, 5.0))), at(x(i), cy));
    }
    let badge = 64.0;
    for (i, b) in o.bullets.iter().enumerate() {
        s.icon(i, x(i), cy - d * 0.02, d * 0.36, s.theme.heading);
        s.part("badge", circle(badge, Some(accent), Some((s.theme.background, 8.0))), at(x(i), cy + d / 2.0));
        let number = s.figure(&(i + 1).to_string(), 34.0, Some(ink_on(accent)));
        s.part("number", number, at(x(i), cy + d / 2.0));
        let (y, w) = (cy + d / 2.0 + badge / 2.0 + 22.0, pitch - 40.0);
        s.words(i, b, Words { x: x(i) - w / 2.0, y, w, max_h: 420.0 - y, title: 38.0, body: 27.0, align: TextAlign::Center, hang: Hang::Top, on: Ground::Slide });
    }
}

fn switchback(s: &mut Sheet, o: &Outline) {
    let (n, accent) = (o.bullets.len(), s.theme.accents[0]);
    s.top_heading(&o.title);
    const W: f64 = 104.0;
    let cols = n.div_ceil(2);
    let bend = RIGHT - W;
    let pitch = (bend - LEFT) / cols as f64;
    let rows = if o.title.is_empty() { [-330.0, 85.0] } else { [-205.0, 145.0] };
    // Out along the first row, around the bend, and back along the second.
    let place = |i: usize| if i < cols { (LEFT + pitch * i as f64, rows[0]) } else { (LEFT + pitch * (2 * cols - 1 - i) as f64, rows[1]) };
    let last = place(n - 1).0;
    s.block("path", LEFT, rows[0] - W / 2.0, RIGHT - LEFT, W, W / 2.0, accent);
    s.block("path", bend, rows[0] - W / 2.0, W, rows[1] - rows[0] + W, W / 2.0, accent);
    s.block("path", last, rows[1] - W / 2.0, RIGHT - last, W, W / 2.0, accent);
    for (i, b) in o.bullets.iter().enumerate() {
        let (x, y) = place(i);
        s.part("stop", circle(80.0, Some(s.theme.background), None), at(x + W / 2.0, y));
        let number = s.figure(&(i + 1).to_string(), 46.0, Some(s.theme.heading));
        s.part("number", number, at(x + W / 2.0, y));
        s.icon(i, x + W + 26.0, y, 52.0, ink_on(accent));
        let from = y + W / 2.0 + 20.0;
        let to = if i < cols { rows[1] - W / 2.0 - 22.0 } else { 420.0 };
        s.words(i, b, Words { x: x + 12.0, y: from, w: pitch - 46.0, max_h: (to - from).min(rows[1] - rows[0] - W - 42.0), title: 38.0, body: 27.0, align: TextAlign::Left, hang: Hang::Top, on: Ground::Slide });
    }
}

/// Draws `outline` in `style`, in slide coordinates (1600 × 900 around the
/// origin). Fails when the list doesn't suit the style.
pub fn build(style: InfographicStyle, outline: &Outline, theme: &Theme, text: &mut TextEngine) -> Result<Vec<Element>, Misfit> {
    let (min, max) = style.range();
    let n = outline.bullets.len();
    if n < min {
        return Err(Misfit::TooFew(min));
    }
    if n > max {
        return Err(Misfit::TooMany(max));
    }
    let mut s = Sheet {
        style,
        theme,
        text,
        icons: crate::icon_match::pick(&outline.bullets),
        out: Vec::new(),
        too_long: false,
        share: [1.0; 4],
        least: [1.0; 4],
        measuring: true,
    };
    let draw = match style {
        InfographicStyle::MetroLine => metro_line,
        InfographicStyle::Bloom => bloom,
        InfographicStyle::Sunrise => sunrise,
        InfographicStyle::Skyline => skyline,
        InfographicStyle::Folders => folders,
        InfographicStyle::NumberWall => number_wall,
        InfographicStyle::Poster => poster,
        InfographicStyle::Bubbles => bubbles,
        InfographicStyle::Chapters => chapters,
        InfographicStyle::Chain => chain,
        InfographicStyle::Switchback => switchback,
    };
    // Once to find the sizes that fit, then with every bullet at the smallest of them.
    draw(&mut s, outline);
    if !s.too_long {
        s.share = s.least;
        s.measuring = false;
        s.out.clear();
        draw(&mut s, outline);
    }
    if s.too_long {
        return Err(Misfit::TooLong);
    }
    let mut out = s.out;
    // Hebrew and Arabic read from the right, so the whole picture does too.
    if outline.bullets.iter().filter(|b| crate::bidi::has_rtl(&b.title)).count() * 2 > n {
        for e in &mut out {
            e.transform.x = -e.transform.x;
            e.transform.rotation = -e.transform.rotation;
        }
    }
    Ok(out)
}

// --- on the slide -----------------------------------------------------------------------

/// The frames of a document, to tell which slide a point is on.
struct Slides<'a>(Vec<(&'a str, glam::DAffine2, DVec2, f64)>);

impl<'a> Slides<'a> {
    fn of(doc: &'a Document) -> Self {
        let frames = doc.elements.iter().filter(|e| e.kind.is_frame()).filter_map(|e| {
            let size = e.kind.intrinsic_size()?;
            Some((e.id.as_str(), e.transform.affine().inverse(), size / 2.0, size.x * size.y * e.transform.scale * e.transform.scale))
        });
        Slides(frames.collect())
    }

    /// The smallest frame around `p`.
    fn at(&self, p: DVec2) -> Option<&'a str> {
        let around = self.0.iter().filter(|(_, inverse, half, _)| {
            let l = inverse.transform_point2(p);
            l.x.abs() <= half.x && l.y.abs() <= half.y
        });
        around.min_by(|a, b| a.3.total_cmp(&b.3)).map(|f| f.0)
    }
}

/// The objects of a slide: inside its frame and in no smaller one. Indices in z-order.
fn slide_content(doc: &Document, frame: &str) -> Vec<usize> {
    let slides = Slides::of(doc);
    doc.elements.iter().enumerate().filter(|(_, e)| !e.kind.is_frame() && slides.at(e.transform.position()) == Some(frame)).map(|(i, _)| i).collect()
}

/// The slide an object is on: the smallest frame around its centre.
pub fn slide_of(doc: &Document, id: &str) -> Option<String> {
    let el = doc.get(id)?;
    if el.kind.is_frame() {
        return Some(id.to_owned());
    }
    Slides::of(doc).at(el.transform.position()).map(str::to_owned)
}

/// Whether an object of this name may belong to an infographic.
pub fn is_part(name: &str) -> bool {
    name == "Heading" || bullet_part(name).is_some() || style_part(name).is_some()
}

/// `Bullet 3 title` → (3, "title").
fn bullet_part(name: &str) -> Option<(usize, &str)> {
    let (n, what) = name.strip_prefix("Bullet ")?.split_once(' ')?;
    ["title", "text", "icon", "number"].contains(&what).then_some((n.parse().ok()?, what))
}

fn style_part(name: &str) -> Option<InfographicStyle> {
    let (label, _) = name.split_once(": ")?;
    InfographicStyle::ALL.into_iter().find(|s| s.label() == label)
}

/// Reads an infographic slide back: its style, and its words and icons as
/// they are now. `None` when the slide isn't one.
pub fn read(doc: &Document, frame: &str) -> Option<(InfographicStyle, Outline)> {
    let content = slide_content(doc, frame);
    let style = content.iter().find_map(|&i| style_part(&doc.elements[i].name))?;
    let mut outline = Outline::default();
    let mut bullets: std::collections::BTreeMap<usize, Bullet> = Default::default();
    for &i in &content {
        let el = &doc.elements[i];
        match (&el.kind, bullet_part(&el.name)) {
            (ElementKind::Text(t), None) if el.name == "Heading" && outline.title.is_empty() => outline.title = t.content.trim().to_owned(),
            (ElementKind::Text(t), Some((n, "title"))) => bullets.entry(n).or_default().title = t.content.trim().to_owned(),
            (ElementKind::Text(t), Some((n, "text"))) => bullets.entry(n).or_default().text = t.content.trim().to_owned(),
            (ElementKind::Icon(icon), Some((n, "icon"))) => bullets.entry(n).or_default().icon = Some(icon.name.clone()),
            _ => {}
        }
    }
    outline.bullets = bullets.into_values().filter(|b| !b.title.is_empty() || !b.text.is_empty()).collect();
    (!outline.bullets.is_empty()).then_some((style, outline))
}

/// Adds an infographic as a new frame. Returns the frame's id.
pub fn place(doc: &mut Document, style: InfographicStyle, outline: &Outline, text: &mut TextEngine, (center, width, rotation): (DVec2, f64, f64)) -> Result<String, Misfit> {
    let theme = doc.theme.clone().unwrap_or_else(default_theme);
    let parts = build(style, outline, &theme, text)?;
    let scale = width / LAYOUT_W;
    let mut frame = Element::new(ElementKind::Frame(Frame::widescreen(LAYOUT_W))).with_transform(Transform { x: center.x, y: center.y, scale, rotation });
    frame.name = if outline.title.is_empty() { style.label().to_owned() } else { outline.title.clone() };
    let id = doc.add(frame);
    place_local(doc, parts, center, scale, rotation);
    Ok(id)
}

/// Draws an infographic on an existing slide, in place of the one there (or
/// of the objects in `replace`). Everything else on the slide stays, and
/// animations stay with the words and icons they belong to.
pub fn redraw(doc: &mut Document, frame: &str, style: InfographicStyle, outline: &Outline, text: &mut TextEngine, replace: &[String]) -> Result<(), Misfit> {
    let theme = doc.theme.clone().unwrap_or_else(default_theme);
    let parts = build(style, outline, &theme, text)?;
    let Some(f) = doc.get(frame).cloned() else { return Ok(()) };
    let size = f.kind.intrinsic_size().unwrap_or(DVec2::new(1600.0, 900.0));
    let scale = (size.x / LAYOUT_W).min(size.y / (LAYOUT_W * 9.0 / 16.0)) * f.transform.scale;

    let was_infographic = read(doc, frame).is_some();
    let mut heading_seen = false;
    let old: Vec<usize> = slide_content(doc, frame)
        .into_iter()
        .filter(|&i| {
            let el = &doc.elements[i];
            let heading = was_infographic && !heading_seen && el.name == "Heading" && matches!(el.kind, ElementKind::Text(_));
            heading_seen |= heading;
            replace.contains(&el.id) || heading || (was_infographic && (bullet_part(&el.name).is_some() || style_part(&el.name).is_some()))
        })
        .collect();
    let at = old.first().copied().unwrap_or_else(|| doc.index_of(frame).map_or(doc.elements.len(), |i| i + 1));
    let mut ids: Vec<(String, String)> = Vec::new();
    for &i in old.iter().rev() {
        let el = doc.elements.remove(i);
        ids.push((el.name, el.id));
    }
    // Drawn at the end of a copy of the list, then moved to where the old one was.
    let kept_after = doc.elements.split_off(at.min(doc.elements.len()));
    let start = doc.elements.len();
    place_local(doc, parts, f.transform.position(), scale, f.transform.rotation);
    for el in &mut doc.elements[start..] {
        if (bullet_part(&el.name).is_some() || el.name == "Heading")
            && let Some(k) = ids.iter().position(|(name, _)| *name == el.name)
        {
            el.id = ids.swap_remove(k).1;
        }
    }
    doc.elements.extend(kept_after);
    Ok(())
}

/// A text box whose lines can become an infographic.
#[derive(Clone, Debug, PartialEq)]
pub struct ListSource {
    /// The slide it is on.
    pub frame: Option<String>,
    /// The list, and the slide's heading if it was used.
    pub parts: Vec<String>,
    pub outline: Outline,
    /// Nothing else is on the slide, so it can be redrawn as a whole.
    pub alone: bool,
}

/// Reads a text box with two or more lines as a list, titled by its slide's heading.
pub fn list_source(doc: &Document, id: &str) -> Option<ListSource> {
    let ElementKind::Text(t) = &doc.get(id)?.kind else { return None };
    if t.content.lines().filter(|l| !l.trim().is_empty()).count() < 2 {
        return None;
    }
    let source = if t.list == ListStyle::None {
        t.content.clone()
    } else {
        // Every paragraph of a list has a marker, though not in its text.
        t.content.lines().filter(|l| !l.trim().is_empty()).map(|l| if l.starts_with(char::is_whitespace) { l.to_owned() } else { format!("- {l}") }).collect::<Vec<_>>().join("\n")
    };
    let mut outline = glide_core::outline::parse(&source);
    if outline.bullets.len() < 2 {
        return None;
    }
    let frame = slide_of(doc, id);
    let mut parts = vec![id.to_owned()];
    let mut alone = false;
    if let Some(frame) = &frame {
        let others: Vec<&Element> = slide_content(doc, frame).into_iter().map(|i| &doc.elements[i]).filter(|e| e.id != id).collect();
        let heading = others
            .iter()
            .filter_map(|e| match &e.kind {
                ElementKind::Text(t) if matches!(t.role, Some(TextRole::Title | TextRole::Heading)) && !t.content.trim().is_empty() => Some((t.font_size * e.transform.scale, *e, t)),
                _ => None,
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let (Some((_, e, t)), true) = (heading, outline.title.is_empty()) {
            outline.title = t.content.split_whitespace().collect::<Vec<_>>().join(" ");
            parts.push(e.id.clone());
        }
        alone = others.iter().all(|e| parts.contains(&e.id));
    }
    Some(ListSource { frame, parts, outline, alone })
}

#[cfg(test)]
mod tests {
    use super::*;
    use glide_core::outline::parse;
    use glide_core::theme::{apply_theme, builtin_themes};
    use glide_core::{Build, Effect, Step};

    const SAMPLE: &str = "# How to run a better meeting\n- Start with a goal: Put the 1 decision you need in the invite.\n- Invite fewer people: Keep it under 7. Everyone else gets the notes.\n- Share a brief: Send one page 24 hours ahead.\n- Cap the clock: 25 minutes keeps the talk on topic.\n- End with owners: Each action leaves with a name and a date.\n- Review monthly: Keep, drop or change one habit.\n- Say thanks: It costs nothing.\n- Repeat: Every single week.";

    fn sample(n: usize) -> Outline {
        let mut o = parse(SAMPLE);
        o.bullets.truncate(n);
        o
    }

    fn slide(style: InfographicStyle, o: &Outline, theme: &Theme, text: &mut TextEngine) -> (Document, String) {
        let mut doc = Document::new("t");
        apply_theme(&mut doc, theme);
        let id = place(&mut doc, style, o, text, (DVec2::new(3000.0, -500.0), 800.0, 12.0)).unwrap_or_else(|e| panic!("{style:?}: {e:?}"));
        doc.path.push(Step::new(&id));
        (doc, id)
    }

    fn overflow(parts: &[Element], text: &mut TextEngine) -> Option<String> {
        parts.iter().find_map(|e| {
            let b = e.world_aabb(local_size(text, &e.kind));
            (b.min.x < -800.5 || b.max.x > 800.5 || b.min.y < -450.5 || b.max.y > 450.5).then(|| format!("{}: {b:?}", e.name))
        })
    }

    #[test]
    fn every_style_holds_its_whole_range_inside_the_slide() {
        let mut text = TextEngine::new();
        for theme in builtin_themes().iter().filter(|t| ["Darkroom", "Editorial"].contains(&t.name.as_str())) {
            for style in InfographicStyle::ALL {
                let (min, max) = style.range();
                assert_eq!(InfographicStyle::from_id(&style.id()), Some(style));
                for n in min..=max {
                    let full = sample(n);
                    let untitled = Outline { title: String::new(), ..full.clone() };
                    let short = Outline { bullets: full.bullets.iter().map(|b| Bullet::new(b.title.clone(), "")).collect(), ..full.clone() };
                    for (what, o) in [("full", full), ("untitled", untitled), ("titles only", short)] {
                        let parts = build(style, &o, theme, &mut text).unwrap_or_else(|e| panic!("{style:?} × {n} {what} in {}: {e:?}", theme.name));
                        assert_eq!(overflow(&parts, &mut text), None, "{style:?} × {n} {what} in {}", theme.name);
                        let icons = parts.iter().filter(|e| e.name.ends_with(" icon")).count();
                        assert_eq!(icons, n, "{style:?} keeps an icon per bullet");
                    }
                }
                assert_eq!(build(style, &sample(min - 1), theme, &mut text), Err(Misfit::TooFew(min)));
                if max < 8 {
                    assert_eq!(build(style, &sample(max + 1), theme, &mut text), Err(Misfit::TooMany(max)));
                }
            }
        }
    }

    #[test]
    fn text_never_overlaps_other_text() {
        let mut text = TextEngine::new();
        let theme = default_theme();
        for style in InfographicStyle::ALL {
            let (min, max) = style.range();
            for n in min..=max {
                let parts = build(style, &sample(n), &theme, &mut text).unwrap();
                let boxes: Vec<(&str, glide_core::Aabb)> =
                    parts.iter().filter(|e| matches!(e.kind, ElementKind::Text(_))).map(|e| (e.name.as_str(), e.world_aabb(local_size(&mut text, &e.kind)))).collect();
                for (i, (a, ra)) in boxes.iter().enumerate() {
                    for (b, rb) in &boxes[i + 1..] {
                        let (w, h) = (ra.max.x.min(rb.max.x) - ra.min.x.max(rb.min.x), ra.max.y.min(rb.max.y) - ra.min.y.max(rb.min.y));
                        // Line boxes have some air above and below the letters.
                        assert!(w <= 1.0 || h <= 14.0, "{style:?} × {n}: {a} and {b} overlap by {w:.0} × {h:.0}");
                    }
                }
            }
        }
    }

    #[test]
    fn bubbles_shrink_and_do_not_overlap() {
        for n in 2..=7 {
            let spots = bubble_spots(n);
            assert_eq!(spots.len(), n);
            for (i, a) in spots.iter().enumerate() {
                for b in &spots[i + 1..] {
                    assert!(a.2 >= b.2, "{n}: biggest first");
                    assert!((a.0 - b.0).hypot(a.1 - b.1) >= (a.2 + b.2) / 2.0, "{n}: {a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn styles_match_every_theme_and_follow_a_change() {
        let mut text = TextEngine::new();
        let themes = builtin_themes();
        let mut problems = Vec::new();
        for (k, theme) in themes.iter().enumerate() {
            for style in InfographicStyle::ALL {
                let (mut doc, _) = slide(style, &sample(5), theme, &mut text);
                let slots: Vec<Color> = [theme.background, theme.surface, theme.heading, theme.text, theme.muted].into_iter().chain(theme.accents).collect();
                for e in &doc.elements {
                    let color = match &e.kind {
                        ElementKind::Rect(r) => r.fill,
                        ElementKind::Ellipse(c) => c.fill,
                        ElementKind::Text(t) => {
                            assert!(t.font_family == theme.heading_font || t.font_family == theme.body_font);
                            Some(t.color)
                        }
                        ElementKind::Icon(i) => Some(i.color),
                        _ => None,
                    };
                    let Some(c) = color.map(|c| Color::rgb(c.r(), c.g(), c.b())) else { continue };
                    assert!(slots.contains(&c) || slots.iter().any(|s| ink_on(*s) == c), "{style:?} in {}: {} is {c:?}", theme.name, e.name);
                }
                let next = &themes[(k + 5) % themes.len()];
                for (when, theme) in [("new", theme), ("after a change", next)] {
                    apply_theme(&mut doc, theme);
                    for issue in crate::design::design_check(&doc, &mut text, std::path::Path::new("."), theme) {
                        if issue.level == crate::design::Level::Warning {
                            problems.push(format!("{style:?} in {} ({when}): {} {}", theme.name, issue.title, issue.detail));
                        }
                    }
                }
            }
        }
        assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
    }

    #[test]
    fn a_list_is_set_in_one_size() {
        let mut text = TextEngine::new();
        let theme = default_theme();
        let mut o = sample(5);
        o.bullets[1].title = "Invite only the people who decide".into();
        for style in InfographicStyle::ALL.into_iter().filter(|s| *s != InfographicStyle::Bubbles) {
            let parts = build(style, &o, &theme, &mut text).unwrap();
            for what in [" title", " text"] {
                let sizes: Vec<f64> = parts.iter().filter(|e| e.name.starts_with("Bullet ") && e.name.ends_with(what)).filter_map(|e| if let ElementKind::Text(t) = &e.kind { Some(t.font_size) } else { None }).collect();
                assert!(sizes.iter().all(|s| (s - sizes[0]).abs() < 0.01), "{style:?}{what}: {sizes:?}");
            }
        }
    }

    #[test]
    fn ordered_styles_give_every_bullet_the_same_weight() {
        let mut text = TextEngine::new();
        for style in [InfographicStyle::Chapters, InfographicStyle::Chain, InfographicStyle::Switchback] {
            for n in style.range().0..=style.range().1 {
                let parts = build(style, &sample(n), &default_theme(), &mut text).unwrap();
                let look = |e: &Element| match &e.kind {
                    ElementKind::Icon(i) => format!("{} {:?}", i.size, i.color),
                    ElementKind::Text(t) => format!("{} {} {:?}", t.font_size, t.weight, t.color),
                    ElementKind::Ellipse(c) => format!("{} {:?} {:?}", c.width, c.fill, c.stroke),
                    _ => String::new(),
                };
                for what in [" title", " text", " icon", ": number", ": link", ": badge", ": stop"] {
                    let looks: Vec<String> = parts.iter().filter(|e| e.name.ends_with(what)).map(look).collect();
                    assert!(looks.iter().all(|l| *l == looks[0]), "{style:?} × {n}{what}: {looks:?}");
                }
                let numbers: Vec<&str> = parts.iter().filter(|e| e.name.ends_with(": number")).filter_map(|e| if let ElementKind::Text(t) = &e.kind { Some(t.content.as_str()) } else { None }).collect();
                assert_eq!(numbers, (1..=n).map(|i| i.to_string()).collect::<Vec<_>>(), "{style:?}: the order shows");
            }
        }
    }

    #[test]
    fn words_on_a_wash_stay_readable_in_every_theme() {
        use glide_core::theme::{contrast_ratio, relative_luminance};
        let mut text = TextEngine::new();
        // Colors are mixed as light, so by luminance, when a slide is drawn.
        let ratio = |ink: Color, fill: Color, bg: Color| {
            let a = fill.a() as f64 / 255.0;
            let (l, t) = (relative_luminance(fill) * a + relative_luminance(bg) * (1.0 - a), relative_luminance(ink));
            ((l.max(t) + 0.05) / (l.min(t) + 0.05)).min(contrast_ratio(ink, glide_core::theme::blend_over(fill, bg)))
        };
        for theme in builtin_themes() {
            let parts = build(InfographicStyle::Skyline, &sample(6), &theme, &mut text).unwrap();
            for e in parts.iter().filter(|e| e.name == "Skyline: tower") {
                let ElementKind::Rect(r) = &e.kind else { continue };
                let fill = r.fill.unwrap();
                if fill.a() == 0xFF {
                    continue;
                }
                for bg in [Some(theme.background), theme.background_to].into_iter().flatten() {
                    let ratio = ratio(theme.text, fill, bg);
                    assert!(ratio >= 4.5, "{}: {ratio:.1} on a wash of {}", theme.name, fill.a());
                }
            }
        }
    }

    /// Writes decks of every style to look at: `GLIDEDECK_SNAPSHOTS=<dir>`.
    #[test]
    fn sample_decks() {
        let Some(dir) = std::env::var_os("GLIDEDECK_SNAPSHOTS").map(std::path::PathBuf::from) else { return };
        let mut text = TextEngine::new();
        for (name, theme, pick) in [("darkroom-5", 10, 5), ("most", 0, 8), ("fewest", 11, 0), ("other-theme", 4, 5)] {
            let mut doc = Document::new(name);
            apply_theme(&mut doc, &builtin_themes()[theme]);
            for (i, style) in InfographicStyle::ALL.into_iter().enumerate() {
                let n = (pick as usize).clamp(style.range().0, style.range().1);
                let id = place(&mut doc, style, &sample(n), &mut text, (DVec2::new(i as f64 * 2000.0, 0.0), 1600.0, 0.0)).unwrap();
                doc.path.push(Step::new(&id));
            }
            std::fs::write(dir.join(format!("{name}.glide.json")), serde_json::to_string(&doc).unwrap()).unwrap();
        }
    }

    #[test]
    fn long_text_shrinks_and_then_says_so() {
        let mut text = TextEngine::new();
        let theme = default_theme();
        let long = Bullet::new("Internationalization", "A sentence that goes on for a while, with a few more words than anyone should put on a slide, really.");
        let too_long = Bullet::new("Pneumonoultramicroscopicsilicovolcanoconiosis-".repeat(4), "word ".repeat(200));
        for style in InfographicStyle::ALL {
            let mut o = sample(4);
            o.bullets[1] = long.clone();
            if let Ok(parts) = build(style, &o, &theme, &mut text) {
                assert_eq!(overflow(&parts, &mut text), None, "{style:?}");
            }
            o.bullets[1] = too_long.clone();
            assert_eq!(build(style, &o, &theme, &mut text), Err(Misfit::TooLong), "{style:?}");
        }
    }

    #[test]
    fn right_to_left_lists_are_mirrored() {
        let mut text = TextEngine::new();
        let o = parse("# פגישה טובה\n- מטרה: החלטה אחת\n- אנשים: עד 7\n- זמן: 25 דקות\n- סיכום: מי עושה מה");
        for style in InfographicStyle::ALL {
            let parts = build(style, &o, &default_theme(), &mut text).unwrap();
            assert_eq!(overflow(&parts, &mut text), None, "{style:?}");
        }
        let parts = build(InfographicStyle::Skyline, &o, &default_theme(), &mut text).unwrap();
        let x = |name: &str| parts.iter().find(|e| e.name == name).unwrap().transform.x;
        assert!(x("Bullet 1 title") > x("Bullet 3 title"), "the first tower is on the right");
    }

    #[test]
    fn numbers_come_from_the_bullets_only() {
        let mut text = TextEngine::new();
        let parts = build(InfographicStyle::NumberWall, &sample(5), &default_theme(), &mut text).unwrap();
        let shown: Vec<&str> = parts.iter().filter(|e| e.name.ends_with(" number")).filter_map(|e| if let ElementKind::Text(t) = &e.kind { Some(t.content.as_str()) } else { None }).collect();
        assert_eq!(shown, ["1", "7", "24h", "25"]);
        assert!(parts.iter().any(|e| e.name == "Bullet 5 icon" && !e.hidden), "a bullet without a number shows its icon");
    }

    #[test]
    fn a_slide_reads_back_and_changes_style_keeping_what_the_user_did() {
        let mut text = TextEngine::new();
        let theme = default_theme();
        for from in InfographicStyle::ALL {
            let (mut doc, frame) = slide(from, &sample(5), &theme, &mut text);
            // Edit a title, swap an icon, animate it, add something of one's own.
            let id = |doc: &Document, name: &str| doc.elements.iter().find(|e| e.name == name).unwrap_or_else(|| panic!("{from:?}: {name}")).id.clone();
            let (title, swapped) = (id(&doc, "Bullet 2 title"), id(&doc, "Bullet 3 icon"));
            if let Some(ElementKind::Text(t)) = doc.get_mut(&title).map(|e| &mut e.kind) {
                t.content = "Edited".into();
            }
            if let Some(ElementKind::Icon(i)) = doc.get_mut(&swapped).map(|e| &mut e.kind) {
                i.name = "acorn".into();
            }
            doc.path[0].builds.push(Build::new(&title, Effect::Rise));
            let mut own = named(rect(20.0, 20.0, 0.0, theme.accents[1]), "Mine", at(3000.0, -500.0));
            own.id = "mine".into();
            doc.add(own);
            for to in InfographicStyle::ALL {
                let (style, outline) = read(&doc, &frame).unwrap();
                redraw(&mut doc, &frame, to, &outline, &mut text, &[]).unwrap();
                let (now, again) = read(&doc, &frame).unwrap();
                assert_eq!(now, to, "{style:?} → {to:?}");
                assert_eq!(again, outline, "{style:?} → {to:?}");
                assert_eq!((again.title.as_str(), again.bullets[1].title.as_str()), ("How to run a better meeting", "Edited"));
                assert_eq!(again.bullets[2].icon.as_deref(), Some("acorn"));
            }
            assert!(doc.get(&title).is_some_and(|e| e.name == "Bullet 2 title"), "the animated title kept its id");
            assert_eq!(doc.elements.last().map(|e| e.id.as_str()), Some("mine"), "own objects stay on top");
            let mut ids: Vec<&str> = doc.elements.iter().map(|e| e.id.as_str()).collect();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), doc.elements.len(), "ids stay unique");
        }
    }

    #[test]
    fn a_text_box_becomes_a_list() {
        let theme = default_theme();
        let mut doc = Document::new("t");
        let frame = doc.add(Element::new(ElementKind::Frame(Frame::widescreen(1600.0))));
        let heading = doc.add(named(text(&theme, TextRole::Heading, "Our plan", None, TextAlign::Left, None), "", at(0.0, -300.0)));
        let list = doc.add(named(crate::layouts::bullets(&theme, "Fast: ships daily\nSafe\nLoved", 30.0, 800.0), "", at(0.0, 0.0)));
        let s = list_source(&doc, &list).unwrap();
        assert_eq!(s.outline, parse("# Our plan\n- Fast: ships daily\n- Safe\n- Loved"));
        assert_eq!((s.frame.as_deref(), s.alone), (Some(frame.as_str()), true));
        assert_eq!(s.parts, [list.clone(), heading.clone()]);
        assert_eq!(list_source(&doc, &heading), None, "one line is not a list");

        let mut engine = TextEngine::new();
        redraw(&mut doc, &frame, InfographicStyle::Poster, &s.outline, &mut engine, &s.parts).unwrap();
        assert!(doc.get(&list).is_none() && doc.get(&heading).is_none());
        assert_eq!(read(&doc, &frame).unwrap().1.title, "Our plan");

        doc.add(named(rect(50.0, 50.0, 0.0, theme.accents[0]), "Logo", at(700.0, 400.0)));
        let list = doc.add(named(crate::layouts::bullets(&theme, "A\nB", 30.0, 800.0), "", at(0.0, 0.0)));
        assert!(!list_source(&doc, &list).unwrap().alone);
    }
}
