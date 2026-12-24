#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
skill=.agents/skills/esp-cat-extension/SKILL.md
grep -Eo '`[[:alnum:]_./-]+\.(rs|py|json)`' "$skill" | tr -d '`' |
    while IFS= read -r path; do
        case "$path" in
            *.py) root=esp-cat-ha-plugin/custom_components/esp_cat ;;
            *) root=esp-cat-display ;;
        esac
        test -f "$root/$path" || {
            echo "Stale reference in $skill: $path" >&2
            exit 1
        }
    done
bin="${HA_BIN:-$PWD/esp-cat-ha-plugin/.venv/bin}"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/esp-cat-policy.XXXXXXXX")"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp"/{scripts,.tools,esp-cat-display/scripts,esp-cat-ha-plugin/tools}
export HA_BIN="$bin"
cp esp-cat-ha-plugin/tools/check_sources.py "$tmp/esp-cat-ha-plugin/tools/"
cp scripts/{source-policy,strict,security}.sh "$tmp/scripts/"
cp esp-cat-display/scripts/rust-only.sh "$tmp/esp-cat-display/scripts/"
cp esp-cat-ha-plugin/pyproject.toml "$tmp/"
mkdir "$tmp/probe"
{
    printf '[package]\nname = "policy-probe"\nversion = "0.0.0"\nedition = "2024"\n[lib]\npath = "lib.rs"\n'
    awk '/^\[/{active = /^\[workspace\.lints\./} active {sub(/workspace\./, ""); print}' esp-cat-display/Cargo.toml
} >"$tmp/probe/Cargo.toml"
cd "$tmp"
git init -q
reject() {
    local expected="$1"
    shift
    if "$@" >"$tmp/result" 2>&1 || ! grep -Fq "$expected" "$tmp/result"; then
        echo "Expected rejection matching '$expected' from $1" >&2
        exit 1
    fi
    rm "$tmp/result"
}

printf 'def probe(x):\n    return x\n' > probe.py
reject 'no-untyped-def' "$bin/mypy" --config-file pyproject.toml probe.py
printf 'import random\n\nrandom.random()\n' >probe.py
reject 'S311' "$bin/ruff" check --no-fix probe.py
printf 'pub unsafe fn probe() {}\n' >probe/lib.rs
reject 'declaration of an' cargo check --offline --manifest-path probe/Cargo.toml
printf 'pub fn probe() { let unused = 1; }\n' >probe/lib.rs
reject 'unused variable' cargo check --offline --manifest-path probe/Cargo.toml

printf 'pub fn f() { todo!() }\n' >probe/lib.rs
reject 'todo!' cargo clippy --offline --manifest-path probe/Cargo.toml
printf 'def test_probe() -> None:\n    import warnings\n    warnings.warn("probe", RuntimeWarning)\n' >test_warning.py
reject 'RuntimeWarning: probe' env PYTEST_DISABLE_PLUGIN_AUTOLOAD=1 "$bin/python" -m pytest -p asyncio -q test_warning.py
rm test_warning.py
rm -rf probe
scripts/strict.sh true
scripts/strict.sh printf 'python -W error::UserWarning -W error -m pytest\n'
reject 'Warnings and errors' scripts/strict.sh printf 'WARN invalid dependency\n'
reject 'Warnings and errors' scripts/strict.sh printf 'ERROR invalid input\n'
printf '#![allow(dead_code)]\n' >bad.rs
reject 'local lint suppression' scripts/source-policy.sh
printf '#[cfg_attr(test, expect(unused))]\n' >bad.rs
reject 'local lint suppression' scripts/source-policy.sh
rm bad.rs
printf 'import warnings\nwarnings.simplefilter("ignore")\n' >bad.py
reject 'local warning filters' scripts/source-policy.sh
rm bad.py
printf '[package]\nname = "bad"\n' >Cargo.toml
reject 'must inherit workspace lints' scripts/source-policy.sh
rm Cargo.toml
reject 'Warnings and errors' scripts/strict.sh printf 'warning[unused]: probe\n'
reject 'Warnings and errors' scripts/strict.sh printf 'probe.py:4: UserWarning: probe\n'
reject 'Warnings and errors' scripts/strict.sh printf '\033[33mwarning\033[0m: probe\n'

mkdir -p nested/target
awk 'BEGIN {for (i=0;i<800;i++) print "pass"}' > nested/target/test.py
scripts/source-policy.sh
printf 'pass' >> nested/target/test.py
reject 'exceeds 800' scripts/source-policy.sh
rm nested/target/test.py
printf '%s\n' '#[test]' 'fn good() { let _ = r#"// /* */"#; }' >good.rs
printf '%s\n' 'url = "https://example.org/#anchor"' 'n = 8 // 2' >good.py
printf '%s\n' '#!/bin/sh' 'echo "# literal"' >good.sh
scripts/source-policy.sh
reject_comment() {
    printf '%s\n' "$2" >"$1"
    reject "$1:1: comments prohibited" scripts/source-policy.sh
    rm "$1"
}
reject_comment bad.rs 'fn f() {} // inline'
reject_comment bad.rs '/* block */'
reject_comment bad.rs '/// documentation'
reject_comment bad.rs '#[doc = "hidden documentation"]'
reject_comment bad.py 'x = 1  # inline'
reject_comment bad.py '"""documentation"""'
reject_comment bad.pyi '# stub'
reject_comment bad.sh 'true # shell'
reject_comment Makefile 'x=y# make'
reject_comment bad.toml 'x = 2 # config'
reject_comment bad.yaml '# config'
reject_comment bad.x '/* linker */'
esp-cat-display/scripts/rust-only.sh
touch esp-cat-display/foreign.c
reject 'foreign.c' esp-cat-display/scripts/rust-only.sh
rm esp-cat-display/foreign.c
printf 'extern\n"system" {}\n' >esp-cat-display/probe.rs
reject 'foreign runtime' esp-cat-display/scripts/rust-only.sh
rm esp-cat-display/probe.rs

printf '[[package]]\n' >esp-cat-display/Cargo.lock
printf '[[package]]\n' >esp-cat-ha-plugin/uv.lock
printf '#!/bin/sh\ncat rust.json\n' >.tools/cargo-audit
printf '#!/bin/sh\ncat osv.json\n' >.tools/osv-scanner
chmod +x .tools/*
cat >rust.json <<'JSON'
{"lockfile":{"dependency-count":1},"database":{"advisory-count":1},
 "settings":{"ignore":[],"severity":null,"target_arch":[],"target_os":[]},
 "vulnerabilities":{"found":false,"count":0,"list":[]},"warnings":{}}
JSON
cat >osv.json <<'JSON'
{"results":[{"source":{"type":"lockfile","path":"esp-cat-ha-plugin/uv.lock"},"packages":[{"package":{"ecosystem":"PyPI","name":"demo","version":"1"}}]}]}
JSON
scripts/security.sh > /dev/null
cp rust.json clean.json
jq '.vulnerabilities.list = [{"id":"probe"}]' clean.json > rust.json
reject 'RustSec findings' scripts/security.sh
jq '.warnings.unmaintained = [{"kind":"unmaintained","advisory":{"informational":"unmaintained"}}]' clean.json > rust.json
reject 'RustSec advisory' scripts/security.sh
mv clean.json rust.json
cp osv.json clean.json
jq '.results[0].packages[0].vulnerabilities = [{"id":"probe"}]' clean.json > osv.json
reject 'OSV findings' scripts/security.sh
jq '.results[0].packages = []' clean.json > osv.json
reject 'OSV coverage incomplete' scripts/security.sh
echo 'Policy negative controls passed'
