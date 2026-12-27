# Editor Typography and Menus Implementation Plan

**Goal:** Give the editor three real font weights, a five-step type scale, one menu row design and an Arrange menu.

**Architecture:** `theme.rs` owns the faces (one font file, three weight instances through `FontTweak::coords`), the
scale constants and the shared menu widgets. `menus.rs` describes the menus once for the window and the Mac menu
bar and draws them with those widgets; every other menu in the app calls the same widgets.

**Tech Stack:** Rust 2024, egui 0.36 (atoms, `FontTweak::coords`), Phosphor icons. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-27-editor-type-and-menus-design.md`

## Global constraints
- Weights 400 / 500 / 600 (on a Mac 400 / 510 / 590, the instances macOS itself uses); Mac optical size 17. Scale: `CAPTION` 11, `SMALL` 12, `BODY` 13, `TITLE` 15, `HEADING` 18.
- Menu rows: 28 high, menus 240 wide, hover corners 6, shortcut in `SMALL` and muted.
- Palettes, layout, command names and shortcuts do not change. No bundled font.
- The font file is read once and shared by the three weights (SF Pro is 7.8 MB).

## Review focus
- A machine without the variable font (older Windows, Linux without Inter): falls back to the static files, never panics.
- Hebrew, Arabic and CJK labels still show in every weight (fallback chains on all three families).
- Icons inside semibold and medium text still resolve.
- Long labels ("Web video (YouTube, Vimeo, Loom)…") and long recent-file names stay inside the menu.
- Disabled rows and rows that are ticked read clearly in both themes.

## Tasks
- [x] **1. Faces and scale** (`theme.rs`): `MEDIUM` family and `medium(size) -> FontId` beside `semibold`; `ui_faces() -> Faces`
  per OS; constants `CAPTION`, `SMALL`, `BODY`, `TITLE`, `HEADING`; text styles on the scale, `Button` in medium.
  Tests: regular, medium and semibold lay out the same word at increasing widths; every family resolves an icon and a Hebrew letter.
- [x] **2. Menu widgets** (`theme.rs`): `menu_frame(ui)`, `menu_row(ui, glyph, label, shortcut, enabled) -> Response`,
  `menu_check(ui, label, shortcut, on) -> Response`, `menu_submenu(ui, glyph, label, add)`, `menu_separator(ui)`.
  Used by `menus::show_items`, the top bar, the right-click menu and the panel menus.
- [x] **3. Menu layout** (`menus.rs`): Arrange menu, slimmer Edit, Shape submenu in Insert, Design check in View.
  Tests: the menu titles in order; every action of the old Edit menu is still in some menu; Edit has at most 16 rows.
  Update the group test, `README.md`, `RUNNING.md` and the "Copy a style first" hint where they name a menu path.
- [x] **4. Sizes** (all UI files): hand-written sizes 10 to 18 move to the scale constants.
- [x] **5. Check:** full test suite, clippy, screenshots in both themes with a menu open.
