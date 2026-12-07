## GlideDeck 0.2.1

**GlideDeck now updates itself: one click, then a restart. Plus clearer names, shortcuts that fit your computer, and labelled buttons on the path strip.**

### Install
- **Windows 10/11 (x64):** download **`GlideDeck-0.2.1-x64.msi`** below and run it. It upgrades earlier versions in place. `GlideDeck-x64.msi` is the same file under a name that never changes.
- **macOS (Apple Silicon and Intel):** download **`GlideDeck-0.2.1.dmg`** below, open it and drag GlideDeck into **Applications**. The universal app and DMG are Developer ID-signed, and the DMG is notarized by Apple with the ticket stapled. `GlideDeck.dmg` is the same file under a name that never changes.

> The MSI is not code-signed yet, so Windows SmartScreen may warn. Choose **More info → Run anyway**.

> Version 0.2.0 and earlier can't update themselves, so install this one by hand. From here on, updates install from inside the app.

### Updates install themselves
- **File → Check for updates → Update → Restart GlideDeck.** GlideDeck downloads the new version, checks it, closes (asking about unsaved work first), installs it and opens again.
- **On macOS** the download is checked against the release's SHA-256, Apple's signature and the developer team that signed the copy you are running. The new app takes the place of the old one, which moves to the Trash.
- **On Windows** the installer is checked against the release's SHA-256. Windows Installer shows a progress bar and asks once for permission.
- **Download the installer** is still there if you would rather run it yourself. It is also what GlideDeck offers when it can't replace itself, for example when it runs straight from the disk image.
- If an update fails, the About window now says why.

### Clearer names
- **"Slide" everywhere.** The tool rail, menus, side panel and messages used to mix "frame", "stop" and "slide". Now it is a slide; "frame" is only the rectangle you draw on the canvas.
- **Share is now Export**, in the top bar and as a submenu under File. Web page and PDF are greyed out until the presentation has a slide.
- **The camera card explains itself.** The Slide tab says "Camera move into this slide" and which two slides the move travels between.
- **The path strip has labelled buttons:** **New slide** and **Arrange**. The animation badge on a thumbnail says how many animations the slide has and where to edit them.

### Shortcuts that fit your computer
- **On a Mac:** Present is **⇧⌘Return**, from the current slide **⌘Return**, presenter view **⌥Return**, as in PowerPoint for Mac. The shortcut list opens with **⌘/**. F5 still works.
- **On Windows:** **F5**, **Shift+F5**, **Alt+F5** and **F1**, as before.
- Menus, tooltips and the shortcut list show the keys for the computer you are on: Option or Alt, Delete or Del, Return or Enter, ⇧⌘Z or Ctrl+Y.

### Fixes
- **Undo** is available right after your first change, not only after the second.

### Checksums
SHA-256 of each installer is listed in the `.sha256` file next to it.
