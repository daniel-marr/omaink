//! `omaink --install` / `omaink --uninstall`: a per-user install from the
//! binary alone (no root, no repo checkout). The desktop entry and the
//! launcher icons are compiled in.
//!
//! Installs:
//!   ~/.local/bin/omaink                       (a copy of this binary, unless it already is that file)
//!   ~/.local/share/applications/co.think3.OmaInk.desktop
//!   on Omarchy: ~/.config/omarchy/icons/{papercraft,arcade}/co.think3.OmaInk.svg.tpl,
//!               then `omarchy-theme-set-icons` draws it in the theme's colours
//!   elsewhere:  ~/.local/share/icons/hicolor/scalable/apps/co.think3.OmaInk.svg
//!
//! Notes, settings and app state are never touched.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::APP_ID;

const DESKTOP: &str = include_str!("../../../packaging/co.think3.OmaInk.desktop");
const ICON_TPL: &str = include_str!("../../../packaging/icons/co.think3.OmaInk.svg.tpl");
const ICON_TPL_ARCADE: &str = include_str!("../../../packaging/icons/co.think3.OmaInk-arcade.svg.tpl");
const ICON_FALLBACK: &str = include_str!("../../../packaging/icons/hicolor/scalable/apps/co.think3.OmaInk.svg");

/// Handle `--install` / `--uninstall` / `--version`. `None`: not an install
/// command, start the app.
pub fn handle_args() -> Option<i32> {
    let arg = std::env::args().nth(1)?;
    let result = match arg.as_str() {
        "--install" => install(),
        "--uninstall" => uninstall(),
        "--version" | "-V" => {
            println!("omaink {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "--help" | "-h" => {
            println!(
                "OmaInk {} — ink-first notes for Omarchy\n\n\
                 Usage:\n  omaink               start the app\n  \
                 omaink --install     add OmaInk to your launcher (per user, no root)\n  \
                 omaink --uninstall   remove it again (notes and settings are kept)\n  \
                 omaink --version",
                env!("CARGO_PKG_VERSION")
            );
            Ok(())
        }
        _ => return None,
    };
    Some(match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("omaink: {e}");
            1
        }
    })
}

struct Paths {
    bin: PathBuf,
    desktop: PathBuf,
    icon_dir: PathBuf,
    hicolor: PathBuf,
    sets: PathBuf,
}

fn paths() -> io::Result<Paths> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("HOME is not set"))?;
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"));
    Ok(Paths {
        bin: home.join(".local/bin/omaink"),
        desktop: data.join(format!("applications/{APP_ID}.desktop")),
        icon_dir: data.join("icons/hicolor/scalable/apps"),
        hicolor: data.join("icons/hicolor"),
        sets: home.join(".config/omarchy/icons"),
    })
}

fn has_omarchy_icons() -> bool {
    Command::new("sh")
        .args(["-c", "command -v omarchy-theme-set-icons"])
        .output()
        .is_ok_and(|o| o.status.success())
}

fn run_quiet(cmd: &str, args: &[&str]) {
    let _ = Command::new(cmd).args(args).output();
}

fn write(path: &Path, contents: &str, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, contents)?;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

/// A real file where Omarchy links the drawn icon counts as the user's own
/// and is never recoloured, so clear one an older install left there.
fn clear_stale_icon(p: &Paths) {
    let link = p.icon_dir.join(format!("{APP_ID}.svg"));
    if fs::symlink_metadata(&link).is_ok_and(|m| m.is_file()) {
        let _ = fs::remove_file(&link);
    }
}

fn refresh_caches(p: &Paths) {
    if let Some(apps) = p.desktop.parent() {
        run_quiet("update-desktop-database", &["-q", &apps.to_string_lossy()]);
    }
    run_quiet("gtk-update-icon-cache", &["-q", "-t", "-f", &p.hicolor.to_string_lossy()]);
}

fn install() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let p = paths()?;

    // The binary: copy this one into ~/.local/bin unless it is already there.
    let me = std::env::current_exe()?;
    let same = fs::canonicalize(&me).ok() == fs::canonicalize(&p.bin).ok();
    if !same {
        fs::create_dir_all(p.bin.parent().unwrap())?;
        // Copy beside it, then rename: replacing a running binary is safe.
        let tmp = p.bin.with_extension("new");
        fs::copy(&me, &tmp)?;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))?;
        fs::rename(&tmp, &p.bin)?;
    }

    // The launcher entry, pointing at the installed binary.
    let desktop = DESKTOP.replace("Exec=omaink", &format!("Exec={}", p.bin.display()));
    write(&p.desktop, &desktop, 0o644)?;

    // The icon follows the Omarchy theme where Omarchy can draw it.
    if has_omarchy_icons() {
        write(&p.sets.join(format!("papercraft/{APP_ID}.svg.tpl")), ICON_TPL, 0o644)?;
        write(&p.sets.join(format!("arcade/{APP_ID}.svg.tpl")), ICON_TPL_ARCADE, 0o644)?;
        clear_stale_icon(&p);
        run_quiet("omarchy-theme-set-icons", &[]);
    } else {
        write(&p.icon_dir.join(format!("{APP_ID}.svg")), ICON_FALLBACK, 0o644)?;
    }
    refresh_caches(&p);

    println!("OmaInk {} installed: {}", env!("CARGO_PKG_VERSION"), p.bin.display());
    if !std::env::var("PATH").unwrap_or_default().split(':').any(|d| Path::new(d) == p.bin.parent().unwrap()) {
        println!("Note: {} is not on your PATH; the app launcher works regardless.", p.bin.parent().unwrap().display());
    }
    Ok(())
}

fn uninstall() -> io::Result<()> {
    let p = paths()?;
    for f in [
        p.bin.clone(),
        p.desktop.clone(),
        p.sets.join(format!("papercraft/{APP_ID}.svg.tpl")),
        p.sets.join(format!("arcade/{APP_ID}.svg.tpl")),
    ] {
        match fs::remove_file(&f) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    clear_stale_icon(&p);
    // Omarchy drops the drawn icon and its link once no set holds the template.
    if has_omarchy_icons() {
        run_quiet("omarchy-theme-set-icons", &[]);
    }
    refresh_caches(&p);
    println!("OmaInk removed (notes, settings and state untouched).");
    Ok(())
}
