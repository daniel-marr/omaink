# OmaInk

<img alt="OmaInk logo" width="96" src="packaging/logo/OmaInk.svg">

<img alt="Built for Omarchy: App" height="20" src="https://raw.githubusercontent.com/tcballard/omarchy-badges/75975e5b5bf75e7ede3764bcd2950046f7abfe2c/badges/v1/omarchy-app.svg">

Ink-first notes for Omarchy: notebooks, folders and notes on a growing page, built around fluid stylus input (pressure and tilt via Wayland tablet-v2), styled from the active Omarchy theme, with a synced-folder-safe file format.

OmaInk is an independent community project, not affiliated with or endorsed by Omarchy. The OmaInk logo is original artwork and does not use the Omarchy logo; the Omarchy name and logo belong to their owners.

> **Alpha.** OmaInk is early software for testing and feedback. Expect rough edges and changes; keep backups of notes you care about. Please report problems via [GitHub Issues](../../issues).

Status: alpha (0.1.0-alpha.3). Daily-driven on one machine; not yet tested elsewhere.
Intended Omarchy target: 4 / Hyprland (Wayland).
Tested Omarchy versions: 4.0.4 only, on a single development machine with an XP-Pen Artist 15.6 Pro (see [VERIFICATION.md](VERIFICATION.md)).

![OmaInk in the Tokyo Night theme: a ruled page with a checklist, a numbered budget, bullet notes and pen sketches of a desk layout, with the notebook sidebar and the pen toolbar](packaging/screenshots/omaink-screenshot.png)

The same note under the light Catppuccin Latte theme: the app follows whichever Omarchy theme is active.

![OmaInk in the Catppuccin Latte theme, showing the same note](packaging/screenshots/omaink-screenshot-light.png)

## Features

- **Ink**: pressure-sensitive pen, pencil and highlighter presets with colours and widths; stroke and area erasers; pen side button = hold for eraser; the pen's eraser end erases whole strokes.
- **Page**: a OneNote-style page that grows as you add content (no scrollbars), ruled/grid backgrounds with a margin line, invert/page colour, zoom, and an **Insert space** tool.
- **Objects**: select, lasso, move, resize, copy/cut/paste; shapes (line, arrow, rectangle, ellipse); images (insert or paste, pin to background); text boxes with bold/italic/underline/highlight, colours, sizes and bullet/numbered/checklists.
- **Organisation**: notebooks → folders → notes in an Obsidian-style sidebar, title search (Ctrl+F), multi-select (Ctrl/Shift+click) to move or delete notes.
- **Omarchy**: looks like Omarchy's own apps (built on [omarchy-ui](https://github.com/omacom/omarchy-ui)): the theme's colours, the `monospace` font, Hyprland's corner rounding, foreground "glass" controls. All of it follows the desktop live: theme switches (with a short colour fade), `omarchy font set`, text size and rounding changes.
- **Settings**: notebooks folder, pen & ink (pressure response, smoothing, side button, mouse/touch drawing), new page defaults, page colour, what opens on launch.
- **Storage**: one plain file per note in a folder you choose (default `~/Documents/OmaInk`), safe to sync with Dropbox, Google Drive or Syncthing; autosave and crash-safe writes.

## Install

One command, per user, no root for OmaInk itself (Omarchy or any Arch-based Wayland desktop, x86_64):

```sh
curl -fsSL https://raw.githubusercontent.com/daniel-marr/omarchy-app-omaink/main/install.sh | bash
```

[`install.sh`](install.sh) installs any missing system libraries (`gtk4`, `libadwaita`, `json-glib`) with pacman, downloads the latest release binary from [Releases](../../releases), checks its SHA-256, and runs `omaink --install`. To pin a version: `OMAINK_VERSION=v0.1.0-alpha.3 bash install.sh`. Prefer not to pipe into bash? Download `omaink-x86_64-linux` from Releases yourself, then:

```sh
chmod +x omaink-x86_64-linux && ./omaink-x86_64-linux --install
```

OmaInk is a single binary: the desktop entry, the launcher icons and the [omarchy-ui](https://github.com/omacom/omarchy-ui) kit are compiled in. `omaink --install` puts:

- the binary at `~/.local/bin/omaink`
- the launcher entry at `~/.local/share/applications/co.think3.OmaInk.desktop`
- the launcher icon. On Omarchy it follows the theme like Omarchy's own apps: templates go to `~/.config/omarchy/icons/{papercraft,arcade}/co.think3.OmaInk.svg.tpl` and `omarchy-theme-set-icons` redraws them on every theme switch. Elsewhere a fixed icon goes to `~/.local/share/icons/hicolor/scalable/apps/`.

**Update:** run the install command again. **Uninstall:** `omaink --uninstall` removes exactly those files.

The app itself writes only to XDG app directories (`~/.config/omaink`, `~/.local/state/omaink`, `~/.cache/omaink`) and the notebooks folder you choose (default `~/Documents/OmaInk`). Uninstalling never touches those; notebooks are plain files you own.

### From source

`packaging/install-local.sh` builds this checkout (requirements under [Build and run](#build-and-run)) and installs it the same way; `packaging/install-local.sh --uninstall` removes it.

### Releasing

Bump `version` in `Cargo.toml`, give the CHANGELOG section that version, then push a matching tag (`git tag v0.1.0-alpha.2 && git push origin v0.1.0-alpha.2`). The [Release workflow](.github/workflows/release.yml) tests, builds the binary in an Arch container and publishes it with its checksum.

## Known limitations

- Only tested with one pen display (XP-Pen Artist 15.6 Pro) on the kernel driver. Vendor tablet apps (XP-Pen, Huion) remap the pen's side buttons into clicks or keys, so OmaInk can't see them as pen buttons yet.
- No export or printing yet; no built-in cloud sync (point a sync client at the notebooks folder instead).
- Very large notes (thousands of strokes) take a fraction of a second to open.
- Search covers note titles in the current notebook only.

## Build and run

Requires Rust 1.92+, a C compiler, GTK 4.18+, libadwaita 1.6+ and json-glib (on Omarchy/Arch: `sudo pacman -S --needed rust base-devel gtk4 libadwaita json-glib`). The [omarchy-ui](https://github.com/omacom/omarchy-ui) kit that gives OmaInk its Omarchy look is vendored in `vendor/omarchy-ui` and compiled into the binary, so nothing else needs installing.

```sh
git clone https://github.com/daniel-marr/omarchy-app-omaink.git
cd omarchy-app-omaink
cargo test --workspace
cargo run -p omaink-gtk --release
```

## Layout

- `crates/omaink-core` — domain model, commands, undo (UI-free, IO-free)
- `crates/omaink-ink` — stroke engine: samples, smoothing, outlines, hit-testing
- `crates/omaink-store` — on-disk format, atomic writes, notebook scanning
- `crates/omaink-theme` — Omarchy `colors.toml` → canvas palette (pure)
- `crates/omaink-gtk` — GTK4/libadwaita shell, binary `omaink`
- `vendor/omarchy-ui` — the omarchy-ui GTK kit and theme resolver (MIT), compiled in; see its `VENDORED.md`
- `packaging/` — desktop entry, icon (`co.think3.OmaInk`), logo source, screenshots and `install-local.sh`

## Evidence

See [verification](VERIFICATION.md), [architecture](ARCHITECTURE.md) and [credits](CREDITS.md). This community badge does not imply official acceptance.

## Licence and credits

GPL-3.0-or-later — see [LICENSE](LICENSE). Created by Daniel Marr · [think3.co](https://think3.co). Third-party credits in [CREDITS.md](CREDITS.md).
