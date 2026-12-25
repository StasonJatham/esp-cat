#!/usr/bin/env bash
set +x
set -euo pipefail
umask 077
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"

: "${WIFI_PASSWORD:?export WIFI_PASSWORD before building}"
: "${PANEL_KEY:?export PANEL_KEY before building}"

if [[ "$PANEL_KEY" == *$'\r'* || "$PANEL_KEY" == *$'\n'* || "$PANEL_KEY" != "${PANEL_KEY#[[:space:]]}" || "$PANEL_KEY" != "${PANEL_KEY%[[:space:]]}" ]]; then
    echo 'error: invalid panel key whitespace' >&2
    exit 1
fi
if [ "${#PANEL_KEY}" -lt 16 ]; then
    printf 'error: PANEL_KEY is shorter than 16 characters; use a long random key (see ../docs/security.md)\n' >&2
    exit 1
fi

export -n WIFI_PASSWORD PANEL_KEY
private="$(mktemp -d "${TMPDIR:-/tmp}/esp-cat-keys.XXXXXXXX")"
trap 'rm -rf "$private"' EXIT
export ESP_CAT_WIFI_FILE="$private/wifi"
export ESP_CAT_KEY_DIGEST="$private/verifier"
printf '%s' "$WIFI_PASSWORD" >"$ESP_CAT_WIFI_FILE"
printf '%s' "$PANEL_KEY" | openssl dgst -sha256 -binary >"$ESP_CAT_KEY_DIGEST"
unset WIFI_PASSWORD PANEL_KEY

if [ -z "${CARGO_TARGET_XTENSA_ESP32S3_NONE_ELF_LINKER:-}" ]; then
    LINKER=""
    for tools in "${ESP_IDF_TOOLS_PATH:-}" "${IDF_TOOLS_PATH:-}"; do
        [ -n "$tools" ] || continue
        [ -d "$tools" ] || continue
        LINKER="$(find "$tools" -path '*/bin/xtensa-esp32s3-elf-gcc' 2>/dev/null | head -1 || true)"
        if [ -n "$LINKER" ]; then
            break
        fi
    done
    if [ -z "$LINKER" ]; then
        LINKER="$(command -v xtensa-esp32s3-elf-gcc || true)"
    fi
    if [ -z "$LINKER" ]; then
        cat >&2 <<'EOF'
error: xtensa-esp32s3-elf-gcc not found.
Set CARGO_TARGET_XTENSA_ESP32S3_NONE_ELF_LINKER=/path/to/xtensa-esp32s3-elf-gcc,
set ESP_IDF_TOOLS_PATH or IDF_TOOLS_PATH to the ESP-IDF tools directory,
or add the Xtensa GCC bin directory to PATH.
EOF
        exit 1
    fi
    export CARGO_TARGET_XTENSA_ESP32S3_NONE_ELF_LINKER="$LINKER"
fi

if [[ "$("$CARGO_TARGET_XTENSA_ESP32S3_NONE_ELF_LINKER" --version)" != *"esp-15.2.0_20251204"* ]]; then
    echo "Expected Xtensa GCC esp-15.2.0_20251204. See esp-cat-display/README.md." >&2
    exit 1
fi
cd "$ROOT"
if [[ -n "$RUST_ROOT" ]]; then
    export PATH="$RUST_ROOT/cargo/bin:$RUST_ROOT/rustc/bin:$PATH"
    export RUSTC="$RUST_ROOT/rustc/bin/rustc"
elif command -v rustup >/dev/null; then
    export RUSTUP_TOOLCHAIN=esp
fi
if [[ "$("${RUSTC:-rustc}" -V)" != "rustc 1.100.0-nightly (860c29730 2026-11-16) (1.100.0.0)" ]]; then
    echo 'Expected Espressif Rust 1.100.0.0. See esp-cat-display/README.md.' >&2
    exit 1
fi
if [ "${ESP_CAT_DEBUG_API:-0}" = "1" ]; then
    FEATURES="firmware,debug-api"
else
    FEATURES="firmware"
fi
if [ "${ESP_CAT_ROOM_WINDOWS:-0}" = "1" ]; then
    FEATURES="$FEATURES,experimental-room-windows"
fi
sysroot="$("${RUSTC:-rustc}" --print sysroot)"
maps="$(jq -cn --arg root "$ROOT" --arg cargo "${CARGO_HOME:-$HOME/.cargo}" --arg sdk "$sysroot" \
    '["--remap-path-prefix=\($root)=/esp-cat",
      "--remap-path-prefix=\($cargo)/registry=/cargo/registry",
      "--remap-path-prefix=\($sdk)/lib/rustlib/src/rust=/rust"]')"
cargo --config "target.xtensa-esp32s3-none-elf.rustflags=$maps" \
    build --locked --release --features "$FEATURES" -Z build-std=core,alloc "$@"
