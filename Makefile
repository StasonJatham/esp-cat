.DEFAULT_GOAL := help
ifndef ESP_CAT_SCOPED
-include .local.mk
endif

HA_VENV ?= esp-cat-ha-plugin/.venv
HA_BIN := $(abspath $(HA_VENV))/bin
HA_PY := $(HA_BIN)/python
HA_RUFF := $(HA_BIN)/ruff
HA_MYPY := $(HA_BIN)/mypy
HA_SYNC := UV_PROJECT_ENVIRONMENT="$(abspath $(HA_VENV))" uv sync --locked --group calendar

export PYTHONDONTWRITEBYTECODE := 1
override export RUSTDOCFLAGS := -Dwarnings
override export PYTEST_ADDOPTS := -p no:cacheprovider
override export PYTHONWARNINGS := error
HA_SRC := .
HOST_TRIPLE ?= $(shell rustc -vV | sed -n 's/^host: //p')

.PHONY: dashboard release-check policy-test setup labels verify ci sizes comments scope-check source-check security hooks fw-lint preview matrix help ha-venv ha-lint ha-typecheck ha-protocol-test ha-startup-check ha-test ha-check fw-rust-only fw-test fw-build check

help:
	@printf '%s\n' \
		'dashboard         build and check the standalone ESP Cat card' \
		'setup             install locked Python groups and fetch host crates' \
		'labels            regenerate label masks with ESP_CAT_FONT' \
		'ha-venv           install full HA checks including the calendar example' \
		'ha-lint           ruff check + format check' \
		'ha-typecheck      strict mypy on integration, tests and tooling' \
		'ha-protocol-test  pure stdlib protocol/packaging tests' \
		'ha-test           full HA integration pytest suite' \
		'ha-check          all project Python checks' \
		'ha-startup-check  audit upstream dependencies from interpreter startup' \
		'release-check     CI and strict dependency startup before release' \
		'fw-rust-only      enforce Rust-only firmware (no Python on ESP)' \
		'fw-test           firmware host tests' \
		'fw-build          firmware release build (needs WIFI_SSID/HA_IP/WIFI_PASSWORD/PANEL_KEY)' \
		'preview           render esp-cat-display/preview.ppm for both themes' \
		'matrix            render character matrix under display target/' \
		'source-check      enforce comment-free code and file limits' \
		'policy-test       prove the lint and scanner gates reject invalid inputs' \
		'security		  RustSec, OSV and Gitleaks' \
		'hooks		     enable local pre-commit validation' \
		'check		     mandatory source, dependency and host checks' \
		'ci				check plus isolated Xtensa release build'

setup: ha-venv
	cd esp-cat-display && cargo fetch --locked --target "$(HOST_TRIPLE)"

labels:
	cd esp-cat-display && mkdir -p target && cargo clippy --locked --lib --features bake-labels --target "$(HOST_TRIPLE)" --message-format=json-render-diagnostics -- -D warnings > target/labels.json.tmp && \
		cp "$$(jq -er 'select(.reason=="build-script-executed" and (.package_id|contains("#esp-cat@"))).out_dir' target/labels.json.tmp)/labels.raster" build/labels.raster && rm target/labels.json.tmp

ha-venv:
	cd esp-cat-ha-plugin && env -u PYTHONWARNINGS $(HA_SYNC)

ha-lint: source-check
	cd esp-cat-ha-plugin && $(HA_SYNC) --check
	cd esp-cat-ha-plugin && ../scripts/strict.sh $(HA_RUFF) check --no-fix $(HA_SRC)
	cd esp-cat-ha-plugin && ../scripts/strict.sh $(HA_RUFF) format --check $(HA_SRC)

ha-typecheck:
	cd esp-cat-ha-plugin && ../scripts/strict.sh $(HA_MYPY) --config-file pyproject.toml --no-incremental

ha-protocol-test:
	cd esp-cat-ha-plugin && ../scripts/strict.sh $(HA_PY) -W error -m unittest tests.test_protocol tests.test_reactions tests.test_packaging tests.test_director tests.test_widgets tests.test_widget_validation

