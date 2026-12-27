# Editor typography and menus

Status: approved 2026-12-27 (system typeface with true weights, the type scale, redrawn menu rows, an Arrange menu).

## Why
The editor should feel as designed as the decks it makes. Today the "semibold" face loads the same file as the
regular one on a Mac, so nothing is bold; about 25 hand-written text sizes blur the hierarchy; menu rows are one
plain string; and Edit holds 25 commands.

## What changes
- **Weights:** the system typeface (SF Pro, Segoe UI Variable, Inter on Linux) in three real weights: regular 400,
  medium 500, semibold 600 (on a Mac 510 and 590, the instances macOS itself uses). On a Mac the text optical
  size (17) is used, which is drawn for small sizes.
- **Scale:** five sizes, named in `theme.rs`: caption 11, small 12, body 13, title 15, heading 18. Hand-written
  sizes move to the nearest step. Larger display sizes (22 and up) and icon sizes drawn by hand stay.
- **Roles:** menu titles, buttons and tabs are medium; headings, captions and primary buttons are semibold.
- **Menu rows:** one row design for the top-bar menus, Export, Present, right-click menus and the small menus in
  the panels: a muted icon column, the label, a small muted shortcut on the right, a tick for options that are on,
  a caret for submenus, an inset hairline between groups. 28-point rows, one width (240), 6-point hover corners.
- **Menu layout:** File, Edit, Insert, Arrange, View, (Present on a Mac), Help.
  - Edit: undo and redo; clipboard, duplicate, delete, select all; copy and paste style; find, spelling, link;
    preferences (not on a Mac).
  - Arrange (new): Group, Ungroup; Bring to front, Send to back; Align and distribute; Arrange slides.
  - View gains Design check, shown as an option that is on or off.
  - Insert keeps its groups; Rectangle, Ellipse, Line and Arrow move into a Shape submenu.
  - The Mac menu bar gets the same structure, since both are built from one description.

## Rules
- Layout and both palettes (navy and aqua, white and cobalt) stay as chosen in the 0.2.0 revamp.
- No bundled font and no new dependency; nothing is downloaded.
- Every command stays reachable under the same name; shortcuts do not change.
- Screen readers and tests still find a menu row by its label.

## Approaches considered
1. **System typeface with true weights (chosen).** Matches the native Mac menu bar, adds nothing to the download.
2. Bundle Inter (as on the website) or Geist (as in the revamp mockup). Identical on every OS, but adds a few
   hundred KB and sits next to native SF menus on a Mac.
3. Keep the fonts and only restyle the menus. Leaves the missing bold, the most visible flaw.

## Not included
New colors, a new window layout, changes to slide themes or deck fonts, the website.
