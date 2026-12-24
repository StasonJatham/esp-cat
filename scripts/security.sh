#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/.tools:$PATH"
scratch="$(mktemp -d "${TMPDIR:-/tmp}/esp-cat-scan.XXXXXXXX")"
trap 'rm -rf "$scratch"' EXIT

rust_lock=esp-cat-display/Cargo.lock
rust_count=$(grep -c '^\[\[package\]\]$' "$rust_lock")
cargo-audit audit --file "$rust_lock" --json |
    jq -ser --argjson count "$rust_count" '
      if length != 1 then error("Expected one RustSec report") else .[0] end |
      if .lockfile["dependency-count"] != $count or $count == 0 or
         (.database["advisory-count"] | type) != "number" or .database["advisory-count"] <= 0 or
         .settings.ignore != [] or .settings.severity != null or
         .settings.target_arch != [] or .settings.target_os != [] then
        error("RustSec coverage incomplete or filtered")
      elif .vulnerabilities.found != false or .vulnerabilities.count != 0 or
           .vulnerabilities.list != [] then
        error("RustSec findings or invalid report: " + (.vulnerabilities | tostring))
      elif .warnings != {} then
        error("RustSec advisory or malformed report: " + (.warnings | tostring))
      else
        "RustSec: no known vulnerabilities or maintenance warnings in \($count) packages"
      end'

uv_lock=esp-cat-ha-plugin/uv.lock
uv_count=$(awk '/^\[\[package\]\]$/ {n++} /^source = \{ virtual = / {n--} END {print n+0}' "$uv_lock")
: >"$scratch/osv.toml"
osv-scanner scan source --config "$scratch/osv.toml" --all-packages --format json -L "$uv_lock" |
    jq -ser --argjson count "$uv_count" '
      if length != 1 or (.[0].results | length) != 1 then error("Expected one OSV lock report")
      else .[0].results[0] end |
      if .source.type != "lockfile" or (.source.path | endswith("esp-cat-ha-plugin/uv.lock") | not) or
         (.packages | type) != "array" or
         (.packages | length) != $count or $count <= 0 or
         any(.packages[]; .package.ecosystem != "PyPI" or
             (.package.name | type) != "string" or (.package.version | type) != "string") then
        error("OSV coverage incomplete")
      elif any(.packages[]; has("vulnerabilities") and .vulnerabilities != []) then
        error("OSV findings: " + ([.packages[].vulnerabilities[]?.id] | tostring))
      else "OSV: no known vulnerabilities in \($count) packages" end'

mkdir "$scratch/tree"
git ls-files -co --exclude-standard -z |
    tar --no-recursion --null -cf - -T - | tar -xf - -C "$scratch/tree"
printf '[extend]\nuseDefault = true\n' >"$scratch/gitleaks.toml"
gitleaks dir --config "$scratch/gitleaks.toml" --gitleaks-ignore-path /dev/null \
    --ignore-gitleaks-allow --redact --no-banner "$scratch/tree"
