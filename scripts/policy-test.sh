#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
skill=.agents/skills/esp-cat-extension/SKILL.md
test "$skill" -ef .opencode/skills/esp-cat-extension/SKILL.md || {
    echo 'Codex and OpenCode must use the same ESP Cat skill' >&2
    exit 1
}
check_skill() {
    local file="$1" path root kind target
    grep -Fxq 'name: esp-cat-extension' "$file" || return 1
    grep -Eo '`[[:alnum:]_./-]+\.(rs|py|json|js|mjs|md)`' "$file" | tr -d '`' |
        while IFS= read -r path; do
            case "$path" in
                *.py) root=esp-cat-ha-plugin/custom_components/esp_cat ;;
                *.js|*.mjs) root=esp-cat-ha-plugin/dashboard ;;
                docs/*) root=. ;;
                *) root=esp-cat-display ;;
            esac
            test -f "$root/$path" || { echo "Stale skill path: $path" >&2; exit 1; }
        done || return 1
    grep -Eo -- '--(test|example) [[:alnum:]_-]+|scripts/agent.sh make [[:alnum:]_-]+' "$file" |
        sed 's|scripts/agent.sh make |make |' |
        while read -r kind target; do
            case "$kind" in
                --test) test -f "esp-cat-display/tests/$target.rs" ;;
                --example) test -f "esp-cat-display/examples/$target.rs" ;;
                make) grep -Eq "^$target:" Makefile ;;
            esac || { echo "Stale skill target: $target" >&2; exit 1; }
        done
}
check_skill "$skill"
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
reject() {
    local expected="$1"
    shift
    if "$@" >"$tmp/result" 2>&1 || ! grep -Fq "$expected" "$tmp/result"; then
        echo "Expected rejection matching '$expected' from $1" >&2
        exit 1
    fi
    rm "$tmp/result"
}

sed 's/card.test.mjs/missing.mjs/' "$skill" >"$tmp/bad-skill.md"
reject 'Stale skill path: missing.mjs' check_skill "$tmp/bad-skill.md"
sed 's/--test panel/--test missing/' "$skill" >"$tmp/bad-skill.md"
reject 'Stale skill target: missing' check_skill "$tmp/bad-skill.md"
sed 's/make dashboard/make absent/' "$skill" >"$tmp/bad-skill.md"
reject 'Stale skill target: absent' check_skill "$tmp/bad-skill.md"
cd "$tmp"
git init -q
cp pyproject.toml original
sed 's/filterwarnings = .*/filterwarnings = ["ignore"]/' original >pyproject.toml
reject 'pytest must enforce' scripts/source-policy.sh
sed '/^\[tool.mypy\]/,$s/^strict = true/strict = false/' original >pyproject.toml
reject 'mypy must check' scripts/source-policy.sh
sed 's/"ANN", //' original >pyproject.toml
reject 'Ruff must enforce' scripts/source-policy.sh
sed 's/follow_untyped_imports = true/ignore_errors = true/' original >pyproject.toml
reject 'mypy must check' scripts/source-policy.sh
sed '/^\[tool.mypy\]/a\
disallow_untyped_defs = false
' original >pyproject.toml
reject 'mypy must check' scripts/source-policy.sh
sed '/^\[tool.ruff.lint\]/a\
extend-ignore = ["ANN"]
' original >pyproject.toml
reject 'Ruff must enforce' scripts/source-policy.sh
sed '/^\[tool.pytest.ini_options\]/a\
addopts = "-W ignore"
' original >pyproject.toml
reject 'pytest must enforce' scripts/source-policy.sh
mv original pyproject.toml
printf '[pytest]\naddopts = -W ignore\n' >pytest.ini
reject 'central pyproject.toml' scripts/source-policy.sh
rm pytest.ini
printf 'lint.ignore = ["ANN"]\n' >.ruff.toml
reject 'central pyproject.toml' scripts/source-policy.sh
rm .ruff.toml
printf '[workspace.lints.rust]\nwarnings = "allow"\nunsafe_code = "forbid"\n' >Cargo.toml
reject 'workspace must deny' scripts/source-policy.sh
sed 's/"allow"/"deny"/' Cargo.toml >strong.toml
mv strong.toml Cargo.toml
reject 'workspace must enforce Clippy' scripts/source-policy.sh
rm Cargo.toml
printf 'def probe(x):\n    return x\n' > probe.py
reject 'no-untyped-def' "$bin/mypy" --config-file pyproject.toml probe.py
printf 'import random\n\nrandom.random()\n' >probe.py
reject 'S311' "$bin/ruff" check --no-fix probe.py
printf 'pub unsafe fn probe() {}\n' >probe/lib.rs
reject 'declaration of an' cargo check --offline --manifest-path probe/Cargo.toml
printf 'pub fn probe() { let unused = 1; }\n' >probe/lib.rs
reject 'unused variable' cargo check --offline --manifest-path probe/Cargo.toml

printf 'pub fn f() { let _ = "1".parse::<u32>(); }\n' >probe/lib.rs
reject 'non-binding' cargo clippy --offline --manifest-path probe/Cargo.toml
printf 'pub fn f() { todo!() }\n' >probe/lib.rs
reject 'todo!' cargo clippy --offline --manifest-path probe/Cargo.toml
printf 'def test_probe() -> None:\n    import warnings\n    warnings.warn("probe", RuntimeWarning)\n' >test_warning.py
reject 'RuntimeWarning: probe' env PYTEST_DISABLE_PLUGIN_AUTOLOAD=1 "$bin/python" -m pytest -p asyncio -q test_warning.py
rm test_warning.py
rm -rf probe
scripts/strict.sh true
scripts/strict.sh printf 'python -W error::UserWarning -W error -m pytest\n'
reject 'Warnings and errors' scripts/strict.sh printf '1 passed, 1 warning in 0.1s\n'
reject 'Warnings and errors' scripts/strict.sh printf 'test result: ok. 1 passed; 1 ignored;\n'
reject 'Warnings and errors' scripts/strict.sh printf '1 xpassed in 0.1s\n'
reject 'Warnings and errors' scripts/strict.sh printf 'WARN invalid dependency\n'
reject 'Warnings and errors' scripts/strict.sh printf 'ERROR invalid input\n'
printf '#![allow(dead_code)]\n' >bad.rs
reject 'local lint suppression' scripts/source-policy.sh
printf '#[warn(unused_must_use)]\n' >bad.rs
reject 'local lint suppression' scripts/source-policy.sh
printf '#[cfg_attr(test, expect(unused))]\n' >bad.rs
reject 'local lint suppression' scripts/source-policy.sh
rm bad.rs
printf 'import warnings\nwarnings.simplefilter("ignore")\n' >bad.py
reject 'local warning filters' scripts/source-policy.sh
printf 'from warnings import simplefilter as silence\nsilence("ignore")\n' >bad.py
reject 'local warning filters' scripts/source-policy.sh
printf '@pytest.mark.xfail\ndef test_bad() -> None: pass\n' >bad.py
reject 'disabled tests' scripts/source-policy.sh
rm bad.py
printf '#[test]\n#[ignore]\nfn bad() {}\n' >bad.rs
reject 'disabled tests' scripts/source-policy.sh
rm bad.rs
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
