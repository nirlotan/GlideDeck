//! In-place text editing on the canvas.
//!
//! Editing goes through cosmic-text — the same engine that shapes and renders
//! the text — so right-to-left scripts (Hebrew, Arabic), mixed bidi text,
//! complex shaping, word motion and selection all behave correctly, and the
//! caret lines up exactly with the rendered glyphs at any zoom or rotation.

use crate::app::GlideDeckApp;
use crate::canvas::dvec;
use crate::textformat::{Pending, TextFormat};
use crate::theme;
use eframe::egui::{self, Event, Key, Pos2};
use glam::DVec2;
use glide_core::ElementKind;
use glide_render::{EditAction, EditState, TextMotion};

pub struct TextEditSession {
    pub id: String,
    pub state: EditState,
    caret: Option<[DVec2; 2]>,
    selection: Vec<[DVec2; 2]>,
    /// Time of the last edit or caret move (keeps the caret solid while typing).
    activity: f64,
    dragging: bool,
    /// Formatting chosen with no selection, for the next characters typed.
    pub pending: Option<Pending>,
    /// Screen rect of the floating format bar (clicks there keep editing).
    pub format_bar: Option<egui::Rect>,
}

impl GlideDeckApp {
    /// Starts editing a text element. `at` is a world point to place the
    /// caret; otherwise everything is selected.
    pub fn start_text_edit(&mut self, id: &str, at: Option<DVec2>) {
        let Some(el) = self.doc.get(id) else { return };
        let ElementKind::Text(t) = &el.kind else { return };
        let state = EditState::select_all(&t.content);
        self.selection = vec![id.to_owned()];
        self.tool = crate::app::Tool::Select;
        self.text_edit = Some(TextEditSession {
            id: id.to_owned(),
            state,
            caret: None,
            selection: Vec::new(),
            activity: 0.0,
            dragging: false,
            pending: None,
            format_bar: None,
        });
        match at {
            Some(world) => {
                let local = el.transform.affine().inverse().transform_point2(world);
                self.apply_edit(&[EditAction::Click { at: local, extend: false }], None);
            }
            None => self.apply_edit(&[], None),
        }
    }

    pub fn stop_text_edit(&mut self) {
        if let Some(session) = self.text_edit.take() {
            // Like Keynote: an emptied text box disappears.
            let empty = matches!(self.doc.get(&session.id).map(|e| &e.kind), Some(ElementKind::Text(t)) if t.content.trim().is_empty());
            if empty {
                self.doc.remove(&session.id);
                self.selection.retain(|s| *s != session.id);
            }
        }
    }

    fn apply_edit(&mut self, actions: &[EditAction], ctx: Option<&egui::Context>) {
        let Some(session) = &mut self.text_edit else { return };
        let Some(el) = self.doc.get_mut(&session.id) else {
            self.text_edit = None;
            return;
        };
        let ElementKind::Text(t) = &mut el.kind else { return };
        let result = self.renderer.text.edit(t, session.state, actions);
        if t.content != result.content {
            // Keeps formatting attached to the unchanged text; typed text takes
            // the pending formatting, if any.
            let typed = t.set_content(result.content);
            if let Some(p) = session.pending.take()
                && !typed.is_empty()
            {
                crate::textformat::apply_pending(t, typed, &p);
            }
        }
        // Moving the caret forgets formatting chosen for the old position.
        if actions.iter().any(|a| !matches!(a, EditAction::Insert(_) | EditAction::Enter | EditAction::Copy)) && !actions.is_empty() {
            session.pending = None;
        }
        session.state = result.state;
        session.caret = result.caret;
        session.selection = result.selection;
        if !actions.is_empty()
            && let Some(ctx) = ctx
        {
            session.activity = ctx.input(|i| i.time);
        }
        if let (Some(copied), Some(ctx)) = (result.copied, ctx) {
            ctx.copy_text(copied);
        }
    }

    /// Recomputes the caret and selection after the text changed outside an edit.
    pub fn refresh_text_edit(&mut self) {
        let pending = self.text_edit.as_ref().and_then(|s| s.pending);
        self.apply_edit(&[], None);
        if let Some(s) = &mut self.text_edit {
            s.pending = pending;
        }
    }

