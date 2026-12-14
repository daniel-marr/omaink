#!/usr/bin/env bash
# Build from this checkout and install for the current user (no root):
#
#   packaging/install-local.sh              build + install
#   packaging/install-local.sh --uninstall  remove it again
#
# The binary installs itself (`omaink --install`): ~/.local/bin/omaink, the
# launcher entry, and the launcher icon (themed on Omarchy). Notes, settings
# and app state are never touched.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ "${1:-}" == "--uninstall" ]]; then
    if command -v omaink >/dev/null; then exec omaink --uninstall; fi
    exec "${HOME}/.local/bin/omaink" --uninstall
fi

cargo build --release --locked --manifest-path "${ROOT}/Cargo.toml" -p omaink-gtk
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "${ROOT}/packaging/co.think3.OmaInk.desktop"
fi
"${ROOT}/target/release/omaink" --install
