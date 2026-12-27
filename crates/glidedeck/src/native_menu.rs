//! The menu bar at the top of the screen on macOS, built from the same
//! description as the in-window menus (`menus.rs`). Elsewhere this does
//! nothing and the window draws its own menu bar.
//!
//! A Mac hands a shortcut that belongs to a menu command to the menu, not to
//! the window. So commands chosen here are turned back into what the rest of
//! the app expects: clipboard and typing commands become the events a text
//! field understands, the rest become actions.

use crate::app::*;
use eframe::egui;

#[derive(Default)]
pub struct NativeMenu {
    #[cfg(all(target_os = "macos", not(test)))]
    mac: Option<mac::State>,
    /// Commands the menu just ran, so the same key arriving through the window is not run twice.
    recent: Vec<(Action, f64)>,
}

impl NativeMenu {
    /// Whether the system menu bar is showing the menus.
    pub fn active(&self) -> bool {
        #[cfg(all(target_os = "macos", not(test)))]
        {
            self.mac.is_some()
        }
        #[cfg(not(all(target_os = "macos", not(test))))]
        {
            false
        }
    }

    /// The frame's actions: the menu's, then the keyboard's without those the menu already ran.
    pub fn merge(&mut self, from_menu: Vec<Action>, keys: Vec<Action>, now: f64) -> Vec<Action> {
        self.recent.retain(|(_, t)| now - t < 0.25);
        let keys: Vec<Action> = keys.into_iter().filter(|a| !from_menu.contains(a) && !self.recent.iter().any(|(m, _)| m == a)).collect();
        self.recent.extend(from_menu.iter().map(|a| (a.clone(), now)));
        let mut all = from_menu;
        all.extend(keys);
        all
    }
}

