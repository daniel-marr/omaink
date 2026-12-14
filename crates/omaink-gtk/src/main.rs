//! Startup boundary: app identity, dependency construction, window creation.
//! No document rules or persistence logic belongs here.

mod app;
mod canvas;
mod install;
mod library;
mod perf;
mod settings;
mod sidebar;
mod storage;
mod text;
mod theme;
mod toolbar;

/// Must equal the Wayland app_id, the .desktop basename and the icon basename.
pub const APP_ID: &str = "co.think3.OmaInk";

fn main() -> gtk4::glib::ExitCode {
    // `--install`, `--uninstall`, `--version`, `--help`: no GTK needed.
    if let Some(code) = install::handle_args() {
        return gtk4::glib::ExitCode::from(code as u8);
    }
    app::run()
}
