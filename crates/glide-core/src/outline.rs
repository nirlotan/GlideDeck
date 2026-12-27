//! A plain-text list read as slide content: an optional heading and bullets,
//! each with a title and optional text. Understands lists as people type and
//! paste them: any marker, "Title: text", indented lines, Markdown bold.

use serde::{Deserialize, Serialize};

/// One bullet: a short title and, optionally, a sentence about it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bullet {
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// A chosen icon, by name. `None` lets the words decide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

impl Bullet {
    pub fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Bullet { title: title.into(), text: text.into(), icon: None }
    }
}

/// A heading and its bullets.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Outline {
    #[serde(default)]
    pub title: String,
    pub bullets: Vec<Bullet>,
}

/// Longest first part of "Title: text" that still reads as a title.
const MAX_TITLE: usize = 60;

/// The line without its list marker, and whether it had one.
fn strip_marker(line: &str) -> (&str, bool) {
    let s = line.trim();
    let mut chars = s.chars();
    if let Some(c) = chars.next()
        && "-*+•–—◦▪▫■□●○·‣⁃→✓✔".contains(c)
    {
        let rest = chars.as_str();
        // A bullet that is still empty.
        if rest.is_empty() {
            return ("", true);
        }
        // "-5 degrees" and "**Bold**" are not list markers.
        if rest.starts_with(char::is_whitespace) || !"-*+–—".contains(c) {
            let rest = rest.trim_start();
            let rest = ["[ ]", "[x]", "[X]"].iter().find_map(|b| rest.strip_prefix(b)).unwrap_or(rest);
            return (rest.trim(), true);
        }
    }
    // "1.", "12)", "(3)"
    let inner = s.strip_prefix('(').unwrap_or(s);
    let digits = inner.chars().take_while(char::is_ascii_digit).count();
    if (1..=2).contains(&digits)
        && let Some(rest) = inner[digits..].strip_prefix(['.', ')'])
        && (rest.is_empty() || rest.starts_with(char::is_whitespace))
    {
        return (rest.trim(), true);
    }
    (s, false)
}

/// Drops Markdown bold and code marks.
fn plain(s: &str) -> String {
    s.replace("**", "").replace("__", "").replace('`', "").trim().to_owned()
}

/// Splits "Title: text", "Title - text" or a tab-separated pair.
fn split(line: &str) -> Bullet {
    let line = plain(line);
    let mut cut: Option<(usize, usize)> = None;
    for sep in ["\t", ": ", "：", " - ", " – ", " — ", "—", " | "] {
        if let Some(i) = line.find(sep)
            && cut.is_none_or(|(at, _)| i < at)
        {
            cut = Some((i, sep.len()));
        }
    }
    // A first sentence works as a title for the rest.
    let cut = cut.or_else(|| line.find(". ").map(|i| (i, 2)));
    if let Some((i, len)) = cut {
        let (title, text) = (line[..i].trim(), line[i + len..].trim());
        if !title.is_empty() && !text.is_empty() && title.chars().count() <= MAX_TITLE {
            return Bullet::new(title, text);
        }
    }
    Bullet::new(line.trim_end_matches([':', ' ']), "")
}

fn add_text(b: &mut Bullet, more: &str) {
    let more = plain(more);
    if more.is_empty() {
        return;
    }
    if b.text.is_empty() {
        b.text = more;
    } else {
        b.text.push_str(if b.text.ends_with(['.', '!', '?', ':', ';', ',']) { " " } else { ", " });
        b.text.push_str(&more);
    }
}

