# ESP Cat quality policy

Run commands from the repository root. Follow the [host setup](../README.md#local-development). Install jq, [Gitleaks 8.30.1](https://github.com/gitleaks/gitleaks/releases/tag/v8.30.1), [OSV-Scanner 2.8.1](https://github.com/google/osv-scanner/releases/tag/v2.8.1) and `cargo install cargo-audit --version 0.23.0 --locked`. Scanners can be on PATH or in the ignored .tools directory. This checkout was tested with Rust 1.96, cargo-audit 0.23.0 and OSV-Scanner 2.8.1. The advisory checks need network access.

- `make ha-venv` synchronizes the locked test environment including the optional calendar group required for full type checking. For plugin-only tests, use `uv sync --locked` in esp-cat-ha-plugin. `make hooks` enables the local pre-commit hook in this checkout.
- `make check` is the required host gate. It runs format, lint, type, unit, integration, policy, dependency and secret checks. Stage all intended source edits before committing. The hook rejects partially staged source edits and runs `make release-check`. It needs the local Xtensa toolchain.
- `make ci` also builds isolated ESP32-S3 releases with and without the debug API, using dummy credentials in `esp-cat-display/target/ci`. The non-debug build runs last. Never flash either test build. Use `make fw-build` with private production settings for a deployable build.
- `make security` runs the dependency and secret scans alone. The code checks run under `make fw-lint` and `make ha-lint`.
- `make policy-test` runs offline negative controls in a disposable Git repository. The checks must reject untyped functions, unsafe Rust, unused variables, insecure randomness, warnings, oversized files, foreign firmware sources, inconsistent RustSec reports and incomplete or vulnerable OSV reports. These checks also run in `make check`.
- Run `make release-check` before publishing. It requires both `make ci` and `make ha-startup-check`. The startup check applies interpreter-wide warning errors before third-party pytest plugins load. The pinned test harness has five accepted upstream deprecations. Home Assistant 2026.10.4 subclasses aiohttp’s application once and backoff 2.2.1 calls a deprecated asyncio API at four sites. Before collection, tools/strict_pytest.py verifies the exact category, package path, line, message and count for those two dependency imports. Changed, missing or additional warnings fail. Remove each assertion when its upstream fix is available. The project and test suite run with warning errors throughout.

Unexpected ESP Cat logs at WARNING or higher fail pytest. Failure-path tests must declare the logger module, severity, message prefix and exact count with the expected_log marker. Missing diagnostics fail too. This check covers plugin logs separately from interpreter warnings and third-party HA logs.

The source gate rejects secondary Python lint and test configurations, mypy overrides outside the typed HA test harness exception, and local Rust lint downgrades. It checks workspace Clippy, warning and unsafe-code settings, strict pytest warning handling, mypy coverage and core Ruff rules. Host Clippy rejects discarded must-use results and unwraps in Result-returning functions. Bounded JSON writers return a complete error object on overflow.

## Source rules

Run `make source-check` after `make setup`. The aliases `make comments` and `make sizes` run the same gate. Both lint targets, firmware builds through Make, `make check`, CI and the pre-commit hook use it. The checker uses only the Python standard library on the development host.

Keep source free of comments, including inline explanations, lint suppressions, Rust documentation comments and Python docstrings. Keep explanations in project documentation. Define shared rules here, enforce them in the project checks and add negative controls to `scripts/policy-test.sh`. A first-line interpreter directive is allowed for scripts. Quoted data, Rust attributes such as `#[test]`, documentation and generated lockfiles remain valid.

The project ceiling is 800 physical lines. Both rules apply to Rust, Python, stubs, shell scripts, Git hooks, Makefiles, linker scripts, TOML and YAML, including tests. `scripts/source-policy.sh` selects tracked and non-ignored untracked sources. `esp-cat-ha-plugin/tools/check_sources.py` uses Python tokens and syntax trees plus lexical checks for the other formats. Extend the file list and tests together when adding languages.


Firmware sources, build-time asset generation and examples use Rust. The tree check allows only Rust and designated configuration, linker, data, documentation and host shell files. All workspace packages inherit the same Cargo lint tables. Source checks reject missing inheritance and inline lint suppression. Project crates forbid unsafe code. Shared state uses critical-section mutexes. Cargo denies warnings, Clippy and host tests cover both debug API settings, and the Xtensa linker treats warnings as fatal. The ESP32-S3 layout in panel.x follows the SDK layout with read-only flash padding. Recheck section addresses and permissions after SDK updates.

Python uses Ruff formatting, PEP 8 naming and style, annotation, security and async rules. Strict mypy also checks decorated functions, explicit overrides, possibly undefined names and unused awaitables. It covers integration sources, examples and tests. Some dynamic Home Assistant and JSON structures still use Any. Validate external data before narrowing types. Runtime assertions are prohibited in production Python. Test assertions are allowed. Pytest strict mode turns warnings into errors during collection and tests. The source check rejects local warning filters. The type checker runs without incremental state and rejects deprecated calls, incomplete match statements and accidental reveal_type calls. The standalone unittest run also enables interpreter warning errors.

The host workflow runs the negative controls, both Rust feature sets, strict HA checks and dependency startup checks. Project tests must run. The source gate rejects disabled tests and local warning filters, including renamed imports. The output gate rejects nonzero warning, error, skip and ignore counts even when the process exits successfully. Rust documentation tests inherit fatal warnings. The five pinned upstream import deprecations remain the only accepted exception.

## Dependency updates

Keep both lockfiles under review. Run `cargo update` in esp-cat-display, or `uv lock --upgrade` in esp-cat-ha-plugin followed by `make ha-venv` at the root. Rerun `make ci` and compare the preview. Never ignore a vulnerability ID or disable a failing check to pass an update.

The test environment uses Home Assistant 2026.10.4 with its habluetooth constraint. Its pinned image and JSON libraries have security advisories. The development lock replaces orjson with [MeteorJSON and its import shim](https://blog.trailofbits.com/2026/12/10/unpatched-critical-vulnerabilities-in-orjson/) and uses [Pillow's upstream fix](https://github.com/python-pillow/Pillow/commit/f1d7ae17507a9131ee5f7599dd045a6ef4d40e08) pending a patched release. Remove these overrides when the upstream Home Assistant test stack supplies patched versions. Only the custom component belongs on HA. Never copy the test environment to HAOS.

All RustSec findings block the build, including unmaintained and unsound dependencies. The policy tests exercise that rule with a synthetic maintenance advisory. RustSec and OSV must report the expected package counts for their locks. The Python count excludes the local virtual project. Gitleaks scans a file-by-file snapshot including root documentation and configuration. It does not scan Git history. Scans reflect known advisories at scan time.

## ESP build dependencies

The SDK still imports the package names `paste` and `serde_yaml`. Two workspace members under `esp-cat-display/compat` provide only the required re-exports. The lockfile identifies them by build metadata and has no registry source for either package. The actual implementations come from `pastey` and the deserialize-only build of `serde-saphyr`. Cargo also enables serde allocation for esp-config's tagged enums. The ESP app contains no YAML parser. Remove the adapters once esp-hal, riscv and esp-config migrate their manifests.

The optional label baker uses `skrifa` with `ab_glyph_rasterizer`. Normal builds borrow the checked-in masks directly. See the [display guide](../esp-cat-display/README.md#building-firmware) for regeneration. Run `cargo tree --locked --target all --all-features` inside the display directory after SDK changes. Check both device configurations and compare the regenerated masks, preview and [performance baselines](../PERFORMANCE.md).

## Production panel budget

Home Assistant decodes, scales, packs and compresses video. The panel receives bounded packets, applies deltas and renders locally. Keep network recovery and presentation timing local. TCP and the fallback receive queue reserve 56,168 internal bytes. TCP accepts six full segments. During accelerated replay the panel tries a 128 KiB external RAM queue instead, prefetching for up to 2.1 seconds. Both queues fit a maximum packet and its two-byte header. Home Assistant loops the source for 60 seconds. The panel consumes incoming packets once in order and clears the buffer on cancellation. Live camera video bypasses replay prefetch. Verify playback on the real panel before changing this budget.

Production retains authenticated logs with periodic presentation counts and stream failures. Enable the debug API only in diagnostic builds. CI rejects the debug heap response field and legacy per-frame replay fingerprint in the production ELF.
