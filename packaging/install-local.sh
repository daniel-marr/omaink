#!/usr/bin/env bash
# Per-user install of a release build of OmaInk (no root):
#   ~/.local/bin/omaink
#   ~/.local/share/applications/co.think3.OmaInk.desktop
#   ~/.config/omarchy/icons/{papercraft,arcade}/co.think3.OmaInk.svg.tpl  (on Omarchy)
#   ~/.local/share/icons/hicolor/scalable/apps/co.think3.OmaInk.svg       (elsewhere)
#
#   packaging/install-local.sh              build + install
#   packaging/install-local.sh --uninstall  remove those files
#
# Notes, settings and app state are never touched.
set -euo pipefail

APP_ID=co.think3.OmaInk
ICON="${APP_ID}" # the desktop entry's Icon=, the templates' and the fallback's name
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="${HOME}/.local/bin"
DATA_DIR="${XDG_DATA_HOME:-${HOME}/.local/share}"
case "${DATA_DIR}" in /*) ;; *) DATA_DIR="${HOME}/.local/share" ;; esac
APPS_DIR="${DATA_DIR}/applications"
ICON_DIR="${DATA_DIR}/icons/hicolor/scalable/apps"
SETS="${HOME}/.config/omarchy/icons"

# The launcher icon follows the theme the way Omarchy's own apps do: Omarchy
# draws a template named after Icon= in the theme's colours on every theme
# switch and links it into ICON_DIR. One template per built-in set, so the icon
# survives a switch between Papercraft and Arcade.
has_omarchy_icons() { command -v omarchy-theme-set-icons >/dev/null 2>&1; }

# A real file where Omarchy links the drawn icon counts as the user's own and
# is never recoloured, so clear one an older install left there.
clear_stale_icon() {
    local link="${ICON_DIR}/${ICON}.svg"
    if [[ -f "${link}" && ! -L "${link}" ]]; then rm -f "${link}"; fi
}

refresh_caches() {
    command -v update-desktop-database >/dev/null && update-desktop-database -q "${APPS_DIR}" || true
    command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t -f "${DATA_DIR}/icons/hicolor" || true
}

if [[ "${1:-}" == "--uninstall" ]]; then
    rm -f "${BIN_DIR}/omaink" "${APPS_DIR}/${APP_ID}.desktop"
    rm -f "${SETS}/papercraft/${ICON}.svg.tpl" "${SETS}/arcade/${ICON}.svg.tpl"
    clear_stale_icon
    # Omarchy drops the drawn icon and its link once no set holds the template.
    if has_omarchy_icons; then omarchy-theme-set-icons; fi
    refresh_caches
    echo "OmaInk removed (notes, settings and state untouched)."
    exit 0
fi

cargo build --release --manifest-path "${ROOT}/Cargo.toml" -p omaink-gtk
desktop-file-validate "${ROOT}/packaging/${APP_ID}.desktop"

install -Dm755 "${ROOT}/target/release/omaink" "${BIN_DIR}/omaink"
install -Dm644 "${ROOT}/packaging/${APP_ID}.desktop" "${APPS_DIR}/${APP_ID}.desktop"

if has_omarchy_icons; then
    install -Dm644 "${ROOT}/packaging/icons/${ICON}.svg.tpl" "${SETS}/papercraft/${ICON}.svg.tpl"
    install -Dm644 "${ROOT}/packaging/icons/${ICON}-arcade.svg.tpl" "${SETS}/arcade/${ICON}.svg.tpl"
    clear_stale_icon
    omarchy-theme-set-icons
else
    # No Omarchy icon sets: the fixed drawing (the template in Tokyo Night).
    # A packaged build ships this in /usr/share/icons instead, beside the
    # templates, so it shows under the Original set too.
    install -Dm644 "${ROOT}/packaging/icons/hicolor/scalable/apps/${ICON}.svg" "${ICON_DIR}/${ICON}.svg"
fi
refresh_caches
echo "OmaInk installed: ${BIN_DIR}/omaink"