/// Reads a typed or pasted list.
pub fn parse(source: &str) -> Outline {
    struct Line<'a> {
        indent: usize,
        raw: &'a str,
        body: &'a str,
        marked: bool,
        after_blank: bool,
    }
    let mut out = Outline::default();
    let mut lines: Vec<Line> = Vec::new();
    let mut blank = false;
    for raw in source.lines() {
        if raw.trim().is_empty() {
            blank = true;
            continue;
        }
        let hashes = raw.trim_start().chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && raw.trim_start()[hashes..].starts_with(' ') {
            let heading = plain(&raw.trim_start()[hashes..]);
            // The first heading names the slide; later ones are points.
            if out.title.is_empty() && lines.is_empty() {
                out.title = heading;
                blank = false;
                continue;
            }
        }
        let indent = raw.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum();
        let unhashed = if hashes > 0 { raw.trim_start()[hashes..].trim() } else { raw };
        let (body, marked) = strip_marker(unhashed);
        if !body.is_empty() {
            lines.push(Line { indent, raw: body, body, marked, after_blank: blank && !lines.is_empty() });
        }
        blank = false;
    }
    // A first line that stands apart from the list is its heading.
    if out.title.is_empty() && lines.len() >= 2 && !lines[0].marked {
        let rest = &lines[1..];
        let apart = rest.iter().all(|l| l.marked || l.indent > lines[0].indent) && rest.iter().any(|l| l.marked);
        let ends_with_colon = lines[0].raw.ends_with(':');
        let gap = rest[0].after_blank && rest.len() >= 2 && rest[1..].iter().all(|l| !l.after_blank);
        if apart || ends_with_colon || gap {
            out.title = plain(lines[0].body).trim_end_matches(':').to_owned();
            lines.remove(0);
        }
    }
    let any_marked = lines.iter().any(|l| l.marked);
    let base = lines.iter().filter(|l| l.marked || !any_marked).map(|l| l.indent).min().unwrap_or(0);
    for l in &lines {
        // Indented lines, and plain lines inside a marked list, belong to the bullet above.
        let belongs = l.indent >= base + 2 || (any_marked && !l.marked);
        match out.bullets.last_mut() {
            Some(b) if belongs => add_text(b, l.body),
            _ => out.bullets.push(split(l.body)),
        }
    }
    out.bullets.retain(|b| !b.title.is_empty() || !b.text.is_empty());
    out
}

impl Outline {
    /// The list as text that [`parse`] reads back the same way.
    pub fn to_text(&self) -> String {
        let one_line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut s = String::new();
        if !self.title.trim().is_empty() {
            s.push_str(&format!("# {}\n", one_line(&self.title)));
        }
        for b in &self.bullets {
            let (title, text) = (one_line(&b.title), one_line(&b.text));
            match (title.is_empty(), text.is_empty()) {
                (false, false) => s.push_str(&format!("- {title}: {text}\n")),
                (true, _) => s.push_str(&format!("- {text}\n")),
                (_, true) => s.push_str(&format!("- {title}\n")),
            }
        }
        s
    }
}

/// The number a bullet is about, short enough to set very large: "18%",
/// "$3.5M", "24h". `None` when the bullet has no number of its own.
pub fn key_number(b: &Bullet) -> Option<String> {
    let mut plain_number = None;
    let mut year = None;
    for source in [&b.text, &b.title] {
        for (number, rank) in numbers(source) {
            match rank {
                Rank::Measured => return Some(number),
                Rank::Plain => plain_number = plain_number.or(Some(number)),
                Rank::Year => year = year.or(Some(number)),
            }
        }
    }
    plain_number.or(year)
}

#[derive(Clone, Copy, PartialEq)]
enum Rank {
    /// With a currency sign or a unit.
    Measured,
    Plain,
    Year,
}