    /// Handles keyboard and mouse input while editing. Returns true when the
    /// canvas should skip its normal interaction this frame.
    pub fn text_edit_input(&mut self, ui: &egui::Ui, response: &egui::Response, rect: egui::Rect) -> bool {
        let Some(session) = &self.text_edit else { return false };
        let id = session.id.clone();
        let ctx = ui.ctx().clone();
        let Some(el) = self.doc.get(&id).cloned() else {
            self.text_edit = None;
            return false;
        };
        if self.selection != [id.clone()] {
            self.stop_text_edit();
            return false;
        }

        // Keep keyboard focus on the canvas so arrows/tab aren't used for UI navigation.
        response.request_focus();
        ctx.memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true },
            )
        });

        let mut actions = Vec::new();
        let mut formats = Vec::new();
        let mut exit = false;
        let shift_held = ctx.input(|i| i.modifiers.shift);
        let mac = ctx.os() == egui::os::OperatingSystem::Mac;
        for ev in ctx.input(|i| i.events.clone()) {
            match ev {
                Event::Text(s) if !s.chars().all(char::is_control) => actions.push(EditAction::Insert(s)),
                Event::Ime(egui::ImeEvent::Commit(s)) if !s.is_empty() => actions.push(EditAction::Insert(s)),
                Event::Paste(s) => actions.push(EditAction::Insert(s.replace("\r\n", "\n"))),
                Event::Copy => actions.push(EditAction::Copy),
                // egui reports Ctrl/⌘+Shift+X as a cut; here it means strikethrough.
                Event::Cut if shift_held => formats.push(TextFormat::Strike),
                Event::Cut => actions.push(EditAction::Cut),
                Event::Key { key: Key::Escape, pressed: true, .. } => exit = true,
                Event::Key { key, pressed: true, modifiers, .. } => {
                    let format = match key {
                        _ if !modifiers.command => None,
                        Key::B => Some(TextFormat::Bold),
                        Key::I => Some(TextFormat::Italic),
                        Key::U => Some(TextFormat::Underline),
                        Key::CloseBracket | Key::Period => Some(TextFormat::Bigger),
                        Key::OpenBracket | Key::Comma => Some(TextFormat::Smaller),
                        Key::Backslash => Some(TextFormat::Clear),
                        _ => None,
                    };
                    match format {
                        Some(f) => formats.push(f),
                        None => actions.extend(key_command(key, modifiers, mac)),
                    }
                }
                _ => {}
            }
        }

        // Mouse: click/drag inside the text moves the caret or selects; outside ends editing.
        let (camera, vp) = (self.camera, self.viewport());
        let inverse = el.transform.affine().inverse();
        let to_local = move |p: Pos2| inverse.transform_point2(camera.screen_to_world(dvec(p - rect.min), vp));
        let (pressed, down, released, double, triple, pos, shift) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
                i.pointer.button_double_clicked(egui::PointerButton::Primary),
                i.pointer.button_triple_clicked(egui::PointerButton::Primary),
                i.pointer.interact_pos(),
                i.modifiers.shift,
            )
        });
        let on_bar = pos.is_some_and(|p| self.text_edit.as_ref().and_then(|s| s.format_bar).is_some_and(|r| r.contains(p)));
        if let Some(p) = pos
            && rect.contains(p)
            && !on_bar
        {
            let size = self.renderer.local_size(&el);
            let tolerance = 6.0 / self.camera.zoom;
            let inside = el.hit_test(self.camera.screen_to_world(dvec(p - rect.min), self.viewport()), size, tolerance);
            if pressed && !inside {
                self.stop_text_edit();
                return false;
            }
            if triple && inside {
                actions.push(EditAction::TripleClick { at: to_local(p) });
            } else if double && inside {
                actions.push(EditAction::DoubleClick { at: to_local(p) });
            } else if pressed {
                actions.push(EditAction::Click { at: to_local(p), extend: shift });
                if let Some(s) = &mut self.text_edit {
                    s.dragging = true;
                }
            } else if down && self.text_edit.as_ref().is_some_and(|s| s.dragging) && ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                actions.push(EditAction::Drag { at: to_local(p) });
            }
        }
        if released && let Some(s) = &mut self.text_edit {
            s.dragging = false;
        }

        if exit {
            self.stop_text_edit();
            return true;
        }
        if !actions.is_empty() {
            self.apply_edit(&actions, Some(&ctx));
        }
        for f in formats {
            self.format_text(f);
        }
        ctx.set_cursor_icon(egui::CursorIcon::Text);
        true
    }

}

