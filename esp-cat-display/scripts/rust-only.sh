#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
bad="$(find . -path ./target -prune -o -type l -print -o -type f ! \( \
    -name '*.rs' -o -name '*.md' -o -name .DS_Store -o -name .gitignore \
    -o -path './compat/paste/Cargo.toml' -o -path './compat/serde_yaml/Cargo.toml' -o -path './Cargo.toml' -o -path './Cargo.lock' -o -path './.cargo/config.toml' \
    -o -path './cat/*.json' -o -path './docs/*.png' -o -path './panel.x' -o -path './build/labels.raster' \
    -o -path './preview.ppm' -o -path './scripts/build.sh' -o -path './scripts/env.sh' \
    -o -path './scripts/flash.sh' -o -path './scripts/logs.sh' -o -path './scripts/preview.sh' \
    -o -path './scripts/rust-only.sh' -o -path './scripts/test.sh' \) -print)"
if [[ -n "$bad" ]]; then
    printf 'Unexpected file in Rust-only firmware:\n%s\n' "$bad" >&2
    exit 1
fi
find . -path ./target -prune -o -type f ! -path ./scripts/rust-only.sh \
    \( -name '*.rs' -o -name '*.toml' -o -name '*.sh' \) -print0 |
    xargs -0 awk '
    FNR == 1 { previous = "" }
    /^[[:space:]]*\/\// { next }
    FILENAME !~ /\.rs$/ && /^[[:space:]]*#/ && !/^#!/ { next }
    {
        line = tolower($0)
        if (FILENAME ~ /\.rs$/) sub(/\/\/.*/, "", line)
        if (line ~ /^[[:space:]]*$/) next
        code = previous " " line
        previous = line
        foreign = line ~ /pyo3|python|pytest|pip3?[[:space:]]+install|rustc-link-lib|command[[:space:]]*::[[:space:]]*new/
        if (FILENAME ~ /\.rs$/) {
            foreign = foreign || code ~ /(^|[^[:alnum:]_])extern[[:space:]]*["{]/
            foreign = foreign || code ~ /(^|[^[:alnum:]_])extern[[:space:]]+fn[[:space:]]/
            foreign = foreign || code ~ /(\[|,)[[:space:]]*link(_name|_ordinal)?[[:space:]]*[(=]/
            foreign = foreign || code ~ /(^|[^[:alnum:]_])cc[[:space:]]*::[[:space:]]*build/
        }
        if (foreign) {
            print FILENAME ":" FNR ": foreign runtime, ABI or external code generation"
            failed = 1
            previous = ""
        }
    }
    END { exit failed }'
