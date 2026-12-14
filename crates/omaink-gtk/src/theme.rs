//! Omarchy theme glue. The app chrome (every GTK/libadwaita widget, fonts,
//! corners, colours, the live follow and the theme-switch fade) belongs to
//! omarchy-ui (`omarchy_gtk::init()`, vendored in `vendor/omarchy-ui`). This
//! module adds what omarchy-ui can't know:
//!
//! - the canvas palette, from the theme's full `colors.toml` (page, ink, rule
//!   and margin colours use keys the token contract doesn't carry), with a
//!   persisted last-good copy for a start during a broken theme switch;
//! - a small stylesheet for OmaInk's own widgets (toolbar, pen chips,
//!   sidebar tree), written against omarchy-ui's `--om-*` colour variables
//!   so it fades with the theme, and re-rendered when sizes or corners change.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk4 as gtk;

use omaink_core::Rgba;
use omaink_store as store;
use omaink_theme::Palette;

use crate::canvas::{CanvasPalette, CanvasView};
use crate::toolbar::Toolbar;

const LAST_GOOD: &str = "last-theme.toml";

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// Where the active theme's `colors.toml` may be. `OMARCHY_UI_THEME_DIR`
/// (omarchy-ui's override for previews and snapshots) comes first, so the
/// canvas and the chrome always show the same theme.
fn colors_paths() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(dir) = std::env::var_os("OMARCHY_UI_THEME_DIR") {
        v.push(PathBuf::from(dir).join("colors.toml"));
    }
    v.push(home().join(".local/state").join(omaink_theme::OMARCHY_COLORS_RELPATH));
    v.push(home().join(".config").join(omaink_theme::OMARCHY_LEGACY_RELPATH));
    v
}

fn gdk(c: Rgba) -> gtk::gdk::RGBA {
    gtk::gdk::RGBA::new(c.r, c.g, c.b, c.a)
}

fn with_alpha(c: Rgba, a: f32) -> gtk::gdk::RGBA {
    gtk::gdk::RGBA::new(c.r, c.g, c.b, a)
}

thread_local! {
    /// Settings → Appearance → Page color.
    static PAGE_COLOR: std::cell::Cell<store::PageColor> = const { std::cell::Cell::new(store::PageColor::Light) };
}

/// Set the page color mode; call `Manager::refresh_canvas` to apply it.
pub fn set_page_color(mode: store::PageColor) {
    PAGE_COLOR.with(|c| c.set(mode));
}

/// The theme's canvas palette, with the normal/inverted pages swapped when
/// the page color setting asks for the opposite of the theme's polarity.
fn canvas_palette(p: &Palette) -> CanvasPalette {
    let pal = theme_canvas_palette(p);
    let want_dark = match PAGE_COLOR.with(|c| c.get()) {
        store::PageColor::Theme => p.dark,
        store::PageColor::Light => false,
        store::PageColor::Dark => true,
    };
    if want_dark == p.dark {
        return pal;
    }
    CanvasPalette {
        bg: pal.bg_inv,
        bg_inv: pal.bg,
        ink: pal.ink_inv,
        ink_inv: pal.ink,
        accent: pal.accent,
        rule: pal.rule_inv,
        rule_inv: pal.rule,
        margin: pal.margin_inv,
        margin_inv: pal.margin,
    }
}

fn theme_canvas_palette(p: &Palette) -> CanvasPalette {
    // A light page is always pure white (#ffffff): the inverted page on dark
    // themes, and the normal page on light themes. A light theme's inverted
    // page stays dark (its brightest ink color).
    let white = gtk::gdk::RGBA::new(1.0, 1.0, 1.0, 1.0);
    let (bg, bg_inv) = if p.dark {
        (gdk(p.background), white)
    } else {
        (white, gdk(p.bright_foreground))
    };
    CanvasPalette {
        bg,
        bg_inv,
        ink: gdk(p.bright_foreground),
        ink_inv: gdk(p.background),
        accent: gdk(p.accent),
        rule: with_alpha(p.muted, 0.8),
        rule_inv: with_alpha(p.dark_foreground, 0.65),
        margin: with_alpha(p.red, 0.85),
        margin_inv: with_alpha(p.red, 0.85),
    }
}

