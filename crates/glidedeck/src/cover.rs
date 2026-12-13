//! The show's windows covering a whole display, on macOS.
//!
//! macOS's own fullscreen moves a window into a Space of its own, animating
//! there and back. That is the wrong tool for a show. A window created
//! fullscreen lands on the display with the focus, whatever position it was
//! given (so the audience view covered the presenter view and the projector
//! stayed empty), and a window closed while in its Space leaves the display
//! stranded there: no Dock, and the green button opens yet another Space.
//!
//! So on macOS the show's windows cover their display directly, borderless
//! and the size of the screen, with the menu bar and Dock out of the way, and
//! go back exactly as they were when the cover is dropped. No Space is
//! created, so there is nothing to get stuck in. On Windows and Linux egui's
//! borderless fullscreen already works like this, and the show uses it.

use crate::displays::Display;

/// A window covering a display. Dropping it puts the window back.
pub struct Cover {
    #[cfg(all(target_os = "macos", not(test)))]
    _covered: mac::Covered,
}

impl Cover {
    /// Covers the display of the main (editor) window, hiding the menu bar
    /// and Dock while GlideDeck is the active app. None when the window
    /// can't be reached (in tests) or is already in macOS fullscreen.
    #[allow(unused_variables)]
    pub fn main_window(frame: &eframe::Frame) -> Option<Cover> {
        #[cfg(all(target_os = "macos", not(test)))]
        {
            let window = mac::window_of(frame)?;
            return mac::cover(window, None, true).map(|c| Cover { _covered: c });
        }
        #[allow(unreachable_code)]
        None
    }

    /// Covers `display` (or, with None, the display it is on) with the
    /// window titled `title`, above the menu bar and Dock.
    #[allow(unused_variables)]
    pub fn window_titled(title: &str, display: Option<Display>) -> Option<Cover> {
        #[cfg(all(target_os = "macos", not(test)))]
        {
            let window = mac::window_titled(title)?;
            return mac::cover(window, display.map(|d| mac::screen_rect(&d)), false).map(|c| Cover { _covered: c });
        }
        #[allow(unreachable_code)]
        None
    }

    /// Moves the covering window onto another display.
    #[allow(unused_variables)]
    pub fn move_to(&self, display: Display) {
        #[cfg(all(target_os = "macos", not(test)))]
        self._covered.move_to(mac::screen_rect(&display));
    }
}

/// Moves the main (presenter console) window onto `display`, centered in the
/// part the menu bar and Dock leave free and shrunk to fit it. False when
/// the window can't be reached or is in macOS fullscreen.
#[allow(unused_variables)]
pub fn move_main_window(frame: &eframe::Frame, display: Display) -> bool {
    #[cfg(all(target_os = "macos", not(test)))]
    if let Some(window) = mac::window_of(frame) {
        return mac::center_on(&window, &display);
    }
    false
}

#[cfg(all(target_os = "macos", not(test)))]
mod mac {
    use super::Display;
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

    /// `NSWindowStyleMaskBorderless`.
    const BORDERLESS: usize = 0;
    /// `NSWindowStyleMaskFullScreen`: the window is in macOS fullscreen.
    const FULL_SCREEN: usize = 1 << 14;
    /// Above the menu bar (24) and its status items (25), below pop-up menus.
    const ABOVE_MENU_BAR: isize = 26;
    /// `NSApplicationPresentationHideDock | NSApplicationPresentationHideMenuBar`.
    const HIDE_DOCK_AND_MENU_BAR: usize = (1 << 1) | (1 << 3);

    /// What a covered window looked like, to put it back.
    pub struct Covered {
        window: Retained<AnyObject>,
        frame: NSRect,
        style: usize,
        level: isize,
        /// The app's presentation options before, when they were changed.
        options: Option<usize>,
    }

    fn app() -> Option<Retained<AnyObject>> {
        let class = AnyClass::get(c"NSApplication")?;
        // SAFETY: the shared application, on the main thread (eframe runs the UI there).
        unsafe { msg_send![class, sharedApplication] }
    }