fn numbers(s: &str) -> Vec<(String, Rank)> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        let mut end = i;
        while end < chars.len() {
            let joins = ",.:/-–".contains(chars[end]) && chars.get(end + 1).is_some_and(char::is_ascii_digit);
            if !chars[end].is_ascii_digit() && !joins {
                break;
            }
            end += 1;
        }
        i = end;
        // "Q3", "H1" and "mp3" are names, not amounts.
        if start > 0 && chars[start - 1].is_alphabetic() {
            continue;
        }
        let mut number: String = chars[start..end].iter().collect();
        let bare_year = number.len() == 4 && (number.starts_with("19") || number.starts_with("20"));
        let mut rank = Rank::Plain;
        let mut before = start;
        if before > 0 && "$€£₪¥₹".contains(chars[before - 1]) {
            before -= 1;
            number.insert(0, chars[before]);
            rank = Rank::Measured;
        }
        if before > 0 && "+-−".contains(chars[before - 1]) && (before == 1 || chars[before - 2].is_whitespace()) {
            number.insert(0, chars[before - 1]);
        }
        let rest: String = chars[end..].iter().collect();
        let word: String = rest.trim_start().chars().take_while(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
        let glued: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
        let suffix = if rest.starts_with('%') || word == "percent" {
            "%"
        } else {
            match glued.as_str() {
                "x" | "X" => "×",
                "k" | "K" => "K",
                "m" | "M" => "M",
                "b" | "B" | "bn" => "B",
                "h" => "h",
                _ if rest.starts_with('×') => "×",
                _ if !glued.is_empty() => {
                    // "1st", "3D": not an amount.
                    continue;
                }
                _ => match word.as_str() {
                    "million" => "M",
                    "billion" => "B",
                    "thousand" => "K",
                    "hour" | "hours" => "h",
                    _ => "",
                },
            }
        };
        if !suffix.is_empty() {
            number.push_str(suffix);
            rank = Rank::Measured;
        } else if rank == Rank::Plain && bare_year {
            rank = Rank::Year;
        }
        if number.chars().count() <= 8 {
            out.push((number, rank));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(o: &Outline) -> Vec<(&str, &str)> {
        o.bullets.iter().map(|b| (b.title.as_str(), b.text.as_str())).collect()
    }

    #[test]
    fn every_marker_and_separator_reads_the_same() {
        let want = vec![("Fast", "ships daily"), ("Safe", "tested")];
        for source in [
            "- Fast: ships daily\n- Safe: tested",
            "* **Fast**: ships daily\n* **Safe**: tested",
            "• Fast - ships daily\n• Safe – tested",
            "•Fast — ships daily\n•Safe — tested",
            "1. Fast: ships daily\n2) Safe: tested",
            "Fast\tships daily\nSafe\ttested",
            "- [ ] Fast: ships daily\n- [x] Safe: tested",
            "- Fast\n  - ships daily\n- Safe\n    tested",
            "- Fast\nships daily\n- Safe\ntested",
            "Fast: ships daily\r\n\r\nSafe: tested\r\n",
        ] {
            let o = parse(source);
            assert_eq!(pairs(&o), want, "{source:?}");
            assert_eq!(o.title, "", "{source:?}");
        }
    }

    #[test]
    fn the_heading_is_found() {
        for source in ["# Plan\n- A\n- B", "Plan\n- A\n- B", "Plan:\nA\nB", "Plan\n\nA\nB", "## Plan\n\nA\nB"] {
            let o = parse(source);
            assert_eq!(o.title, "Plan", "{source:?}");
            assert_eq!(pairs(&o), [("A", ""), ("B", "")], "{source:?}");
        }
        assert_eq!(parse("A\nB\nC").title, "", "a plain list has no heading");
        assert_eq!(parse("A\n\nB\n\nC").bullets.len(), 3);
    }

    #[test]
    fn text_that_is_not_a_title_stays_whole() {
        assert_eq!(pairs(&parse("- See https://example.com/a")), [("See https://example.com/a", "")]);
        assert_eq!(pairs(&parse("- well-known fact")), [("well-known fact", "")]);
        assert_eq!(pairs(&parse("- -5 degrees")), [("-5 degrees", "")]);
        assert_eq!(pairs(&parse("- Grow. Then grow again.")), [("Grow", "Then grow again.")]);
        assert_eq!(pairs(&parse("- A\n  - one\n  - two")), [("A", "one, two")]);
        assert_eq!(pairs(&parse("- שלום: עולם")), [("שלום", "עולם")]);
        assert!(parse(" \n\n").bullets.is_empty() && parse("").bullets.is_empty());
        assert!(parse("-\n* \n1.\n•").bullets.is_empty(), "bullets still to be typed are not bullets");
        assert_eq!(parse("Plan\n- A\n- ").title, "Plan");
    }

    #[test]
    fn text_round_trips() {
        let o = parse("# Plan\n- Fast: ships daily\n- Safe\n- מהיר: כל יום");
        assert_eq!(parse(&o.to_text()), o);
    }

    #[test]
    fn the_number_a_bullet_is_about() {
        let n = |s: &str| key_number(&split(s));
        for (source, want) in [
            ("Invite fewer: Keep it under 7.", "7"),
            ("Brief: Send one page 24 hours ahead.", "24h"),
            ("Growth: In 2025 revenue grew 18%", "18%"),
            ("Raised: $3.5M from 12 investors", "$3.5M"),
            ("Reach: 3 million people", "3M"),
            ("Speed: now 4x faster", "4×"),
            ("Users: 12,400 signed up", "12,400"),
            ("Founded: back in 1998", "1998"),
            ("Support 24/7", "24/7"),
            ("Costs: down -12 percent", "-12%"),
        ] {
            assert_eq!(n(source).as_deref(), Some(want), "{source}");
        }
        for source in ["Q3 review", "The 1st step", "No numbers: at all", "Id: 1234567890123"] {
            assert_eq!(n(source), None, "{source}");
        }
    }
}
