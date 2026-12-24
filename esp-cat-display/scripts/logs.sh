#!/usr/bin/env bash
set +x
set -euo pipefail
: "${PANEL_KEY:?export PANEL_KEY before fetching logs}"
HOST="${PANEL_HOST:?export PANEL_HOST as panel-address:8080}"
export -n PANEL_KEY
[[ "$PANEL_KEY" != *$'\r'* && "$PANEL_KEY" != *$'\n'* ]] || exit 1
printf 'X-Panel-Key: %s\n' "$PANEL_KEY" | curl -q --noproxy '*' -fsS -H @- "http://${HOST}/logs?level=${1:-debug}"
printf '\n'
