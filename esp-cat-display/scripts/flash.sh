#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"

"$ROOT/scripts/build.sh"
unset WIFI_PASSWORD PANEL_KEY
if [ -n "$RUST_ROOT" ] && [ -x "$RUST_ROOT/rustc/bin/espflash" ]; then
    ESPFLASH="$RUST_ROOT/rustc/bin/espflash"
else
    ESPFLASH="$(command -v espflash)"
fi
ELF="$CARGO_TARGET_DIR/xtensa-esp32s3-none-elf/release/esp-cat"
if [ -n "${PORT:-}" ]; then
    exec "$ESPFLASH" flash --chip esp32s3 --port "$PORT" "$ELF" "${@}"
fi
exec "$ESPFLASH" flash --chip esp32s3 "$ELF" "${@}"
