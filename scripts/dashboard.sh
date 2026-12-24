#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
dest="$PWD/.tools/releases"
mkdir -p "$dest"
work="$(mktemp -d "$dest/card.XXXXXXXX")"
trap 'rm -rf "$work"' EXIT
(
  cd esp-cat-display
  cargo run --locked --quiet --example dashboard --target "$(rustc -vV | sed -n 's/^host: //p')" -- "$work/clips.js" >"$work/frames.rgba"
)
magick montage -depth 8 -size 48x40 "rgba:$work/frames.rgba" -background none -tile 8x -geometry +0+0 -strip "PNG32:$work/cat.png"
{
  cat "$work/clips.js"
  printf 'const atlas = "data:image/png;base64,'
  openssl base64 -A -in "$work/cat.png"
  printf '";\n'
  cat esp-cat-ha-plugin/dashboard/card.js
} >"$work/esp-cat-card.js"
node --check "$work/esp-cat-card.js"
mv "$work/esp-cat-card.js" "$dest/"
