#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"

if [[ -n "${ESP_CAT_OTA_KEY_FILE:-}${ESP_CAT_OTA_PUB_FILE:-}" ]]; then
    echo 'Use the dual-slot provisioning procedure in docs/ota/README.md for OTA builds.' >&2
    exit 1
fi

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
