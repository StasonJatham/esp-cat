#!/usr/bin/env bash
set -euo pipefail
log=$(mktemp "${TMPDIR:-/tmp}/esp-cat-check.XXXXXXXX")
trap 'rm -f "$log"' EXIT
"$@" 2>&1 | tee "$log"
if sed -E $'s/\033\[[0-9;]*m//g' "$log" |
    grep -Ei '(^|[[:space:]])(warn(ing)?|error|[a-z_]+warning|fatal error)(\[[^]]+\])?:([^:]|$)|^[[:space:]]*(warn(ing)?|error)([[:space:]]|$)|(^|[[:space:]])[1-9][0-9]* (warnings?|errors?|ignored|skipped|xfailed|xpassed)([[:space:];,]|$)' >&2; then
    echo "Warnings and errors fail validation" >&2
    exit 1
else
    [[ $? == 1 ]]
fi
