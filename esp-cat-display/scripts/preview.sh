#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
cargo run -q --example preview --locked --target "${HOST_TRIPLE:-$(rustc -vV | sed -n 's/^host: //p')}" -- "${1:-preview.ppm}" "${2:-work}" "${3:-0}"
