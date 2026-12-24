#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
[[ "$(pwd -P)" == "$root" && "$(git rev-parse --show-toplevel)" == "$root" ]] || exit 1
export ESP_CAT_SCOPED=1 PYTHONDONTWRITEBYTECODE=1
exec "$@"
