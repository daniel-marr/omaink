#!/usr/bin/env bash
# OmaInk one-line installer (per user, no root for OmaInk itself):
#
#   curl -fsSL https://raw.githubusercontent.com/daniel-marr/omarchy-app-omaink/main/install.sh | bash
#
# Downloads the latest release binary, checks its SHA-256, and lets it install
# itself (`omaink --install`): ~/.local/bin/omaink, the launcher entry and the
# launcher icon (themed on Omarchy). GTK 4, libadwaita and json-glib come from
# the system; on Arch/Omarchy missing ones are installed with pacman (sudo).
#
# Options (environment):
#   OMAINK_VERSION=v0.1.0   install that release tag instead of the latest
#
# Uninstall:  omaink --uninstall   (notes, settings and state are kept)
set -euo pipefail

REPO="daniel-marr/omarchy-app-omaink"
ASSET="omaink-x86_64-linux"

say() { printf '\033[1m%s\033[0m\n' "$*"; }
die() { printf 'omaink install: %s\n' "$*" >&2; exit 1; }

[[ "$(uname -s)" == Linux ]] || die "OmaInk runs on Linux (Wayland) only."
[[ "$(uname -m)" == x86_64 ]] || die "release builds are x86_64 only; build from source on $(uname -m) (see README)."
command -v curl >/dev/null || die "curl is required."

# System libraries the binary links against.
DEPS=(gtk4 libadwaita json-glib)
if command -v pacman >/dev/null; then
    missing=()
    for p in "${DEPS[@]}"; do pacman -Qq "$p" >/dev/null 2>&1 || missing+=("$p"); done
    if ((${#missing[@]})); then
        say "Installing system libraries: ${missing[*]}"
        sudo pacman -S --needed --noconfirm "${missing[@]}"
    fi
else
    say "Not an Arch-based system: make sure GTK 4.18+, libadwaita 1.6+ and json-glib are installed."
fi

if [[ -n "${OMAINK_VERSION:-}" ]]; then
    base="https://github.com/${REPO}/releases/download/${OMAINK_VERSION}"
else
    base="https://github.com/${REPO}/releases/latest/download"
fi

base="${OMAINK_BASE_URL:-$base}" # testing: a local mirror (file://…)
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
say "Downloading OmaInk ${OMAINK_VERSION:-(latest)}"
curl -fL --progress-bar -o "$tmp/$ASSET" "$base/$ASSET" || die "download failed: $base/$ASSET"
curl -fsSL -o "$tmp/$ASSET.sha256" "$base/$ASSET.sha256" || die "checksum download failed"
(cd "$tmp" && sha256sum -c --quiet "$ASSET.sha256") || die "checksum mismatch; not installing."
chmod +x "$tmp/$ASSET"

"$tmp/$ASSET" --install
say "Done. Open OmaInk from the app launcher, or run: omaink"
