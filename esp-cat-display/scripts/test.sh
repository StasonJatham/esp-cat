#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
HOST_TRIPLE="${HOST_TRIPLE:-$(rustc -vV | sed -n 's/^host: //p')}"
if [ -z "$HOST_TRIPLE" ]; then
    echo "error: could not determine host target triple; set HOST_TRIPLE" >&2
    exit 1
fi
cd "$ROOT"
cargo test --locked --workspace --target "$HOST_TRIPLE" "$@"
cargo test --locked --features debug-api --target "$HOST_TRIPLE" "$@"
