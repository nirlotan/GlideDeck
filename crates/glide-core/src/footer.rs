//! Slide numbers and a footer line. They are not stored as objects: the show
//! and the exports draw them from this setting, so they always match the
//! slide order.

use crate::document::Document;
use crate::element::{Element, ElementKind, TextAlign, TextBlock, Transform};
use glam::DVec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Footer {
    /// Show each slide's number in its bottom right corner.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub numbers: bool,
    /// A line of text in every slide's bottom left corner.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
}

impl Footer {
    pub fn is_off(&self) -> bool {
        !self.numbers && self.text.trim().is_empty()
    }
}

/// Prefix of the ids of the text boxes `decorate` adds.
pub const ID_PREFIX: &str = "~footer-";

/// The document with its slide numbers and footer added as text boxes, or
/// `None` when both are off. A slide the path visits twice shows the number
/// of its first visit.
pub fn decorate(doc: &Document) -> Option<Document> {
    if doc.footer.is_off() {
        return None;
    }
    let theme = doc.theme.clone().unwrap_or_else(crate::theme::default_theme);
    let mut out = doc.clone();
    let mut seen: Vec<&str> = Vec::new();
    for (i, step) in doc.path.iter().enumerate() {
        if seen.contains(&step.frame.as_str()) {
            continue;
        }
        seen.push(&step.frame);
        let Some(frame) = doc.get(&step.frame) else { continue };
        let ElementKind::Frame(f) = &frame.kind else { continue };
        let size = f.height * 0.026;
        let margin = f.height * 0.045;
        let box_w = f.width * 0.42;
        let line = |text: String, align: TextAlign, x: f64, id: String| {
            let mut t = TextBlock::new(text);
            t.font_size = size;
            t.font_family = theme.body_font.clone();
            t.color = theme.muted;
            t.align = align;
            t.line_height = 1.2;
            t.max_width = Some(box_w);
            let local = DVec2::new(x, f.height * 0.5 - margin);
            let at = frame.transform.affine().transform_point2(local);
            let mut el = Element::new(ElementKind::Text(t)).with_transform(Transform { x: at.x, y: at.y, ..frame.transform });
            el.id = id;
            el.locked = true;
            el
        };
        let x = f.width * 0.5 - margin - box_w * 0.5;
        if doc.footer.numbers {
            out.elements.push(line((i + 1).to_string(), TextAlign::Right, x, format!("{ID_PREFIX}n{i}")));
        }
        if !doc.footer.text.trim().is_empty() {
            out.elements.push(line(doc.footer.text.trim().to_owned(), TextAlign::Left, -x, format!("{ID_PREFIX}t{i}")));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Step;
    use crate::element::Frame;

    #[test]
    fn numbers_and_footer_are_added_once_per_slide() {
        let mut doc = Document::new("t");
        let a = doc.add(Element::new(ElementKind::Frame(Frame::widescreen(1600.0))));
        let b = doc.add(Element::new(ElementKind::Frame(Frame::widescreen(1600.0))).with_transform(Transform { x: 3000.0, ..Default::default() }));
        doc.path = vec![Step::new(&a), Step::new(&b), Step::new(&a)];
        assert!(decorate(&doc).is_none(), "off by default");
        doc.footer.numbers = true;
        let with = decorate(&doc).unwrap();
        assert_eq!(with.elements.len(), 4, "one number per slide, not per visit");
        doc.footer.text = "Acme".into();
        let with = decorate(&doc).unwrap();
        assert_eq!(with.elements.len(), 6);
        let ElementKind::Text(t) = &with.elements[2].kind else { panic!() };
        assert_eq!(t.content, "1");
        // The setting round-trips and stays out of files that don't use it.
        assert!(!Document::new("x").to_json().contains("footer"));
        assert_eq!(Document::from_json(&doc.to_json()).unwrap(), doc);
    }
}
