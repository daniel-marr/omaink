# Changelog

## 0.1.0-alpha.4 — 2026-12-16

- New folders open with their sidebar name field focused and "New folder" selected: type a name and press Enter, as new notes do.
- Shape flyout: the line/arrow/rectangle/ellipse icons get the same 1px rim as the pen preview, so a dark shape colour shows on a dark theme (and a light one on a light theme).

## 0.1.0-alpha.3 — 2026-12-15

- README: new screenshots of the current UI (Tokyo Night and Catppuccin Latte), shown at the top.
- Repository renamed to `omarchy-app-omaink`; the install command, README and crate metadata point at the new name (old URLs redirect).
- New notes (the sidebar's new-note button, or a folder's "New note here") open with their sidebar name field focused and "Untitled" selected: type a name and press Enter. Esc keeps "Untitled".
- Fix: selected text in a text box took the chrome's selected-text colour (near-white under dark themes) and washed out on a light page; it now keeps the note's ink colour.
- Fix: renaming the open note after moving it into a folder put it back at the top level. Saves of the open note (rename, autosave, page background, switching notes) now keep the folder and position the sidebar gave it.

## 0.1.0-alpha.2 — 2026-12-14

- Text tool: press and drag on the page to draw the new text box at the width you want; a plain click still opens one at the default width. The text wraps to that width and the height follows the text.
- Selected text box: drag its left or right edge (the bar handles) to change the wrap width; the text reflows and keeps its size. Corner handles still scale.
- Finishing a text box (click off it, or Escape) switches back to the pointer with that box selected, ready to move or resize; the click does not start a new box.
- Toolbar: the Text button moved to the end of its group, next to the eraser.
- Sidebar bottom bar: the notebook switcher and shortcuts popovers open above the bar (its buttons stay clickable) and both line up with the notebook switcher's left edge, inside the window. The shortcuts list covers the new text box gestures.
- Press / anywhere (outside a text field) to jump to the note search; a "/" keycap in the field shows the shortcut while it is empty and unfocused. Esc clears the search and leaves the field. The field has no clear (✕) button.
- Single-binary install: `curl -fsSL https://raw.githubusercontent.com/daniel-marr/omarchy-app-omaink/main/install.sh | bash`, or `omaink --install` / `--uninstall` from the binary alone (desktop entry and icons are compiled in). Releases are built and published by CI from version tags.
- Text boxes always fit their text: the stored height is refreshed whenever the box is laid out, so the selection frame and hit area never fall short when line spacing, rules or the font change.
- The app now looks like Omarchy's own apps: built on
  [omarchy-ui](https://github.com/omacom/omarchy-ui) (vendored and compiled
  in, no extra install). The theme's colours, the `monospace` font, Hyprland's
  corner rounding and foreground "glass" controls throughout; menus,
  popovers, dialogs and settings follow Omarchy's surfaces; delete actions use
  the theme's red. Theme switches fade; `omarchy font set`, text size and
  rounding changes apply live. Note text keeps the system UI font.
- Toolbar keeps its layout. The active pen or tool is shown with the
  2px accent underline, as the kit's Tabs mark the chosen tab. Tool icons now follow the theme's
  foreground (they were fixed light colours that washed out on light themes).
- Dialogs are the kit's card: dimmed backdrop, accent border, the theme's
  corners, outlined buttons (the chosen one in accent, delete in urgent);
  no primary-coloured button. Menus drop the popover arrow. The sidebar is
  split from the page by a 1px rule; its header reads "Notes", and the search field has no magnifying glass. The fullscreen button sits flush with the right edge.
- Colour pickers follow the kit's SwatchStrip: every chip has a 1px track
  rim (black shows on dark themes, white on light), the chosen one an
  accent ring, hover a hover ring. The pen flyout's stroke preview is
  outlined along the line itself; thickness dots are drawn in the
  foreground with the chosen one ringed in accent. The
  pens' coloured band and nib get the same rim on the toolbar.
- The launcher icon follows the Omarchy theme: Papercraft and Arcade
  templates (`packaging/icons/*.svg.tpl`, Omarchy's icon colour roles only)
  that the installer puts in the user's icon sets; the fixed icon is the
  template in Tokyo Night. The installer clears a stale real icon file an
  older install left where Omarchy links the drawn one.
- Build needs a C compiler and json-glib (`base-devel`, `json-glib`).
- New installs default to a white page (Settings → Appearance → Page color →
  "Always light"); pick "Follow theme" for a dark page on dark themes.

## 0.1.0-alpha.1 — first public alpha (unreleased)

First public test build. Source only; build with Rust against the system
GTK 4.18+ and libadwaita 1.6+ (see README). Tested on Omarchy 4.0.4 only.

- Pressure-sensitive pen, pencil and highlighter presets; stroke and area
  erasers; pen side button holds the eraser; pen eraser end erases strokes.
- Growing OneNote-style page with ruled/grid backgrounds, margin line,
  page colour/invert, zoom and an Insert space tool.
- Select, lasso, move, resize, copy/cut/paste; shapes; images (insert, paste,
  pin to background); rich text boxes with lists and checkboxes.
- Notebooks → folders → notes sidebar with title search and multi-select.
- Live Omarchy theming; Settings window (storage folder, pen & ink, new page
  defaults, page colour, launch behaviour).
- One file per note in a user-chosen folder, crash-safe writes, safe to sync
  with Dropbox/Google Drive/Syncthing.
- Per-user install script with uninstall (`packaging/install-local.sh`).