ha-startup-check:
	cd esp-cat-ha-plugin && ../scripts/strict.sh $(HA_PY) -W error -m tools.strict_pytest --collect-only

ha-test: ha-lint ha-typecheck
	cd esp-cat-ha-plugin && ../scripts/strict.sh $(HA_PY) -W error -m tools.strict_pytest

ha-check: ha-test ha-protocol-test

sizes comments: source-check

scope-check:
	@for file in AGENTS.md esp-cat-display/AGENTS.md esp-cat-ha-plugin/AGENTS.md; do \
		grep -Fxq '**Every deployment requires live verification on both Home Assistant and the physical ESP Cat display with real data, real load and measured performance.**' "$$file" || { echo "Missing live release policy in $$file" >&2; exit 1; }; \
	done
	@for file in AGENTS.md esp-cat-display/AGENTS.md esp-cat-ha-plugin/AGENTS.md CLAUDE.md; do \
		head -n 3 "$$file" | grep -Fxq '**MANDATORY — Work only in the current esp-cat checkout. This applies to every agent and subagent.**' || { echo "Missing project boundary in $$file" >&2; exit 1; }; \
	done
	@test -x scripts/agent.sh && bash -n scripts/agent.sh

source-check: scope-check
	HA_BIN="$(HA_BIN)" scripts/source-policy.sh

security:
	scripts/security.sh

hooks:
	git config --local core.hooksPath .githooks

fw-rust-only:
	esp-cat-display/scripts/rust-only.sh

fw-lint: fw-rust-only source-check
	cd esp-cat-display && cargo fmt --all -- --check
	cd esp-cat-display && ../scripts/strict.sh cargo clippy --locked --workspace --all-targets --target "$(HOST_TRIPLE)" -- -D warnings
	cd esp-cat-display && ../scripts/strict.sh cargo clippy --locked --workspace --all-targets --target "$(HOST_TRIPLE)" --features debug-api -- -D warnings

fw-test: fw-lint
	scripts/strict.sh esp-cat-display/scripts/test.sh

fw-build: fw-rust-only source-check
	scripts/strict.sh esp-cat-display/scripts/build.sh

preview:
	esp-cat-display/scripts/preview.sh

matrix:
	cd esp-cat-display && cargo run --locked --target "$$(rustc -vV | sed -n 's/^host: //p')" --example character_matrix -- target/matrix

policy-test:
	HA_BIN="$(HA_BIN)" scripts/policy-test.sh

verify: policy-test source-check fw-rust-only ha-check fw-test security

check:
	scripts/strict.sh $(MAKE) verify

CI_PANEL_KEY := offline-panel-canary-017d60a24c512418
dashboard:
	scripts/dashboard.sh
	node --test esp-cat-ha-plugin/dashboard/card.test.mjs

release-check: ci ha-startup-check dashboard

ci: check
	$(MAKE) fw-build ESP_CAT_DEBUG_API=1 CARGO_TARGET_DIR="$(CURDIR)/esp-cat-display/target/ci" WIFI_SSID=offline HA_IP=192.0.2.1 HA_PORT=8123 WIFI_PASSWORD=offline-build PANEL_KEY=$(CI_PANEL_KEY)
	$(MAKE) fw-build ESP_CAT_DEBUG_API=0 CARGO_TARGET_DIR="$(CURDIR)/esp-cat-display/target/ci" WIFI_SSID=offline HA_IP=192.0.2.1 HA_PORT=8123 WIFI_PASSWORD=offline-build PANEL_KEY=$(CI_PANEL_KEY)
	@status=0; LC_ALL=C grep -aFq -e '$(CI_PANEL_KEY)' -e 'heap_free_bytes' -e 'Replay draw ' esp-cat-display/target/ci/xtensa-esp32s3-none-elf/release/esp-cat || status=$$?; \
	  test "$$status" = 1 || { echo "Production firmware contains a panel key or debug instrumentation, or could not be inspected"; exit 1; }