/// Stops the window toolkit from installing its own stand-in menu on macOS.
pub fn event_loop_hook() -> Option<eframe::EventLoopBuilderHook> {
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        Some(Box::new(|builder| {
            builder.with_default_menu(false);
        }))
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Keeps the system menu bar in step with the app and returns the commands chosen from it.
pub fn sync(app: &mut GlideDeckApp, ctx: &egui::Context) -> Vec<Action> {
    #[cfg(all(target_os = "macos", not(test)))]
    {
        mac::sync(app, ctx)
    }
    #[cfg(not(all(target_os = "macos", not(test))))]
    {
        let _ = (app, ctx);
        Vec::new()
    }
}

#[cfg(all(target_os = "macos", not(test)))]
mod mac {
    use super::*;
    use crate::menus::{Item, KeyHint};
    use eframe::egui::{Key, KeyboardShortcut};
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
    use std::sync::mpsc::{channel, Receiver};

    type Entry = (Action, Option<KeyboardShortcut>);

    pub struct State {
        /// Kept alive: the menu bar shows it.
        _menu: Menu,
        /// What the menus looked like when this was built.
        key: String,
        table: Vec<Entry>,
        rx: Receiver<String>,
    }

    fn code(key: Key) -> Option<Code> {
        use Key::*;
        Some(match key {
            A => Code::KeyA,
            B => Code::KeyB,
            C => Code::KeyC,
            D => Code::KeyD,
            E => Code::KeyE,
            F => Code::KeyF,
            G => Code::KeyG,
            H => Code::KeyH,
            I => Code::KeyI,
            J => Code::KeyJ,
            K => Code::KeyK,
            L => Code::KeyL,
            M => Code::KeyM,
            N => Code::KeyN,
            O => Code::KeyO,
            P => Code::KeyP,
            Q => Code::KeyQ,
            R => Code::KeyR,
            S => Code::KeyS,
            T => Code::KeyT,
            U => Code::KeyU,
            V => Code::KeyV,
            W => Code::KeyW,
            X => Code::KeyX,
            Y => Code::KeyY,
            Z => Code::KeyZ,
            Num0 => Code::Digit0,
            Num1 => Code::Digit1,
            Num2 => Code::Digit2,
            Num3 => Code::Digit3,
            Num4 => Code::Digit4,
            Num5 => Code::Digit5,
            Num6 => Code::Digit6,
            Num7 => Code::Digit7,
            Num8 => Code::Digit8,
            Num9 => Code::Digit9,
            Comma => Code::Comma,
            Period => Code::Period,
            Minus => Code::Minus,
            Equals | Plus => Code::Equal,
            Slash | Questionmark => Code::Slash,
            OpenBracket => Code::BracketLeft,
            CloseBracket => Code::BracketRight,
            Enter => Code::Enter,
            Backspace => Code::Backspace,
            Delete => Code::Delete,
            Space => Code::Space,
            Tab => Code::Tab,
            ArrowUp => Code::ArrowUp,
            ArrowDown => Code::ArrowDown,
            ArrowLeft => Code::ArrowLeft,
            ArrowRight => Code::ArrowRight,
            F1 => Code::F1,
            F2 => Code::F2,
            F3 => Code::F3,
            F4 => Code::F4,
            F5 => Code::F5,
            F6 => Code::F6,
            F7 => Code::F7,
            F8 => Code::F8,
            F9 => Code::F9,
            F10 => Code::F10,
            F11 => Code::F11,
            F12 => Code::F12,
            _ => return None,
        })
    }

    fn accelerator(s: &KeyboardShortcut) -> Option<Accelerator> {
        let m = s.modifiers;
        let mut mods = Modifiers::empty();
        if m.command || m.mac_cmd {
            mods |= Modifiers::META;
        }
        if m.ctrl && !m.command {
            mods |= Modifiers::CONTROL;
        }
        if m.shift {
            mods |= Modifiers::SHIFT;
        }
        if m.alt {
            mods |= Modifiers::ALT;
        }
        Some(Accelerator::new(mods, code(s.logical_key)?))
    }

    fn command(table: &mut Vec<Entry>, label: &str, key: Option<KeyboardShortcut>, enabled: bool, action: Action) -> MenuItem {
        table.push((action, key));
        MenuItem::with_id((table.len() - 1).to_string(), label, enabled, key.as_ref().and_then(accelerator))
    }

    fn fill(menu: &Submenu, items: &[Item], table: &mut Vec<Entry>) -> muda::Result<()> {
        for item in items {
            match item {
                Item::Separator => menu.append(&PredefinedMenuItem::separator())?,
                Item::Submenu { label, items, .. } => {
                    let sub = Submenu::new(label, true);
                    fill(&sub, items, table)?;
                    menu.append(&sub)?;
                }
                Item::Command { label, key, enabled, checked, action, .. } => {
                    let key = match key {
                        Some(KeyHint::Shortcut(s)) => Some(*s),
                        // A plain letter stays a canvas key: as a menu shortcut it would be taken from every text field.
                        _ => None,
                    };
                    match checked {
                        Some(on) => {
                            table.push((action.clone(), key));
                            let id = (table.len() - 1).to_string();
                            menu.append(&CheckMenuItem::with_id(id, label, *enabled, *on, key.as_ref().and_then(accelerator)))?
                        }
                        None => menu.append(&command(table, label, key, *enabled, action.clone()))?,
                    }
                }
            }
        }
        Ok(())
    }

    fn build(model: &[crate::menus::Menu]) -> muda::Result<(Menu, Vec<Entry>)> {
        let root = Menu::new();
        let mut table = Vec::new();
        let sep = PredefinedMenuItem::separator;

        // The application menu: what a Mac keeps out of File and Help.
        let app_menu = Submenu::new("GlideDeck", true);
        let items: [&dyn IsMenuItem; 12] = [
            &command(&mut table, "About GlideDeck", None, true, Action::ShowAbout),
            &command(&mut table, "Check for Updates…", None, true, Action::CheckForUpdates),
            &sep(),
            &command(&mut table, "Settings…", Some(SC_PREFS), true, Action::ShowPreferences),
            &sep(),
            &PredefinedMenuItem::services(None),
            &sep(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &sep(),
            &command(&mut table, "Quit GlideDeck", Some(KeyboardShortcut::new(egui::Modifiers::COMMAND, Key::Q)), true, Action::Quit),
        ];
        app_menu.append_items(&items)?;
        root.append(&app_menu)?;

        let window = Submenu::new("Window", true);
        window.append_items(&[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::maximize(None), &sep(), &PredefinedMenuItem::fullscreen(None), &sep(), &PredefinedMenuItem::bring_all_to_front(None)])?;

        let mut help = None;
        for m in model {
            let sub = Submenu::new(m.title, true);
            fill(&sub, &m.items, &mut table)?;
            if m.title == "Help" {
                // Window sits just before Help.
                root.append(&window)?;
                help = Some(sub.clone());
            }
            root.append(&sub)?;
        }
        root.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        if let Some(help) = help {
            help.set_as_help_menu_for_nsapp();
        }
        Ok((root, table))
    }

    /// With `GLIDEDECK_MENU_SELFTEST` set, prints what the system's menu bar now holds.
    fn self_test() {
        use objc2::rc::Retained;
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;
        use objc2_foundation::NSString;
        let Some(class) = AnyClass::get(c"NSApplication") else { return };
        // SAFETY: standard AppKit getters, on the main thread, each result checked for nil.
        unsafe {
            let app: Option<Retained<AnyObject>> = msg_send![class, sharedApplication];
            let Some(app) = app else { return };
            let main: Option<Retained<AnyObject>> = msg_send![&*app, mainMenu];
            let Some(main) = main else {
                eprintln!("MENU SELFTEST: no main menu");
                return;
            };
            let n: isize = msg_send![&*main, numberOfItems];
            for i in 0..n {
                let item: Option<Retained<AnyObject>> = msg_send![&*main, itemAtIndex: i];
                let Some(item) = item else { continue };
                let sub: Option<Retained<AnyObject>> = msg_send![&*item, submenu];
                let Some(sub) = sub else { continue };
                let title: Retained<NSString> = msg_send![&*sub, title];
                let count: isize = msg_send![&*sub, numberOfItems];
                eprintln!("MENU SELFTEST: {title} ({count} items)");
                // The rows too: macOS adds its own to Edit (dictation, emoji), so the count alone says little.
                for j in 0..count {
                    let row: Option<Retained<AnyObject>> = msg_send![&*sub, itemAtIndex: j];
                    let Some(row) = row else { continue };
                    let name: Retained<NSString> = msg_send![&*row, title];
                    eprintln!("MENU SELFTEST:   {title} > {}", if name.is_empty() { "-".into() } else { name.to_string() });
                }
            }
        }
    }

    pub fn sync(app: &mut GlideDeckApp, ctx: &egui::Context) -> Vec<Action> {
        // What was chosen since the last frame, read against the menu that was showing.
        let mut chosen: Vec<Entry> = Vec::new();
        if let Some(state) = &app.native_menu.mac {
            while let Ok(id) = state.rx.try_recv() {
                if let Some(entry) = id.parse::<usize>().ok().and_then(|i| state.table.get(i)) {
                    chosen.push(entry.clone());
                }
            }
        }

        let model = crate::menus::menus(app, ctx, true);
        let key = format!("{model:?}");
        if app.native_menu.mac.as_ref().is_none_or(|s| s.key != key) {
            let rx = match app.native_menu.mac.take() {
                Some(old) => Some(old.rx),
                None => {
                    let (tx, rx) = channel::<String>();
                    let repaint = ctx.clone();
                    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
                        let _ = tx.send(e.id.0);
                        repaint.request_repaint();
                    }));
                    Some(rx)
                }
            };
            match (build(&model), rx) {
                (Ok((menu, table)), Some(rx)) => {
                    let first = app.native_menu.recent.is_empty() && std::env::var_os("GLIDEDECK_MENU_SELFTEST").is_some();
                    app.native_menu.mac = Some(State { _menu: menu, key, table, rx });
                    if first {
                        self_test();
                        eprintln!("SPELL SELFTEST: {}", crate::spell::self_test());
                    }
                }
                (Err(e), _) => log::warn!("the system menu bar could not be built: {e}"),
                _ => {}
            }
        }

        let typing = ctx.text_edit_focused() || app.text_edit.is_some() || app.palette.open;
        let mut out = Vec::new();
        let mut events = Vec::new();
        for (action, key) in chosen {
            match action {
                Action::Copy => events.push(egui::Event::Copy),
                Action::Cut => events.push(egui::Event::Cut),
                Action::Paste => {
                    // The key's release still reaches the window; this keeps it from pasting again.
                    app.paste_consumed = true;
                    let text = arboard::Clipboard::new().ok().and_then(|mut c| c.get_text().ok()).filter(|t| !t.is_empty());
                    match text {
                        Some(text) => events.push(egui::Event::Paste(text)),
                        None if !typing => out.push(Action::Paste),
                        None => {}
                    }
                }
                Action::PasteStyle => {
                    app.paste_consumed = true;
                    out.push(Action::PasteStyle);
                }
                // While typing, a shortcut means what the text field says it means.
                other => match key {
                    Some(s) if typing => events.push(egui::Event::Key { key: s.logical_key, physical_key: None, pressed: true, repeat: false, modifiers: s.modifiers }),
                    _ => out.push(other),
                },
            }
        }
        if !events.is_empty() {
            ctx.input_mut(|i| i.events.extend(events));
        }
        out
    }
}
