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
magick montage -depth 8 -size 48x46 "rgba:$work/frames.rgba" -background none -tile 8x -geometry +0+0 -strip "$work/cat.png"
magick "$work/cat.png" -strip -define webp:lossless=true -quality 100 "$work/cat.webp"
magick compare -metric AE "$work/cat.png" "$work/cat.webp" null: 2>"$work/error" || {
  cat "$work/error" >&2
  exit 1
}
{
  sed 's/, /,/g' "$work/clips.js"
  printf 'const atlas = "data:image/webp;base64,'
  openssl base64 -A -in "$work/cat.webp"
  printf '";\n'
  cat esp-cat-ha-plugin/dashboard/card.js
} >"$work/esp-cat-card.js"
node --check "$work/esp-cat-card.js"
mv "$work/esp-cat-card.js" "$dest/"