/// The pixel values OmaInk's stylesheet is templated from, read from the
/// live omarchy-ui tokens.
#[derive(Debug, Clone, PartialEq)]
pub struct Metrics {
    /// Hyprland's `decoration:rounding` (0 = square).
    pub radius: u32,
    pub caption: i32,
    pub row_height: i32,
    pub row_padding_x: i32,
    /// The family note text is set in (see `page_font_family`).
    pub page_font: String,
}

impl Metrics {
    fn from_theme(t: &omarchy_gtk::Theme) -> Metrics {
        Metrics {
            radius: t.number("radius").max(0.0).round() as u32,
            caption: t.font_size("caption"),
            row_height: t.spacing("popupRowHeight"),
            row_padding_x: t.spacing("controlPaddingX"),
            page_font: page_font_family(),
        }
    }
}

/// Note text (the page and the inline text editor) stays in the system UI
/// font GTK would use (`gtk-font-name`), as before omarchy-ui: the
/// monospace chrome font is for the app, not for a user's notes.
fn page_font_family() -> String {
    gtk::Settings::default()
        .and_then(|s| s.gtk_font_name())
        .map(|n| gtk::pango::FontDescription::from_string(&n))
        .and_then(|fd| fd.family().map(|f| f.to_string()))
        .filter(|f| !f.is_empty())
        .unwrap_or_else(|| "sans-serif".to_string())
}

