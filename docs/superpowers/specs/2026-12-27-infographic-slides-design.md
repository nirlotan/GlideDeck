# Infographic slides from bullet points

Status: approved 2026-12-27 (eight sample styles and the feature list below), with one addition: the style
matches the presentation's design theme.

## Why
Slide layouts come with placeholder text and a fixed number of items, so people retype their points into them.
This turns a rough list into a finished, good-looking slide in seconds.

## What it does
- **Infographic from a list** (a tab of the New slide window, Insert menu, command search, Ctrl/Cmd+Shift+B): type or paste a list
  and see every style live, with your words and your theme. Click one to add the slide.
- **Reading the list:** any bullet or number marker; `Title: text`, `Title - text` or a tab splits a bullet;
  indented lines become its text; `# Heading`, or a first line that stands apart, becomes the slide title.
- **Eleven styles:** Metro line, Bloom, Sunrise, Skyline, Folders, Number wall, Poster, Bubbles, and three with an
  order but no hierarchy: Chapters, Chain, Switchback.
- **Turn into infographic:** from a selected text box with two or more lines, on this slide or on a new one.
- **Change infographic:** switch the style or edit the list later. Edits made on the slide are read back first.
- **Icons** are picked from the words, offline, never twice on a slide, and can be swapped like any icon.
- **AI assistants:** `add_infographic` and `restyle_infographic`, with the styles listed in `catalog`.

## Rules
- Colors come only from the theme's slots and fonts from its roles, so an infographic matches the deck and follows a
  theme change. Labels on a colored shape stay readable after the change.
- Ordinary elements only: editing, animation and every export work unchanged. No file format change.
- 2 to 8 bullets, with a range per style. A style that can't hold the list is dimmed and says why.
- Text shrinks to fit, down to a readable minimum; it is never cut.
- Number wall shows a number only if it is in the bullet; other bullets show a large icon.
- Right-to-left lists are mirrored.

## Design refinement (2026-12-27, later)
- Infographics and the 20 slide layouts share one design: the same margins, headings top left, large sans figures,
  hairlines and space instead of boxes, one accent for what matters most, neutral washes elsewhere.
- Every bullet on an infographic is set in the same size, except in Bubbles, where size is the point.
- One **New slide** window with two tabs, Layouts and Infographic from a list, plus the two ways to add an empty slide.
  The tool rail, the path strip and the Insert menu all open it.

## Not included
Hand-tuned icon words for languages other than English (they get neutral icons), automatic animation, new themes.

## Approaches considered
1. **Ordinary elements recognised by name (chosen).** Names such as `Bullet 2 title` and `Bloom: petal` say what a part
   is. Survives duplicating, copying and saving, and older versions open the file.
2. A record in the document, as tables and charts have. Breaks when a slide is duplicated and needs one group, which
   makes swapping one icon awkward.
3. A drawn picture. Simplest to lay out, but not editable, themed or animated.