    /// The NSWindow of eframe's main window.
    pub fn window_of(frame: &eframe::Frame) -> Option<Retained<AnyObject>> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let RawWindowHandle::AppKit(handle) = frame.window_handle().ok()?.as_raw() else { return None };
        // SAFETY: AppKit handles carry the window's live NSView.
        let view = unsafe { handle.ns_view.cast::<AnyObject>().as_ref() };
        // SAFETY: -[NSView window], nil-checked.
        unsafe { msg_send![view, window] }
    }

    /// The app's window with this title.
    pub fn window_titled(title: &str) -> Option<Retained<AnyObject>> {
        let app = app()?;
        // SAFETY: standard AppKit getters on the main thread, each result nil-checked.
        unsafe {
            let windows: Option<Retained<AnyObject>> = msg_send![&*app, windows];
            let windows = windows?;
            let count: usize = msg_send![&*windows, count];
            (0..count).find_map(|i| {
                let window: Option<Retained<AnyObject>> = msg_send![&*windows, objectAtIndex: i];
                let window = window?;
                let name: Option<Retained<NSString>> = msg_send![&*window, title];
                name.is_some_and(|n| n.to_string() == title).then_some(window)
            })
        }
    }

    /// A display's rectangle in AppKit's screen coordinates (origin at the
    /// bottom-left of the main display, y up). [`Display`] uses Core
    /// Graphics' (origin at the main display's top-left, y down).
    pub fn screen_rect(d: &Display) -> NSRect {
        let main_height = crate::displays::list().iter().find(|m| m.primary).map_or(d.y + d.height, |m| m.height);
        NSRect::new(NSPoint::new(d.x, main_height - d.y - d.height), NSSize::new(d.width, d.height))
    }

    /// The part of the screen at `rect` that the menu bar and Dock leave
    /// free (`rect` itself when no screen is there).
    fn visible_frame(rect: NSRect) -> NSRect {
        let Some(class) = AnyClass::get(c"NSScreen") else { return rect };
        // SAFETY: NSScreen class and instance getters on the main thread, nil-checked.
        unsafe {
            let screens: Option<Retained<AnyObject>> = msg_send![class, screens];
            let Some(screens) = screens else { return rect };
            let count: usize = msg_send![&*screens, count];
            for i in 0..count {
                let screen: Option<Retained<AnyObject>> = msg_send![&*screens, objectAtIndex: i];
                let Some(screen) = screen else { continue };
                let frame: NSRect = msg_send![&*screen, frame];
                if (frame.origin.x - rect.origin.x).abs() < 1.0 && (frame.origin.y - rect.origin.y).abs() < 1.0 {
                    return msg_send![&*screen, visibleFrame];
                }
            }
        }
        rect
    }

    /// Centers `window` on `d`, shrinking it to fit the free area.
    pub fn center_on(window: &AnyObject, d: &Display) -> bool {
        let area = visible_frame(screen_rect(d));
        // SAFETY: NSWindow getters and -setFrame:display: on the main thread.
        unsafe {
            let style: usize = msg_send![window, styleMask];
            if style & FULL_SCREEN != 0 {
                return false;
            }
            let frame: NSRect = msg_send![window, frame];
            let size = NSSize::new(frame.size.width.min(area.size.width), frame.size.height.min(area.size.height));
            let origin = NSPoint::new(area.origin.x + (area.size.width - size.width) / 2.0, area.origin.y + (area.size.height - size.height) / 2.0);
            let _: () = msg_send![window, setFrame: NSRect::new(origin, size), display: true];
        }
        true
    }

    /// Makes `window` cover `rect` (or the screen it is on). With
    /// `hide_menu_bar` the menu bar and Dock hide while the app is active
    /// (the window is on their display); otherwise the window sits above them.
    pub fn cover(window: Retained<AnyObject>, rect: Option<NSRect>, hide_menu_bar: bool) -> Option<Covered> {
        // SAFETY: NSWindow and NSApplication messages with their documented
        // argument types, on the main thread.
        unsafe {
            let style: usize = msg_send![&*window, styleMask];
            if style & FULL_SCREEN != 0 {
                return None;
            }
            let rect = match rect {
                Some(r) => r,
                None => {
                    let screen: Option<Retained<AnyObject>> = msg_send![&*window, screen];
                    msg_send![&*screen?, frame]
                }
            };
            let frame: NSRect = msg_send![&*window, frame];
            let level: isize = msg_send![&*window, level];
            let mut options = None;
            if hide_menu_bar && let Some(app) = app() {
                let before: usize = msg_send![&*app, presentationOptions];
                let _: () = msg_send![&*app, setPresentationOptions: HIDE_DOCK_AND_MENU_BAR];
                options = Some(before);
            }
            let _: () = msg_send![&*window, setStyleMask: BORDERLESS];
            if !hide_menu_bar {
                let _: () = msg_send![&*window, setLevel: ABOVE_MENU_BAR];
            }
            let _: () = msg_send![&*window, setFrame: rect, display: true];
            let _: () = msg_send![&*window, orderFront: std::ptr::null::<AnyObject>()];
            Some(Covered { window, frame, style, level, options })
        }
    }

    impl Covered {
        pub fn move_to(&self, rect: NSRect) {
            // SAFETY: -[NSWindow setFrame:display:] on the main thread.
            unsafe {
                let _: () = msg_send![&*self.window, setFrame: rect, display: true];
            }
        }
    }

    impl Drop for Covered {
        fn drop(&mut self) {
            // SAFETY: as in `cover`; the window is retained, so it is still
            // valid even if its viewport has already been closed.
            unsafe {
                let _: () = msg_send![&*self.window, setStyleMask: self.style];
                let _: () = msg_send![&*self.window, setLevel: self.level];
                let _: () = msg_send![&*self.window, setFrame: self.frame, display: true];
                if let (Some(before), Some(app)) = (self.options, app()) {
                    let _: () = msg_send![&*app, setPresentationOptions: before];
                }
            }
        }
    }
}