/// OmaInk's own widgets on top of omarchy-ui. Colours only through
/// omarchy-ui's `var(--om-*)` (so they fade on a theme switch); sizes from
/// the tokens. Toolbar layout (sizes, order, spacing) is deliberately kept.
pub fn app_css(m: &Metrics) -> String {
    let r = m.radius;
    // Small parts (toolbar buttons, chips) cap the corner at 4, as the kit does.
    let rs = r.min(4);
    // SwatchStrip ring corners: radius_small + xxs + ring, 0 when sharp.
    let swatch_ring = if rs == 0 { 0 } else { rs + 4 };
    let caption = m.caption;
    let row_h = m.row_height;
    let row_px = m.row_padding_x;
    let page_font = m.page_font.replace('"', "");
    format!(
        r#"
/* Note text: the system UI font, not the chrome's monospace. */
.oma-page,
textview.oma-text-editor,
textview.oma-text-editor text {{
    font-family: "{page_font}", sans-serif;
}}
/* omarchy-ui styles `button.flat` but not `menubutton.flat > button`:
   make flat menu buttons borderless at rest like every other flat button. */
menubutton.flat > button {{
    background: transparent;
    border-color: transparent;
    border-image: none;
}}
menubutton.flat > button:hover,
menubutton.flat > button:focus-visible {{
    background: var(--om-hover-fill);
    border-color: var(--om-hover-border);
}}
menubutton.flat > button:checked {{
    background: var(--om-selected-fill);
    border-color: transparent;
}}

/* Sidebar: the notes tree. Rows as the kit's Sidebar/Table rows: hover
   glass, selected = selected fill, bold, selected text colour. */
.navigation-sidebar {{
    padding: 4px 8px;
}}
.navigation-sidebar row {{
    min-height: {row_h}px;
    border-radius: {r}px;
    margin: 0;
    padding: 0;
}}
.navigation-sidebar row:selected,
.navigation-sidebar row.multi-selected {{
    background-color: var(--om-selected-fill);
    color: var(--om-selected-text);
}}
.navigation-sidebar row:selected .row-title,
.navigation-sidebar row.multi-selected .row-title {{
    font-weight: bold;
}}
.sidebar-header {{
    padding-left: {row_px}px;
}}
.sidebar-header .heading {{
    font-size: {caption}px;
    font-weight: bold;
    color: var(--om-dim);
}}
.folder-chevron {{
    color: var(--om-dim);
}}
.header-icon {{
    min-height: 24px;
    min-width: 24px;
    padding: 2px;
}}
.header-icon image {{
    -gtk-icon-size: 15px;
}}
.rename-entry {{
    min-height: 22px;
    padding: 0 4px;
}}

/* The draw toolbar: the window background over a track rule, as the kit's
   Toolbar. Sizes and order unchanged. */
.main-toolbar {{
    background-color: var(--om-bg);
    border-bottom: 1px solid var(--om-track);
    min-height: 58px;
}}
.draw-toolbar button {{
    min-height: 28px;
    min-width: 28px;
    padding: 2px;
}}
.main-toolbar button {{
    border-radius: {rs}px;
}}
.pen-chip {{
    padding: 1px 2px;
    margin: 0;
}}
/* The active pen or tool: the selected glass, with the accent marking it
   underneath (as the kit's selected tab). */
.pen-chip.pen-active,
.mode-active {{
    /* As the kit's Tabs mark the chosen tab: no fill, an xxs (2px) accent
       underline across the bottom, square ends. Hover still shows the
       hover fill. */
    background: transparent;
    box-shadow: inset 0 -2px var(--om-accent);
}}
.pen-chip.pen-active:hover,
.mode-active:hover {{
    background: var(--om-hover-fill);
}}
.pen-chip.pen-armed {{
    opacity: 0.55;
}}
/* Drag-to-reorder indicators. */
.pen-chip.drop-before {{
    box-shadow: inset 2px 0 var(--om-accent);
}}
.pen-chip.drop-after {{
    box-shadow: inset -2px 0 var(--om-accent);
}}
.compact-btn {{
    min-width: 26px;
    min-height: 28px;
    padding: 2px 4px;
}}
/* The note search shows no icons (GTK re-shows the clear icon as text
   changes, so hide it in CSS too). */
.sidebar-search > image {{
    opacity: 0;
    -gtk-icon-size: 0;
    min-width: 0;
    min-height: 0;
    margin: 0;
    padding: 0;
}}
/* The "/" shortcut hint inside the search field: a small keycap. */
.key-hint {{
    font-size: {caption}px;
    color: var(--om-fg);
    border: 1px solid var(--om-normal-border);
    border-radius: {rs}px;
    padding: 0 5px;
    min-width: 8px;
}}
.zoom-indicator {{
    font-size: {caption}px;
    min-width: 44px;
    padding-left: 2px;
    padding-right: 2px;
    color: var(--om-dim);
}}
/* Thickness dots draw their own state ring around the dot; the button
   around them stays invisible in every state. */
button.thickness-btn,
button.flat.thickness-btn,
button.flat.thickness-btn:hover,
button.flat.thickness-btn:focus-visible,
button.flat.thickness-btn:active,
button.flat.thickness-btn:checked {{
    background: transparent;
    border-color: transparent;
    min-width: 0;
    min-height: 0;
    padding: 0;
}}
.list-kind-btn {{
    min-width: 40px;
}}
/* The chosen option in a flyout (colour, list type, style): selected glass. */
popover button.option-selected,
popover button.flat.option-selected,
popover button.flat.option-selected:hover {{
    background: var(--om-selected-fill);
    border-color: var(--om-hover-border);
    font-weight: bold;
}}

.swatch-btn {{
    min-height: 0;
    min-width: 0;
    /* SwatchStrip (spec forms.md): the ring is 2px wide, 2px outside the
       chip; accent when chosen, hover border under the pointer or keys,
       chosen wins. No fill. */
    padding: 2px;
    background: transparent;
    border: 2px solid transparent;
    border-radius: {swatch_ring}px;
    font-weight: normal;
}}
.swatch-btn:hover,
.swatch-btn:focus-visible {{
    background: transparent;
    border-color: var(--om-hover-border);
}}
popover button.swatch-btn.option-selected,
popover button.flat.swatch-btn.option-selected,
popover button.flat.swatch-btn.option-selected:hover {{
    background: transparent;
    border-color: var(--om-accent);
}}

/* Keep full contrast when the window is unfocused: notes stay readable on a
   second monitor during calls. */
window:backdrop,
window:backdrop label {{
    color: var(--om-fg);
}}
window:backdrop .dim-label,
window:backdrop .folder-chevron,
window:backdrop .sidebar-header .heading,
window:backdrop .zoom-indicator {{
    color: var(--om-dim);
}}
window:backdrop .navigation-sidebar row:selected label {{
    color: var(--om-selected-text);
}}
/* Row ⋮ menus: a small glyph in textDim, as the kit draws row glyphs;
   full foreground only on the row under the pointer or when open. */
.row-menu image {{
    -gtk-icon-size: 12px;
    color: var(--om-dim);
}}
.navigation-sidebar row:hover .row-menu image,
.row-menu > button:checked image,
.row-menu > button:hover image {{
    color: var(--om-fg);
}}
window:backdrop .row-menu {{
    opacity: 0;
}}
window:backdrop .navigation-sidebar row:hover .row-menu,
window:backdrop .navigation-sidebar row:selected .row-menu {{
    opacity: 0.7;
}}

/* Panes split with a 1px track rule. */
.sidebar-pane {{
    border-right: 1px solid var(--om-track);
}}

/* Dialogs (spec forms.md § Dialog): a card on the scrim, accent border at
   the theme's radius. The binding's own rule targets `dialog.alert > sheet`,
   but libadwaita 1.10 puts a floating-sheet between them, so it never
   applies; and it leaves libadwaita's dimming at its stock shade. */
floating-sheet > dimming,
bottom-sheet > dimming {{
    background-color: var(--om-scrim);
}}
dialog.alert sheet,
dialog.floating sheet {{
    background: var(--om-bg);
    border: 1px solid var(--om-menu-selected-fg);
    border-radius: {r}px;
}}
/* Buttons: transparent with the normal border; the selected (default)
   button takes the menu's selected fill with accent border and label; a
   destructive one is urgent instead. Never a primary-coloured button. */
dialog.alert .response-area > button {{
    background: transparent;
    color: var(--om-fg);
    border: 1px solid var(--om-normal-border);
    border-radius: {r}px;
    min-height: 34px;
    min-width: 88px;
    font-weight: normal;
}}
dialog.alert .response-area > button:hover,
dialog.alert .response-area > button:focus-visible,
dialog.alert .response-area > button.default {{
    background: var(--om-menu-selected-bg);
    color: var(--om-menu-selected-fg);
    border-color: var(--om-menu-selected-fg);
}}
dialog.alert .response-area > button.destructive-action {{
    background: transparent;
    color: var(--om-urgent);
    border-color: var(--om-urgent-border);
}}
dialog.alert .response-area > button.destructive-action:hover,
dialog.alert .response-area > button.destructive-action:focus-visible,
dialog.alert .response-area > button.destructive-action.default {{
    background: var(--om-urgent-fill);
    color: var(--om-urgent);
    border-color: var(--om-urgent);
}}

/* Settings: no box around each group. Rows sit on the dialog surface,
   lined up with the group heading, divided by the track rule only. */
preferencespage list.boxed-list {{
    background: transparent;
    border: none;
    box-shadow: none;
}}
preferencespage list.boxed-list > row,
preferencespage list.boxed-list > row > box.header {{
    padding-left: 0;
    padding-right: 0;
    margin-left: 0;
    margin-right: 0;
}}
preferencespage list.boxed-list > row:hover {{
    background: transparent;
}}
"#
    )
}

