#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
bin="${HA_BIN:-$PWD/esp-cat-ha-plugin/.venv/bin}"
git ls-files --cached --others --exclude-standard -z -- \
    '*.rs' '*.js' '*.mjs' '*.py' '*.pyi' '*.sh' '*.bash' '*.zsh' '*.mk' 'Makefile' '*/Makefile' '.githooks/*' \
    '*.toml' 'pytest.ini' '.pytest.ini' 'mypy.ini' '.mypy.ini' 'tox.ini' 'setup.cfg' '*.x' '*.yaml' '*.yml' |
    "$bin/python" -W error esp-cat-ha-plugin/tools/check_sources.py
