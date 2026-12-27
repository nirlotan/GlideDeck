# Running GlideDeck on Windows and macOS

GlideDeck is a pure-Rust desktop app. It needs no runtime, browser engine, account or
network connection: once it's built, it runs fully offline. The only network access
ever involved is Cargo downloading crate sources during the **first build**.

---

## 1. Prerequisites

| | Windows 10/11 (x64 or ARM64) | macOS 12 Monterey or newer (Apple Silicon or Intel) |
|---|---|---|
| Rust toolchain | [rustup](https://rustup.rs) → `rustup-init.exe`, accept defaults (stable, MSVC host) | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| C/C++ linker | **Visual Studio 2022 Build Tools** with the *Desktop development with C++* workload (rustup offers to install it) | **Xcode Command Line Tools**: `xcode-select --install` |
| GPU API | DirectX 12 (default) or Vulkan; any GPU from the last ~10 years | Metal (built in) |
| Minimum Rust | 1.88 or newer (`rustup update stable`) | same |

Check your setup:

```bash
rustc --version
```

```bash
cargo --version
```

**Optional: FFmpeg for video.** GlideDeck plays embedded videos with a locally installed
FFmpeg (it is run as a subprocess, so nothing is linked at build time). Everything else
works without it.

```bash
winget install Gyan.FFmpeg
```

```bash
brew install ffmpeg
```

GlideDeck looks for `ffmpeg`/`ffprobe` next to its own executable, then on `PATH` (and in
Homebrew's folders on macOS). Set `GLIDEDECK_FFMPEG` and `GLIDEDECK_FFPROBE` to point
somewhere else.

---

## 2. Build and launch the editor

From the repository root (the folder containing this file):

```bash
cargo run --release -p glidedeck
```

The first build compiles about 300 crates and takes a few minutes; later builds are
incremental. With no arguments, the app opens the built-in welcome canvas.

Open a specific document:

```bash
cargo run --release -p glidedeck -- examples/demo.glide.json
```

The compiled binary is written to:

- Windows: `target\release\glidedeck.exe`
- macOS: `target/release/glidedeck`

You can copy it anywhere and run it directly. It has no external file dependencies.
On Windows the release build is a GUI-subsystem app (no console window when it's
double-clicked); CLI subcommands still print to the terminal that launched them.

### macOS notes

- **Gatekeeper:** a binary you build yourself isn't quarantined, so it runs directly.
  If you copy a build to another Mac and macOS blocks it, right-click it, choose
  **Open**, then confirm. You can also clear the flag:
  `xattr -d com.apple.quarantine ./glidedeck`.
- **Trackpads:** pinch to zoom works out of the box. Two-finger scrolling zooms by
  default, matching a mouse wheel. To make two-finger scroll pan instead, turn on
  **Trackpad mode** in **GlideDeck → Settings…** or the View menu (⌘-scroll then zooms).
- **The menus are in the menu bar** at the top of the screen, as in every Mac app. About,
  Settings…, Check for Updates… and Quit are in the **GlideDeck** menu.
- Shortcuts use **⌘** wherever this guide says Ctrl.

### Windows notes

- If the window opens blank or the app reports *"wgpu unavailable"*, update your GPU
  driver. To force a specific backend, set `WGPU_BACKEND=vulkan` or `WGPU_BACKEND=dx12`
  before launching (PowerShell: `$env:WGPU_BACKEND="vulkan"`).
- Per-monitor high-DPI scaling is handled automatically.

---

## 3. Using the editor

The window has a **top bar**, a **tool rail** on the left, the canvas in the middle, a
**side panel** on the right and the **path strip** along the bottom.

- **Top bar:** the menus (File · Edit · Insert · View · Help; on a Mac they are in the system
  menu bar instead), the deck name with the AutoSave state next to it, the command search,
  Undo and Redo, the **Export** menu and the **Present** button. The caret next to Present offers From the start, From
  this slide and Presenter view.
- **Command search** (Ctrl/⌘+K, or click **Search or run a command**): type a few letters,
  then pick a command or a slide.
- **Tool rail:** labelled buttons in four groups: Select and Hand · Slide · Text,
  Box, Ellipse, Line, Arrow and Icons · Picture and Video. Templates are under
  **File → New from template…**.
- **Side panel**, with three tabs. **Slide** is the current stop on the path: its camera
  move, its animation list and its speaker notes. **Design** shows the properties of the
  selection, or the deck's title, theme, fonts and canvas background when nothing is
  selected. **Animate** adds and edits animations.
- **Path strip:** every stop as a thumbnail, with the camera move and its duration between
  stops, and **New slide** and **Arrange** at its left end.

The zoom control floats at the bottom right of the canvas, and short messages appear at the
bottom centre. The app follows your system's light/dark setting; **View → Appearance** and
Preferences switch it. **Help → About GlideDeck** (on a Mac, **GlideDeck → About GlideDeck**)
shows the version, a link to GitHub and **Check for updates**.

**Preferences** (Edit → Preferences… or Ctrl+`,`; on a Mac, GlideDeck → Settings… or ⌘+`,`) holds
AutoSave, Trackpad mode and the light/dark setting. They are remembered between runs.
**Help → Take the tour** replays the six-step tour shown on first run.

### Speaker notes

**Speaker notes** in the **Slide** tab of the side panel holds the notes for the current
slide (the one selected in the path strip). Only the presenter sees them, in presenter
view. They support `# headings`, `- bullets`, `1. numbers` and `**bold**`. Notes imported
from PowerPoint appear here too.

### Updates

**Help → Check for updates** (on a Mac, **GlideDeck → Check for Updates…**) asks GitHub for the latest release. If there is a newer version,
**Update to …** downloads it, checks it, and gets it ready; **Restart GlideDeck** then closes
the app (asking about unsaved work first), installs the new version and opens it again.

- **On macOS** the new app is checked against Apple's signature, the developer team that signed
  the copy you are running, and the release's SHA-256. It takes the place of the old app, which
  moves to the Trash.
- **On Windows** the `.msi` is checked against the release's SHA-256, and against the publisher
  that signed the copy you are running once releases are code-signed. Windows Installer shows a
  progress bar and asks once for permission, because GlideDeck is installed for all users.

**Download the installer** saves the `.dmg` or `.msi` to your Downloads folder instead, to run
yourself. That is also what happens when GlideDeck can't replace itself, for example when it
runs straight from the disk image. GlideDeck makes no other network requests.

### Slides are frames

- **Slide** on the tool rail, **New slide** on the path strip or Insert → New slide…
  (Ctrl/⌘+Shift+L) opens the **New slide** window. It has two tabs, **Layouts** and
  **Infographic from a list**, and two ways to add an empty slide:
  - **Draw it** (`F`): drag on the canvas to draw a 16:9 slide frame (hold Alt, or Option on a
    Mac, for any aspect ratio). Click instead of dragging to get a default-sized frame.
  - **From this view** (Ctrl/⌘+Shift+F) frames exactly what you're looking at.
- Each new frame is added to the presentation path and appears as a slide thumbnail.
  Drag thumbnails to reorder them; right-click for Present from here, Duplicate, Move
  earlier, Move later or Remove from path. Click a thumbnail to fly there; PageUp/PageDown step through slides.
- Frames are **invisible** by default. In the editor they only show a dashed outline and a
  name tag when you hover over or select them, and they never appear in the show or the
  export. Set *Design tab → Frame → Border* or *Filled* to make one visible.
- Moving a frame moves everything inside it, so a frame works as a logical group.
  Select several objects and choose **Frame them** to wrap them in a new slide.
- **Camera move** in the **Slide** tab sets how the camera enters each slide:
  **Smooth zoom** (a cinematic zoom-out-and-dive arc), **Direct**, **Swoop** (a sideways
  arc with a gentle roll), **Spin** (a barrel roll), **Punch** (overshoots the zoom, then
  settles), **Fade** (dips through the background color) or **Cut**, plus the duration and
  easing. **Use for every slide** applies it to the whole path.
- **Depth (parallax)**: Design tab → Layout → Depth. In the show, objects with a depth above 0
  are far away and drift slower than the slides as the camera travels; below 0 they are near
  and move faster. The effect fades out when the camera zooms out to an overview.

### Animating objects on a slide

The **Animate** tab of the side panel adds in-slide animations ("builds") to the selected objects:

| Kind | Effects |
|---|---|
| **Appear**: hidden until it plays | Fade · Rise · Focus · Zoom · Pop · Drop · Fly in · Spin · Typewriter · Word by word · Count up |
| **Emphasis**: draws attention | Pulse · Wiggle · Glow · Spotlight (dims the rest) · Highlight (a marker sweeps behind) · Underline · Color pop |
| **Disappear**: hidden once played | Fade out · Sink · Zoom out · Fly out · Shrink |

- **Start** sets how new animations begin: *On click*, *With previous* (together with the
  one before) or *After previous* (when it ends). With several objects selected, *One by
  one* gives each its own turn and *All together* plays them at once.
- **Auto-animate** builds an entrance cascade for the current slide in reading order:
  titles focus, text rises, short numbers count up, icons pop and pictures zoom. It plays
  as soon as the camera arrives. **Auto-animate every slide** does every slide.
- An object animates on the slide that shows it (the smallest one, so an overview doesn't
  take it). On the canvas, numbered badges show each object's click (green appear, amber
  emphasis, red disappear); **Preview** plays the slide's animations on the canvas.
- With an object selected, the **Animate** tab lists its animations and edits each one:
  effect, start, duration, delay and the direction for Fly in/out. Below them, the slide's
  animation list shows them in order, with ↑ ↓ to reorder and ✕ to remove. The **Slide**
  tab shows the same list.
- The path strip shows ☆ and the number of animated objects on each slide.

In the show, → / click plays the next animation before moving on (a second press finishes
a running one at once); ← takes back the last one, then goes to the previous slide, which
shows fully built. The presenter console counts the animations still to go. Number effects
keep the format (`$12,400`, `87.5%`). Exports (PowerPoint, PDF and renders) show every object,
as the editor does.

### Design tools

- **Templates** (File → New from template…): 18 complete zooming
  stories, each with a theme, frames and a path. The previews are live renders.
  - **Business**:
    - *Pitch deck*: a grid of slides with an overview.
    - *Roadmap*: quarters × teams.
    - *Showcase*: a bento grid of slides.
    - *Branches*: a tree from one idea down to details.
  - **Storytelling**:
    - *Journey*: rotated frames along a winding road.
    - *Summit*: camps up a mountain to the peak.
    - *Spiral*: slides that grow along a spiral while the camera turns.
    - *Deep dive*: each slide hides the next inside a porthole.
  - **Ideas & maps**:
    - *Big picture*: a central idea with four branches.
    - *Hive*: a honeycomb.
    - *Orbit*: planets around a sun.
    - *Mood board*: tilted polaroids around a title.
  - **Teaching**:
    - *Lecture*: an agenda with nested detail.
    - *Chapters*: a bookshelf whose spines open into chapters.
    - *Workshop*: sticky-note clusters.
    - *Cycle*: six stages on a wheel.
  - Or start from a **blank canvas**.
- **Themes** (the Design tab of the side panel, with nothing selected): twelve curated
  colour and font pairings, some with gradient backgrounds. Two are the house style:
  **Darkroom** (flat graphite, bone-white type, one signal yellow) and **Daylight** (cool
  white with a cobalt accent). New presentations (File → New, the blank template, and decks
  made through the MCP server with no theme given) start in Darkroom. Switching theme restyles text by its role, and any colour taken from the
  previous theme moves to the matching colour in the new one. Colours you picked by hand
  are left alone. Theme colours also appear as one-click swatches next to every colour
  picker.
- **Slide layouts** (the **Layouts** tab of the New slide window, Ctrl/⌘+Shift+L): 20 layouts in four groups.
  - **Basics**: Title, Section, Quote, Big number, Image + text, Agenda.
  - **Grids**: Three points, Comparison, Quadrants, Bento grid, Dashboard, Team.
  - **Diagrams**: Hub & spokes, Cycle, Venn, Pyramid.
  - **Flows**: Timeline, Process, Staircase, Winding road.

  Each one is added as a new frame next to the current slide, styled by the theme, and
  added to the path.
- **Infographics from a list** (the **Infographic from a list** tab of the New slide window,
  Ctrl/⌘+Shift+B): type or paste 2 to 8 points, one per line, and click a style to add the slide.
  `Title: text` gives a point a title and a sentence, and a first line above the bullets is the
  heading. A style that can't hold the list is dimmed and says why.
  - **Steps and growth**: Metro line, Skyline.
  - **Parts and topics**: Bloom, Sunrise, Folders.
  - **Figures, words and priorities**: Number wall, Poster, Bubbles.
  - **In order, all equal**: Chapters, Chain, Switchback.

  Icons are picked from your words; click one in the window to change it. With an infographic
  selected, **Change infographic…** in the Design tab switches the style or edits the list. With a
  text box of two or more lines selected, **Turn into infographic…** converts it.
- **Icons** (Icons on the tool rail, or Insert → Icon…, Ctrl/⌘+Shift+K): about 1,500 Phosphor icons in Light, Regular,
  Bold and Fill weights, with search and categories. Icons are true vectors: crisp at any
  zoom, recolourable, and exported to PowerPoint as editable vector shapes.
- **Text styles**: Insert → Title / Heading / Body, or select text and pick a role in
  Design tab → Text (Title, Heading, Subtitle, Body, Caption, Quote). Styled text follows theme changes.
- **Smart guides**: while dragging, edges and centres snap to nearby objects and red guide
  lines appear. Hold Alt to move freely. **Align & distribute** is in Design tab → Arrange (or Arrange → Align and distribute); with a
  single object selected, it aligns to the frame that contains it.
- **Effects** (Design tab → Effects, with the object selected): soft, lifted or crisp drop shadows,
  two-colour gradient fills, and rounded or circular masks for images.
- **Design check** (Design tab → Review, with nothing selected, or View → Design check): flags low-contrast text (WCAG), text too small to
  read on its slide, empty slides, missing or low-resolution images, and too many fonts.
  Each issue has a *Show* button, and most have a one-click *Fix* (or *Fix all*).

### Presenting

**Present** (F5 from the start, Shift+F5 from the current slide; on a Mac ⇧⌘Return and ⌘Return, and F5 works too) goes fullscreen.
On a Mac the show covers the screen without opening a macOS Space of its own, so ending it
(Esc) returns you to the editor on the same desktop, with the Dock and menu bar back.
→ / Space / PageDown / click advance; ← / PageUp / right-click go back; Home / End jump;
**B** or **W** blacks or whites out the screen; Esc ends the show. The mouse wheel still
zooms freely, and the next step returns to the path.

**Presenter view.** With a second display connected (a projector or TV), F5 shows the
audience view fullscreen on that display. Your screen becomes the presenter console:

- the live current slide, exactly as the audience sees it (click it to advance,
  right-click to go back);
- the next slide;
- the slide's **speaker notes**, with A−/A+ to resize them. Notes support `# headings`,
  `- bullets`, `1. numbers` and `**bold**`;
- an elapsed **timer** (pause and reset) and the clock;
- Previous / Next, Black / White screen, **Swap displays** (if the show landed on the
  wrong screen: the show and the console trade places) and End show.

Keys and clickers work in either window. **Alt+F5**, or **⌥Return** on a Mac (the caret next to Present → Presenter view), opens
presenter view on a single display too, for rehearsing: the console runs the show in its
NOW pane (click it to advance). **Open audience window** adds a slides-only window you can
drag to a projector or share in a video call, and then make fullscreen. Write the notes in
the Slide tab of the side panel, under Speaker notes. To open a file straight into the show:

```bash
glidedeck present talk.glide.json --presenter-view
```

### Editing text in place

Double-click a text box (or select it and press **Enter** / **F2**) to edit it directly on
the canvas. Editing uses the same text engine that draws it, so Hebrew, Arabic and mixed
right-to-left / left-to-right text, selection (Shift+arrows, drag, double-click a word,
triple-click a paragraph), clipboard and IME input all behave as in a word processor, at
any zoom or rotation. The keys are your system's own: on a Mac ⌥+arrows move by word,
⌘+arrows to the start or end of the line or text, ⌥⌫ / ⌘⌫ delete a word or to the line
start, and Ctrl+A / E / K work as in other Mac apps; on Windows and Linux Ctrl+arrows move
by word and Ctrl+Backspace / Delete delete one. With text selected, ← or → goes to its
start or end, and ↑ / ↓ keep the column. **Esc** or clicking outside finishes; an emptied text
box is removed. The multi-line field in Design tab → Text also edits text. It shows Hebrew and
Arabic in reading order, right-aligned, with ←/→ moving across the screen, as do the
speaker notes and presenter view. Arabic letters there aren't joined, so the canvas is
the better place to write Arabic.

**Formatting words and phrases:** while editing, select text and use the floating format
bar above the text box, or the shortcuts below. With nothing selected, the formatting
applies to what you type next.

| Format | Shortcut |
|---|---|
| Bold / italic / underline | Ctrl/⌘ + `B` / `I` / `U` |
| Strikethrough | Ctrl/⌘ + Shift + `X` |
| Larger / smaller | Ctrl/⌘ + `]` / `[` |
| Clear formatting | Ctrl/⌘ + `\` |

The bar also has the theme's colours. When a text box is selected but not being edited,
the same commands (and the Design tab → Format buttons) format the whole box. Formatting
is exported to PowerPoint as real formatted text.

**Fonts:** the Font control in Design tab → Text (and Design tab → Fonts, with nothing
selected, for the theme's heading and body fonts) lists the theme's fonts, the fonts already used in the presentation and every
font installed on this computer, each previewed in its own face, with a search box. **Add
font file…** copies a `.ttf`, `.otf`, `.ttc` or `.otc` into `assets/` and lists it in the
document's `fonts`, so the presentation renders the same on a computer without that font.

**Bullets and numbering:** select a text box, then use the list buttons in Design tab →
Text. Each paragraph gets a marker with a proper hanging indent,
placed on the right for right-to-left paragraphs. Lists export to PowerPoint as real
bullets.

### Resizing and rotating

Select a single object to show its handles. Drag a **corner** to resize it uniformly from
the opposite corner, so images, icons and SVGs never distort. Text boxes also have
**side handles**: drag them to change the wrap width, and the text reflows onto more or
fewer lines without changing size. Rectangles, ellipses and frames have a handle on each
side to stretch just their width or height. Drag the **round knob**
above the object to rotate it; hold **Shift** to snap to 15°. Exact values are always
editable in Design tab → Layout.

### Images, SVG, video, paste and drag & drop

- **Picture** on the tool rail (Ctrl/⌘+Shift+I), or **Insert → Picture or SVG…**. You can also drag image or SVG
  files onto the window, or paste with Ctrl/⌘+V: screenshots, images copied from a
  browser or another app, files copied in Explorer/Finder, plain text (which becomes a
  text box), and GlideDeck objects copied with Ctrl/⌘+C.
- **From PowerPoint (Windows):** shapes copied in PowerPoint, Word or Excel paste as
  editable elements, keeping their arrangement:
  - text boxes, with font, size, bold, italic, colour, alignment and bullets;
  - rectangles, rounded rectangles and ellipses, with fill and outline;
  - pictures;
  - grouped shapes.

  Other shape types keep their text but lose the outline. If Office's shape data isn't
  available, which is always the case on macOS, the picture Office puts on the clipboard
  is pasted instead.
- **Ctrl/⌘+Shift+V** pastes the clipboard's text as a plain text box, even when a picture
  came with it.
- **SVGs** are parsed and drawn as true vectors: fills, strokes, linear and radial
  gradients, and text converted to outlines. They stay sharp at any zoom.
- **Video** on the tool rail **→ Video file…** (MP4, MOV, WebM, MKV…). Videos sit on the canvas like a framed
  screen with rounded corners and a shadow. Hover over one and click ▶ to play or pause;
  a progress bar shows the position. In Design tab → Video you can set **Autoplay in
  show** (it plays when its slide is reached), **Loop** and **Mute**. In the show,
  clicking a video toggles playback instead of advancing. Audio plays through the system
  output. Videos need FFmpeg (see Prerequisites); without it they show as a poster
  placeholder.
- **Video** on the tool rail **→ Web video link…** (or paste a link onto the canvas) adds a YouTube, Vimeo or Loom
  video, or a direct link to a video file (`.mp4`, `.webm`, an HLS `.m3u8`…). GlideDeck
  fetches its title and poster image, saves the poster in `assets/`, and keeps the link in
  the element (`"url"`). Nothing is fetched just by opening the presentation: the video
  streams only when it plays, and when a show starts GlideDeck looks up its streams so it
  starts promptly.
  - In GlideDeck it plays on the canvas like any video, zooming and turning with the
    slides. Direct links need only FFmpeg; site links also need
    [yt-dlp](https://github.com/yt-dlp/yt-dlp) (`winget install yt-dlp`,
    `brew install yt-dlp`), which turns the page into its video and audio streams, as VLC
    and mpv do. Without it, clicking the video opens it in the browser.
  - In the **web page export** it plays in the site's own player (YouTube's
    privacy-enhanced youtube-nocookie.com), laid over the canvas and moving with the
    camera. YouTube only plays embeds on pages served from a web server; on a page opened
    as a file, a click opens the video on YouTube instead.
  - In **PowerPoint** it becomes its poster, linked to the video (a click in the show opens
    it); in PDF it is the poster.
- Media is **never embedded in the JSON**. Files are copied into an `assets/` folder next to
  the document, named by content hash, and referenced by relative path
  (`"path": "assets/1f3c….png"`). Save As copies the referenced assets to the new folder.
  Before the first save, assets live in a temporary session folder.

### Navigation and editing

| Action | Input |
|---|---|
| Zoom at cursor | Mouse wheel · trackpad pinch · Ctrl/⌘ + `=` / `-` · zoom pill (bottom right) |
| Pan | Space + drag · middle-mouse drag · Hand tool (`H`) · Shift + wheel |
| Rotate view | Alt/⌥ + wheel · `[` and `]` (±15°) |
| Fit everything / zoom to selection / reset | `Home` or Ctrl/⌘+`1` · Ctrl/⌘+`2` · Ctrl/⌘+`0` |
| Tools | `V` select · `H` hand · `F` slide · `R` rectangle · `O` ellipse · `L` line · `A` arrow · `T` text |
| New slide · infographic from a list | Ctrl/⌘ + Shift + `L` · Ctrl/⌘ + Shift + `B` |
| Empty slide from this view | Ctrl/⌘ + Shift + `F` |
| Lines and arrows | Drag with the tool; an end dropped on an object stays attached. Shift = 15° steps. Drag an end handle to re-attach |
| Group / ungroup | Ctrl/⌘ + `G` · Ctrl/⌘ + Shift + `G` (double-click reaches one member) |
| Copy style / paste style | Ctrl/⌘ + Alt/⌥ + `C` / `V` |
| Find and replace · check spelling | Ctrl/⌘ + `F` · `F7` |
| Add or edit a link | Ctrl/⌘ + Shift + `U` |
| Right-click | A menu for the object under the pointer, or for the canvas |
| Preferences | Ctrl + `,` (⌘ + `,` on a Mac) |
| Draw | Drag with a tool (click for a default size); text: drag to set a wrap width |
| Multi-select | Shift- or Ctrl/⌘-click · drag a marquee on empty canvas |
| Move / nudge | Drag a selection · arrow keys (Shift = 10×) |
| Cut / copy / paste / duplicate | Ctrl/⌘ + `X` / `C` / `V` / `D` |
| Paste as plain text | Ctrl/⌘ + Shift + `V` |
| Delete | `Delete` / `Backspace` |
| Z-order | Ctrl/⌘ + Shift + `]` / `[` |
| Undo / redo | Ctrl/⌘ + `Z` · Ctrl/⌘ + Shift + `Z` (or Ctrl + `Y`) |
| Save / open / new | Ctrl/⌘ + `S` (Shift for Save As) · `O` · `N` |
| Search or run a command | Ctrl/⌘ + `K` |
| All shortcuts | `F1` (⌘ + `/` on a Mac) or Help → Keyboard shortcuts |

New objects are sized for the current zoom level and aligned with the current view
rotation, so you can zoom in and build nested "worlds".

### Exporting

- **Export → PowerPoint (Morph)…** (or File → Export → PowerPoint (Morph)…) writes a `.pptx` with one 16:9
  slide per step. SVGs are embedded natively (with a PNG fallback for older Office), and
  videos are embedded with a poster frame (click to play in PowerPoint). Every object keeps its identity as a shape named `!!<id>`, and slides are
  linked with PowerPoint's **Morph** transition, so PowerPoint itself animates the zooms,
  pans and rotations. Invisible frames are left out; bordered or filled frames are
  exported as shapes. Requires PowerPoint 2019 / Microsoft 365, or PowerPoint for Mac
  16.x. Older versions show a fade instead.
- **Export → PDF…** (or File → Export → PDF…) writes one page per slide on the path, rendered
  exactly as in the show (2560 px wide images). It's handy for sharing a handout or
  printing.
- **Export → Web page (HTML)…** (or File → Export → Web page (HTML)…) writes a single `.html` file
  that plays the show in any modern browser exactly as the app does. The page carries the
  vectors the app draws (text as glyph outlines, so no fonts are needed), embedded images
  and SVGs, and a player that reproduces the camera (all transition styles), builds,
  emphasis effects, parallax and video autoplay. It renders with WebGL2 in linear light like
  the app, with a Canvas 2D fallback. Videos are copied to a `<name>_media` folder next to
  the page. Keys: → / Space / click next, ← back, Home / End, F fullscreen, ? help; the
  mouse wheel zooms, and touch swipes work on phones and tablets.
- **Export → This view as PNG…** (or File → Export → This view as PNG…) saves the current view at 2× resolution.

### Importing PowerPoint

**File → Import PowerPoint…** (or File → Open, or dropping a `.pptx` on the window) turns a
PowerPoint presentation into a new GlideDeck document.

- **Layout:** every slide becomes a frame, laid out in a grid on a neutral canvas and
  added to the path in slide order, ready to rearrange into a zooming story.
- **Brought over:**
  - text boxes and placeholders with their formatting (bold, italic, underline, colours,
    sizes, alignment and bullets);
  - rectangles, rounded rectangles, ellipses and pictures;
  - slide backgrounds (colour or picture);
  - the master's and layout's logos and lines;
  - speaker notes, which presenter view shows.
- **Inheritance:** placeholders take their position and style from the slide layout and
  master, as in PowerPoint.
- **Not converted yet:** tables, charts and SmartArt are listed as skipped. Shapes other
  than rectangles and ellipses keep their text but not their outline.

The import is unsaved until you save it; Save As stores its pictures next to the document.

### Arranging slides

The **Arrange** button on the path strip (or **Arrange → Arrange slides…**) moves every slide on
the path into a new layout. Each slide's content moves and turns with it, and the order of
the path stays the same. The dialog draws each arrangement live for your number of slides:

| Arrangement | What the path does |
|---|---|
| Carousel | Side by side; the camera glides from slide to slide over a parallax backdrop of glowing layers |
| Spiral | Winds outward from the first slide; slides turn with the curve |
| Orbits | First slide at the center, the rest on rings around it |
| Sunflower | Golden-angle seeds: every step swings ~137° around the center |
| Ring | One circle, the camera spinning around it |
| Honeycomb | Hex rings spiralling out from the center |
| Journey | A meandering road with tilted slides, wrapping into rows |
| Wave | A sine-wave road, wrapping into rows |
| Staircase | Climbs upward in switchback flights |
| Tree | Branches like an org chart, visited branch by branch |
| Zoom tunnel | Each slide inside the previous one; every 10 levels a new tunnel starts |
| Snake | Rows that turn back at each end |
| Grid | Rows, left to right |

Options:
- **Spacing** sets the gap between slides.
- **Turn slides along the path** tilts the slides; in the show, the camera turns with them.
- **Draw the path** adds a dotted trail between slides (lines for Tree). For Carousel it
  is the **Parallax backdrop**: orbs, rings and sparks at three depths. Arranging again
  replaces it. Carousel also sets each slide's transition to a gliding Direct move.
- **Overview at start and end** adds a view of everything at both ends of the path.

Every arrangement is a formula, so it works for any number of slides. It's one step to
undo (Ctrl/⌘+Z). Objects that aren't on any slide stay where they are. From the command
line:

```bash
glidedeck arrange deck.glide.json --layout orbits
```

### AutoSave and crash recovery

- **AutoSave** (File → AutoSave, on by default): a presentation that has a file is saved
  about two seconds after a change, once you stop dragging or typing. The top bar shows
  *Saving…* / *Saved* next to the deck name. Closing with AutoSave on saves instead of asking. Untitled
  presentations are not saved anywhere until you choose Save As.
- **Crash recovery**: whenever there are unsaved changes (with or without AutoSave, saved or
  untitled), GlideDeck keeps a copy in the `recovery` folder of your settings folder, a few
  seconds after each change. Saving, or closing normally, removes it. If GlideDeck stops
  without closing (a crash, a power cut), the next start shows **Recover unsaved work**:
  **Recover** opens the copy (still unsaved, so you choose where to save it), **Discard**
  deletes it, and **Decide later** keeps it for next time.

### Recent files

**File → Open recent** lists the last 10 documents (and PowerPoint files) you opened, saved
or imported. The list lives in your user settings folder: `%APPDATA%\GlideDeck` on
Windows, `~/Library/Application Support/GlideDeck` on macOS.

---

## 4. Headless CLI (scripts and agents)

The same binary has subcommands that work without opening a window. Replace `glidedeck`
with `cargo run --release -p glidedeck --` if you haven't installed the binary.

```bash
glidedeck new talk.glide.json --title "My Talk"
```

```bash
glidedeck new pitch.glide.json --template pitch-deck
```

```bash
glidedeck apply talk.glide.json examples/add-slide.ops.json
```

```bash
glidedeck show talk.glide.json
```

```bash
glidedeck render talk.glide.json --out slide3.png --step 3
```

```bash
glidedeck export-pptx talk.glide.json --out talk.pptx
glidedeck export-pdf talk.glide.json --out talk.pdf
glidedeck export-html talk.glide.json --out talk.html
glidedeck import-pptx deck.pptx --out deck.glide.json
glidedeck arrange deck.glide.json --layout spiral
```

- `new [--demo | --template NAME] [--force]` creates an empty document, the welcome canvas, or
  a template: `pitch-deck`, `roadmap`, `showcase`, `branches`, `journey`, `summit`, `spiral`,
  `deep-dive`, `big-picture`, `hive`, `orbit`, `mood-board`, `lecture`, `chapters`,
  `workshop`, `cycle` or `blank`.
- `apply FILE [OPS]` applies a JSON operation, or an array of them, read from a file or
  from stdin. The batch is **atomic**: if any op fails, the file is left untouched and the
  command exits non-zero with `{"ok":false,...}`.
- `show` prints a JSON summary of the elements.
- `render` draws a view to PNG with the GPU and no window. By default it frames the whole
  canvas. Use `--step N` to render slide N exactly as presented, `--element ID` to frame one
  element, or `--center=x,y --zoom Z --rotation DEG` for an explicit camera.
- `export-pptx` writes the Morph deck described above.
- `export-html` writes the self-playing web page described above (web videos play in their
  site's player there).
- `mcp [--root DIR]` runs the MCP server on stdio for AI assistants. Relative project paths
  resolve against `--root`, which defaults to the current folder.
- `agent-setup [--project DIR | --user] [--no-mcp | --no-skill]` installs the GlideDeck
  skill and registers the MCP server for Claude Code and GitHub Copilot. See
  [docs/AI.md](docs/AI.md).

### Operation reference

```json
{"op": "add_element", "element": {"id": "optional", "name": "optional",
  "transform": {"x": 0, "y": 0, "scale": 1, "rotation": 0},
  "kind": {"type": "text", "content": "Hello", "font_size": 64}}}
{"op": "remove_element", "id": "..."}
{"op": "set_transform", "id": "...", "x": 10, "y": 20, "scale": 0.5, "rotation": 45}
{"op": "set_kind", "id": "...", "kind": {"type": "rect", "width": 100, "height": 60}}
{"op": "set_name", "id": "...", "name": "..."}
{"op": "set_opacity", "id": "...", "opacity": 0.5}
{"op": "reorder", "id": "...", "index": 0}
{"op": "set_title", "title": "..."}
{"op": "set_background", "color": "#f7f6f2"}
{"op": "add_step", "frame": "frame-id", "index": 0, "notes": "optional",
  "transition": {"style": "smooth", "duration": 1.4, "easing": "ease_in_out_cubic"}}
{"op": "remove_step", "index": 2}
{"op": "move_step", "from": 2, "to": 0}
{"op": "update_step", "index": 1, "notes": "...", "transition": {"style": "direct"},
  "builds": [{"element": "text-1", "effect": "rise", "duration": 0.6},
             {"element": "text-2", "effect": "spotlight", "trigger": "after_previous", "delay": 0.2}]}
```

`builds` replaces the slide's animations. Effects: `fade`, `rise`, `focus`, `zoom`, `pop`,
`drop`, `fly`, `spin`, `typewriter`, `words`, `count_up` (appear); `pulse`, `wiggle`,
`glow`, `spotlight`, `highlight`, `underline`, `color_pop` (emphasis); `fade_out`, `sink`,
`zoom_out`, `fly_out`, `shrink` (disappear). `trigger` is `on_click` (default),
`with_previous` or `after_previous`; `direction` (for `fly` / `fly_out`) is `left`,
`right`, `up` or `down`.

Element kinds:
- `rect`, `ellipse` and `text`.
- `frame`: `width` and `height`; optional `border` (`{"color","width"}`), `fill` and
  `corner_radius`. With none of these, the frame is invisible.
- `image`: `path` (relative to the document), `width`, `height`; optional `corner_radius`.
- `icon`: `name` (a Phosphor name such as `"rocket-launch"`), `style` (`light`, `regular`,
  `bold` or `fill`), `size` and `color`.
- `rect` and `ellipse` accept an optional `gradient`: `{"to": "#hex", "angle": 45}`.
- Any element can have a `shadow`: `{"color": "#10142430", "blur": 18, "x": 0, "y": 8}`.
- `text` accepts an optional `role` (`title`, `heading`, `subtitle`, `body`, `caption`,
  `quote`), which themes use to restyle it.
- At document level: `theme` (colours and fonts) and `background_to` (a gradient
  background).
- `svg`: `path`, `width`, `height`.
- `video`: `path`, `width`, `height`; optional `corner_radius`, `autoplay` (default
  `true`), `looping` and `muted`.
- `text` also accepts `list`: `none`, `bullet` or `numbered`.

Transition styles are `smooth`, `direct`, `swoop`, `spin`, `punch`, `fade` and `cut`. Easings are `linear`,
`ease_in_out_sine`, `ease_in_out_cubic`, `ease_in_out_quint` and `ease_out_expo`. Colours
are `#RRGGBB` or `#RRGGBBAA`.

---

## 5. Development

```bash
cargo test --workspace
```

The UI tests drive the real editor headlessly through `egui_kittest` (with a real wgpu
device). Set `GLIDEDECK_SNAPSHOTS` to a folder to also save screenshots of each scenario.

```bash
cargo run -p glidedeck
```

Debug builds compile dependencies with optimizations (see `[profile.dev.package."*"]`
in `Cargo.toml`), so `cargo run` without `--release` is still smooth.