pub struct Manager {
    theme: omarchy_gtk::Theme,
    provider: gtk::CssProvider,
    metrics: RefCell<Option<Metrics>>,
    canvas: gtk::glib::WeakRef<CanvasView>,
    toolbar: RefCell<Option<Toolbar>>,
    current: RefCell<Palette>,
}

impl Manager {
    /// Apply OmaInk's stylesheet and the canvas palette, and follow
    /// omarchy-ui's theme changes. `omarchy_gtk::init()` must have run.
    pub fn start(canvas: &CanvasView) -> Rc<Manager> {
        let provider = gtk::CssProvider::new();
        if let Some(display) = gtk::gdk::Display::default() {
            // Above omarchy-ui's providers (SETTINGS priority), so these rules win.
            gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
        let mgr = Rc::new(Manager {
            theme: omarchy_gtk::Theme::default(),
            provider,
            metrics: RefCell::new(None),
            canvas: gtk::glib::WeakRef::new(),
            toolbar: RefCell::new(None),
            current: RefCell::new(Palette::fallback()),
        });
        mgr.canvas.set(Some(canvas));
        mgr.restyle();
        mgr.apply(&Self::load_palette());

        // Once per real change (theme, fonts, text size, Hyprland rounding),
        // after omarchy-ui's tokens are in effect.
        let weak = Rc::downgrade(&mgr);
        mgr.theme.connect_changed(move |_, _| {
            if let Some(mgr) = weak.upgrade() {
                mgr.restyle();
                mgr.reload();
            }
        });
        mgr
    }

    /// Re-apply the canvas palette (after the page color setting changes).
    pub fn refresh_canvas(&self) {
        if let Some(canvas) = self.canvas.upgrade() {
            canvas.set_palette(canvas_palette(&self.current.borrow()));
        }
        if let Some(toolbar) = self.toolbar.borrow().as_ref() {
            toolbar.refresh_theme();
        }
    }

    /// The toolbar re-renders its pen glyphs on theme change.
    pub fn attach_toolbar(&self, toolbar: &Toolbar) {
        *self.toolbar.borrow_mut() = Some(toolbar.clone());
    }

    /// Re-render the stylesheet if the sizes or corners it uses changed.
    fn restyle(&self) {
        let m = Metrics::from_theme(&self.theme);
        if self.metrics.borrow().as_ref() != Some(&m) {
            self.provider.load_from_string(&app_css(&m));
            *self.metrics.borrow_mut() = Some(m);
        }
    }

    fn reload(&self) {
        // Mid-switch the file may be briefly missing or malformed: keep the
        // current palette; omarchy-ui delivers the next change when it lands.
        for path in colors_paths() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Some(p) = Palette::parse(&text) {
                    if p != *self.current.borrow() {
                        self.apply(&p);
                        Self::persist_last_good(&text);
                        tracing::info!("omarchy theme reloaded from {}", path.display());
                    }
                    return;
                }
            }
        }
        tracing::warn!("omarchy theme changed but colors.toml unreadable; keeping last-good palette");
    }

    fn load_palette() -> Palette {
        for path in colors_paths() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Some(p) = Palette::parse(&text) {
                    Self::persist_last_good(&text);
                    return p;
                }
            }
        }
        // Live theme unreadable: try the persisted last-good copy.
        if let Ok(text) = std::fs::read_to_string(store::state_dir().join(LAST_GOOD)) {
            if let Some(p) = Palette::parse(&text) {
                return p;
            }
        }
        Palette::fallback()
    }

    fn persist_last_good(text: &str) {
        let dir = store::state_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = store::atomic::atomic_write(&dir.join(LAST_GOOD), text.as_bytes());
    }

    fn apply(&self, palette: &Palette) {
        *self.current.borrow_mut() = *palette;
        self.refresh_canvas();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(radius: u32) -> Metrics {
        Metrics { radius, caption: 10, row_height: 28, row_padding_x: 10, page_font: "Inter".into() }
    }

    #[test]
    fn css_takes_hyprland_rounding_and_caps_small_parts() {
        let square = app_css(&m(0));
        assert!(square.contains("border-radius: 0px;"));
        let round = app_css(&m(8));
        assert!(round.contains("border-radius: 8px;"), "rows take the full radius");
        assert!(round.contains("border-radius: 4px;"), "toolbar buttons cap at 4");
    }

    #[test]
    fn css_uses_only_theme_variables_for_colour() {
        let css = app_css(&m(0));
        assert!(!css.contains('#'), "no literal colours: they come from --om-* so they fade");
        assert!(css.contains("var(--om-selected-fill)"));
    }

    #[test]
    fn note_text_keeps_the_page_font() {
        let css = app_css(&m(0));
        assert!(css.contains(".oma-page"));
        assert!(css.contains("font-family: \"Inter\", sans-serif;"));
    }
}
