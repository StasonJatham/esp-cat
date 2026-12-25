#!/usr/bin/env bash
set -euo pipefail
if (( $# < 3 )) || [[ $1 != --test && $1 != --example ]]; then
    echo 'Usage: verify.sh --test|--example TARGET TEST_NAME [TEST_NAME ...]' >&2
    exit 2
fi
kind=$1
target=$2
shift 2
for name in "$target" "$@"; do
    [[ $name =~ ^[[:alnum:]_]+(::[[:alnum:]_]+)*$ ]] || exit 2
done
log=$(mktemp "${TMPDIR:?}/esp-cat-tests.XXXXXXXX")
trap 'rm -f "$log"' EXIT
scripts/strict.sh esp-cat-display/scripts/test.sh "$kind" "$target" -- --exact --color never --format pretty "$@" | tee "$log"
for name in "$@"; do
    if [[ $(grep -Fxc "test $name ... ok" "$log") != 2 ]]; then
        echo "Expected $target::$name to pass in both default and debug-api builds" >&2
        exit 1
    fi
done
