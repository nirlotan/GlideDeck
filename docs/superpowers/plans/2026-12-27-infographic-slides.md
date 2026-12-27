# Infographic Slides Implementation Plan

**Goal:** Turn a bullet list into one of eight themed infographic slides, with a live gallery, conversion, restyling and AI tools.

**Architecture:** `glide-core` parses lists and keeps theme changes readable. `glidedeck/infographic.rs` lays out styles as
ordinary elements measured with the real text engine, and reads them back by name. `infographic_ui.rs` is the window.

**Tech Stack:** Rust 2024, egui, cosmic-text (existing `TextEngine`), Phosphor icons. No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-27-infographic-slides-design.md`

## Global constraints
- Theme slots and roles only; no fixed colors except `ink_on(slot)`.
- Element names are the contract: `Heading`, `Bullet N title|text|icon|number`, `<Style>: <part>`.
- Smallest text: titles 22, body 18 (1600 x 900 slide units).

## Review focus
- A list pasted from Word, Markdown or a spreadsheet (markers, `**bold**`, tabs) reads cleanly.
- Very long words or sentences: dimmed with a reason, never overflowing the slide.
- Switching theme after inserting: labels on colored shapes stay readable.
- Restyling keeps edited text, swapped icons, animations and the user's own extra objects.
- Hebrew lists mirror and stay inside the slide.

## Tasks
- [x] **1. Lists** (`glide-core/src/outline.rs`): `parse(&str) -> Outline`, `Outline::to_text`, `key_number(&Bullet) -> Option<String>`.
  Tests: markers, separators, heading rules, indented text, URLs not split, round trip, numbers (`24h`, `$3.5M`, years last).
- [x] **2. Theme changes** (`glide-core/src/theme.rs`): labels in `ink_on(fill)` follow their shape; accent-colored role text keeps its accent.
  Tests: every built-in theme to every other keeps labels at 3:1 or better.
- [x] **3. Icons** (`glidedeck/src/icon_match.rs`): `pick(&[Bullet]) -> Vec<String>`. Tests: every icon exists; no repeats; the approved sample's icons.
- [x] **4. Styles** (`glidedeck/src/infographic.rs`): `InfographicStyle`, `build(style, &Outline, &Theme, &mut TextEngine) -> Result<Vec<Element>, Misfit>`,
  `place`, `read`, `restyle`. Tests: all styles x themes x counts stay in the slide, pass the design check, round-trip through `read`.
- [x] **5. Window** (`glidedeck/src/infographic_ui.rs`) plus menu, shortcut, inspector, context menu, Layouts window. UI tests for insert, convert, restyle.
- [x] **6. AI tools** (`mcp.rs`) and docs (`README.md`, `docs/AI.md`, `skills/glidedeck/SKILL.md`). Tests: add, restyle, bad style.
- [x] **7. Check:** full test suite, clippy, screenshots of the window and all styles.