/// The editing command for a key press while editing text, the way the
/// platform's own text fields do it. On macOS: ⌥ moves and deletes by word,
/// ⌘ to the start or end of the line (⌘↑/⌘↓ of the whole text) and Control
/// gives the Emacs keys (⌃A, ⌃E, ⌃K...). Elsewhere Ctrl moves and deletes by
/// word, and Home/End go to the line's ends (with Ctrl, the text's).
pub(crate) fn key_command(key: Key, m: egui::Modifiers, mac: bool) -> Option<EditAction> {
    use TextMotion as M;
    let mv = |motion| Some(EditAction::Move { motion, select: m.shift });
    let delete_to = |motion| Some(EditAction::DeleteTo(motion));
    if mac {
        let cmd = m.mac_cmd || m.command;
        if m.ctrl && !cmd && !m.alt {
            return match key {
                Key::A => mv(M::ParagraphStart),
                Key::E => mv(M::ParagraphEnd),
                Key::B => mv(M::Previous),
                Key::F => mv(M::Next),
                Key::P => mv(M::Up),
                Key::N => mv(M::Down),
                Key::H => Some(EditAction::Backspace),
                Key::D => Some(EditAction::Delete),
                Key::K => delete_to(M::ParagraphEnd),
                _ => None,
            };
        }
        return match key {
            Key::ArrowLeft => mv(if cmd { M::Home } else if m.alt { M::LeftWord } else { M::Left }),
            Key::ArrowRight => mv(if cmd { M::End } else if m.alt { M::RightWord } else { M::Right }),
            Key::ArrowUp => mv(if cmd { M::BufferStart } else if m.alt { M::ParagraphStart } else { M::Up }),
            Key::ArrowDown => mv(if cmd { M::BufferEnd } else if m.alt { M::ParagraphEnd } else { M::Down }),
            Key::Home => mv(if cmd { M::BufferStart } else { M::Home }),
            Key::End => mv(if cmd { M::BufferEnd } else { M::End }),
            Key::Backspace if cmd => delete_to(M::Home),
            Key::Backspace if m.alt => delete_to(M::PreviousWord),
            Key::Backspace => Some(EditAction::Backspace),
            Key::Delete if cmd => delete_to(M::End),
            Key::Delete if m.alt => delete_to(M::NextWord),
            Key::Delete => Some(EditAction::Delete),
            Key::Enter if !cmd => Some(EditAction::Enter),
            Key::A if cmd => Some(EditAction::SelectAll),
            _ => None,
        };
    }
    let word = m.ctrl || m.command;
    match key {
        Key::ArrowLeft => mv(if word { M::LeftWord } else { M::Left }),
        Key::ArrowRight => mv(if word { M::RightWord } else { M::Right }),
        Key::ArrowUp => mv(if word { M::ParagraphStart } else { M::Up }),
        Key::ArrowDown => mv(if word { M::ParagraphEnd } else { M::Down }),
        Key::Home => mv(if word { M::BufferStart } else { M::Home }),
        Key::End => mv(if word { M::BufferEnd } else { M::End }),
        Key::Backspace if word => delete_to(M::PreviousWord),
        Key::Backspace => Some(EditAction::Backspace),
        Key::Delete if word => delete_to(M::NextWord),
        Key::Delete => Some(EditAction::Delete),
        Key::Enter if !word => Some(EditAction::Enter),
        Key::A if word => Some(EditAction::SelectAll),
        _ => None,
    }
}

