#!/usr/bin/env bash
# Refresh vendor/omarchy-ui from an omarchy-ui checkout. See vendor/omarchy-ui/VENDORED.md.
#   vendor/update-omarchy-ui.sh /path/to/omarchy-ui
set -euo pipefail
SRC="$(cd "${1:?usage: $0 /path/to/omarchy-ui}" && pwd)"
D="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/omarchy-ui"
REV="$(git -C "$SRC" rev-parse HEAD)"
DATE="$(git -C "$SRC" show -s --format=%cs HEAD)"

# OmaInk's own files survive the refresh.
KEEP="$(mktemp -d)"
trap 'rm -rf "$KEEP"' EXIT
cp "$D/Cargo.toml" "$KEEP/root.toml"
cp "$D/VENDORED.md" "$KEEP/VENDORED.md"
cp "$D/gtk/rust/omarchy-gtk/Cargo.toml" "$KEEP/gtk.toml"
cp "$D/gtk/rust/omarchy-gtk/build.rs" "$KEEP/build.rs"

rm -rf "$D"
for p in LICENSE crates/omarchy-theme/Cargo.toml crates/omarchy-theme/src \
         crates/omarchy-theme-ffi/Cargo.toml crates/omarchy-theme-ffi/src crates/omarchy-theme-ffi/include \
         qt/qml/Omarchy/Theme/Strings.js gtk/src gtk/rust/omarchy-gtk/src; do
    mkdir -p "$D/$(dirname "$p")"
    cp -r "$SRC/$p" "$D/$p"
done
rm -f "$D/crates/omarchy-theme/src/main.rs"

cp "$KEEP/root.toml" "$D/Cargo.toml"
cp "$KEEP/gtk.toml" "$D/gtk/rust/omarchy-gtk/Cargo.toml"
cp "$KEEP/build.rs" "$D/gtk/rust/omarchy-gtk/build.rs"
cp "$KEEP/VENDORED.md" "$D/VENDORED.md"

# Changes 3-5 (VENDORED.md).
sed -i 's/^mod ffi_manual;/use omarchy_theme_ffi as _; \/\/ OmaInk: links libomarchy-theme'"'"'s C symbols in.\nmod ffi_manual;/' \
    "$D/gtk/rust/omarchy-gtk/src/lib.rs"
sed -i 's/crate-type = \["cdylib"\]/crate-type = ["rlib"]/' "$D/crates/omarchy-theme-ffi/Cargo.toml"
python3 - "$D/crates/omarchy-theme/Cargo.toml" <<'PY'
import re, sys, pathlib
p = pathlib.Path(sys.argv[1])
p.write_text(re.sub(r'\n\[\[bin\]\]\nname = "omarchy-theme"\npath = "src/main.rs"\n', '\n', p.read_text()))
PY
grep -q 'use omarchy_theme_ffi as _;' "$D/gtk/rust/omarchy-gtk/src/lib.rs" || { echo "lib.rs patch failed" >&2; exit 1; }

sed -i "s/^- \*\*Commit:\*\* .*/- **Commit:** \`$REV\` ($DATE)/" "$D/VENDORED.md"
echo "vendor/omarchy-ui now at $REV ($DATE)"
