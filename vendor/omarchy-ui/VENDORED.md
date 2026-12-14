# Vendored omarchy-ui

The parts of [omarchy-ui](https://github.com/omacom/omarchy-ui) (MIT, see
`LICENSE`) that OmaInk compiles into its own binary, so it installs as one
package that depends only on what the Arch repos ship (gtk4, libadwaita,
json-glib). Users never install omarchy-ui.

- **Upstream:** https://github.com/omacom/omarchy-ui
- **Commit:** `9d853abd78c1f34fb9fa6de6b03cc3ca550266cf` (2026-11-26)

## What is here

| Path | What |
|---|---|
| `crates/omarchy-theme` | The theme resolver and live watch (Rust), unchanged except the CLI `[[bin]]` removed |
| `crates/omarchy-theme-ffi` | libomarchy-theme's C API (Rust), built as an `rlib` instead of a `cdylib` |
| `qt/qml/Omarchy/Theme/Strings.js` | The kit's strings, which `omarchy-theme` embeds with `include_str!` |
| `gtk/src` | libomarchy-gtk-1 (C), unchanged |
| `gtk/rust/omarchy-gtk` | The gtk4-rs binding; `Cargo.toml` and `build.rs` are OmaInk's (below) |
| `Cargo.toml` | OmaInk's: a workspace for these crates (they inherit edition/licence from it, as upstream) |

## OmaInk's changes

1. `gtk/rust/omarchy-gtk/build.rs` compiles `gtk/src/*.c` with the `cc`
   crate (doing what upstream's `gtk/meson.build` and `gtk/gen.py` do:
   `omarchy-version.h`, the `omarchy-gtk.h` umbrella header, and
   `omarchy_ensure_types()`), instead of finding an installed
   `libomarchy-gtk-1` through pkg-config.
2. `gtk/rust/omarchy-gtk/Cargo.toml`: no `[workspace]`; depends on
   `omarchy-theme-ffi` (whose `#[no_mangle]` functions the C code calls);
   `cc` build-dependency.
3. `gtk/rust/omarchy-gtk/src/lib.rs`: one added line,
   `use omarchy_theme_ffi as _;`, so the linker keeps those symbols.
4. `crates/omarchy-theme-ffi/Cargo.toml`: `crate-type = ["rlib"]`.
5. `crates/omarchy-theme/Cargo.toml`: the `omarchy-theme` CLI binary removed
   (`src/main.rs` not vendored).

Upstream's tests, fixtures, gallery and other bindings are not vendored.

## Updating

```sh
git -C /path/to/omarchy-ui pull
vendor/update-omarchy-ui.sh /path/to/omarchy-ui
cargo test --workspace
```

The script copies the paths above from the checkout, keeps OmaInk's own
files, reapplies changes 3–5 and records the new commit here. Then check
the result in a few themes (see VERIFICATION.md).