impl GlideDeckApp {
    /// Draws the selection, caret and editing outline, and tells the OS where
    /// the caret is (for IME candidate windows).
    pub fn paint_text_edit(&mut self, painter: &egui::Painter, rect: egui::Rect) {
        let Some(session) = &self.text_edit else { return };
        let Some(el) = self.doc.get(&session.id) else { return };
        let p = theme::palette(painter.ctx());
        let affine = el.transform.affine();
        let vp = self.viewport();
        let to_screen = |local: DVec2| {
            let s = self.camera.world_to_screen(affine.transform_point2(local), vp);
            rect.min + egui::vec2(s.x as f32, s.y as f32)
        };
        for [a, b] in &session.selection {
            let pts = vec![to_screen(*a), to_screen(DVec2::new(b.x, a.y)), to_screen(*b), to_screen(DVec2::new(a.x, b.y))];
            painter.add(egui::Shape::convex_polygon(pts, p.accent.gamma_multiply(0.28), egui::Stroke::NONE));
        }
        let now = painter.ctx().input(|i| i.time);
        let since = now - session.activity;
        let visible = since < 0.6 || (since * 1.6).fract() < 0.6;
        if let Some([top, bottom]) = session.caret {
            let (t, b) = (to_screen(top), to_screen(bottom));
            if visible {
                painter.line_segment([t, b], egui::Stroke::new(2.0, p.accent));
            }
            let caret_rect = egui::Rect::from_two_pos(t, b).expand(1.0);
            painter.ctx().output_mut(|o| {
                o.ime = Some(egui::output::IMEOutput {
                    purpose: egui::IMEPurpose::Normal,
                    rect: caret_rect.expand(40.0),
                    cursor_rect: caret_rect,
                    should_interrupt_composition: false,
                })
            });
        }
        painter.ctx().request_repaint_after(std::time::Duration::from_millis(120));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Modifiers;
    use glide_render::TextMotion as M;

    fn mv(motion: M, select: bool) -> Option<EditAction> {
        Some(EditAction::Move { motion, select })
    }

    #[test]
    fn mac_keys_move_like_native_text_fields() {
        let cmd = Modifiers::MAC_CMD | Modifiers::COMMAND;
        let k = |key, m| key_command(key, m, true);
        assert_eq!(k(Key::ArrowLeft, Modifiers::NONE), mv(M::Left, false));
        assert_eq!(k(Key::ArrowLeft, Modifiers::ALT), mv(M::LeftWord, false));
        assert_eq!(k(Key::ArrowRight, Modifiers::ALT | Modifiers::SHIFT), mv(M::RightWord, true));
        // ⌘← / ⌘→ go to the ends of the line, not by word.
        assert_eq!(k(Key::ArrowLeft, cmd), mv(M::Home, false));
        assert_eq!(k(Key::ArrowRight, cmd | Modifiers::SHIFT), mv(M::End, true));
        assert_eq!(k(Key::ArrowUp, cmd), mv(M::BufferStart, false));
        assert_eq!(k(Key::ArrowDown, cmd | Modifiers::SHIFT), mv(M::BufferEnd, true));
        assert_eq!(k(Key::ArrowUp, Modifiers::ALT), mv(M::ParagraphStart, false));
        // Deleting by word and to the line's ends.
        assert_eq!(k(Key::Backspace, Modifiers::NONE), Some(EditAction::Backspace));
        assert_eq!(k(Key::Backspace, Modifiers::ALT), Some(EditAction::DeleteTo(M::PreviousWord)));
        assert_eq!(k(Key::Backspace, cmd), Some(EditAction::DeleteTo(M::Home)));
        assert_eq!(k(Key::Delete, Modifiers::ALT), Some(EditAction::DeleteTo(M::NextWord)));
        assert_eq!(k(Key::Delete, cmd), Some(EditAction::DeleteTo(M::End)));
        // The Control keys of every macOS text field.
        assert_eq!(k(Key::A, Modifiers::CTRL), mv(M::ParagraphStart, false));
        assert_eq!(k(Key::E, Modifiers::CTRL | Modifiers::SHIFT), mv(M::ParagraphEnd, true));
        assert_eq!(k(Key::K, Modifiers::CTRL), Some(EditAction::DeleteTo(M::ParagraphEnd)));
        assert_eq!(k(Key::A, cmd), Some(EditAction::SelectAll));
        assert_eq!(k(Key::Enter, Modifiers::SHIFT), Some(EditAction::Enter));
    }

    #[test]
    fn windows_and_linux_keys_use_ctrl_for_words() {
        let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
        let k = |key, m| key_command(key, m, false);
        assert_eq!(k(Key::ArrowLeft, ctrl), mv(M::LeftWord, false));
        assert_eq!(k(Key::ArrowRight, ctrl | Modifiers::SHIFT), mv(M::RightWord, true));
        assert_eq!(k(Key::Home, Modifiers::NONE), mv(M::Home, false));
        assert_eq!(k(Key::End, ctrl | Modifiers::SHIFT), mv(M::BufferEnd, true));
        assert_eq!(k(Key::Backspace, ctrl), Some(EditAction::DeleteTo(M::PreviousWord)));
        assert_eq!(k(Key::Delete, ctrl), Some(EditAction::DeleteTo(M::NextWord)));
        assert_eq!(k(Key::A, ctrl), Some(EditAction::SelectAll));
    }
}
