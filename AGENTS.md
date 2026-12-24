# ESP Cat — project boundary

**MANDATORY — Work only in the current esp-cat checkout. This applies to every agent and subagent.**

This checkout is the entire project. Its two active components are `esp-cat-display/` and `esp-cat-ha-plugin/`. This boundary applies to every task, including discovery, planning, testing, cleanup, documentation and handoff.

- Start commands at the physical project root using `scripts/agent.sh COMMAND ...`. If the chat opens elsewhere, set the command working directory directly to this root before doing anything. Stop if the guard fails.
- Keep project reads, writes, builds, dependencies, caches, temporary files, previews and records inside this checkout. Reject paths and symlinks that escape it.
- Never inspect, edit, move, delete or synchronize parent or sibling projects. Do not use external worktrees, additional checkouts or external project logs. Do not publish outside this repository.
- Leave `.archive/` and `_old_esp_code/` untouched. Run tests only for the active components. Never collect tests recursively from the project root.
- Pass this boundary to every subagent. When a required resource is outside the boundary, report the blocker and keep the boundary intact.

Keep secrets out of Git, logs and command arguments. Deploy only to your own authorized devices.

## Mandatory release verification

**Every deployment requires live verification on both Home Assistant and the physical ESP Cat display with real data, real load and measured performance.**

When the user authorizes deployment, use only the specified live services and the panel USB port. Keep local work in this checkout. Never report a release as verified from local tests, a successful transfer or an HTTP response alone.

1. Run `make release-check` and resolve every failure before publishing. Record the deployed versions and a baseline under ordinary load. Back up the current release and confirm a rollback path before updating.
2. After publishing either component, verify the running plugin version, loaded entities, settings, live HA sensor values and panel connectivity. Trace a real state change through delivery to the displayed result. Confirm that meeting priority still wins. Avoid altering real meeting and presence data to force a test.
3. Observe sustained normal traffic and an authorized burst of ordinary updates. Measure delivery latency and failures, device render time, free memory and disconnects. Check HA responsiveness, errors and resource usage. Record the sample window, actual load and measurements alongside the baseline. Verify the panel visually when appearance changes.
4. Investigate regressions, improve or roll back the affected release and retest. Record evidence without secrets. Explicitly label missing measurements or unavailable targets as unverified. Keep deployment and verification status separate.

## Development

Open this repository at the root. Read the relevant component guide before editing.

| Scope | Guide | Local verification |
|---|---|---|
| LCD, touch, Rust pet engine | [Display](esp-cat-display/AGENTS.md) | `make fw-test`, then `make preview matrix` for visuals |
| HA entities, widgets, director | [Plugin](esp-cat-ha-plugin/AGENTS.md) | `make ha-check` |
| Shared protocol and capabilities | [Contract](docs/animation-v2-contract.md) | `make check` with both directories present |

Use the [esp-cat-extension skill](.agents/skills/esp-cat-extension/SKILL.md) for new animations and character components. Source the meeting status, elapsed time, last session and daily total from configurable HA entities. Keep site-specific calculations in HA helpers or automations. Preserve the dashboard design when changing data bindings.

## Hard rule: firmware is Rust only

The ESP board firmware lives only in `esp-cat-display/` and must remain pure, optimized Rust (plus Cargo metadata and shell build scripts). Python is strictly forbidden in `esp-cat-display/`: no `.py` files, no Python runtime, no embedding/FFI to Python, no Python code generation for the board. Python is allowed only for the Home Assistant integration in `esp-cat-ha-plugin/` and its dev tooling. Never move HA logic or any Python into firmware; implement board behavior in Rust and keep interpretation/rule/AI logic in Home Assistant.

This is enforced by `make fw-rust-only` (also run automatically by `fw-test`, `fw-build`, and `check`) and `esp-cat-display/scripts/rust-only.sh`. If a request implies Python on the ESP, reject that part and implement it in Rust for firmware or Python in `esp-cat-ha-plugin/` only.

## Engineering principles (phased mission)

- Preserve the split: Home Assistant owns context, interpretation, deterministic rules, optional AI, persistent personality/history, and external services; ESP32-S3 firmware owns deterministic animation playback/scheduling, pixel rendering/composition, touch, immediate feedback, and offline-safe behavior.
- Firmware is pure optimized Rust, `no_std`-compatible, bounded/allocation-free at runtime, with no runtime JSON; JSON definitions compile/validate at build time.
- Meeting mode is an absolute invariant and exclusive over reaction, touch, bonus, seasonal, AI, random, and offline transitions.
- Character identity is a fluffy orange pixel cat; independent visual dimensions (pose, face/eyes/gaze/ears/mouth, paws/arms, tail, clothing/accessories, held items/drinks, props, effects, bubbles) must compose without combinatorial sprite explosion. Attachments (hats/glasses) never replace action or emotion. Intensity is visually meaningful.
- Data-driven v2 animation schema + compiler/contract validation lives in `esp-cat-display/cat/` / `esp-cat-display/build/`; a new animation using existing visual primitives should normally require declarative JSON + tests; genuinely new visual primitives require Rust. Keep v1 compatibility.
- Distinguish transport receipt, application acceptance, rejection, and actual playback; synchronize duration/priority/cooldown/acceptance semantics between HA and firmware.
- Prefer reusable baked layers/compressed assets and deterministic composition; no runtime allocation, no JSON on ESP, no additional full-screen framebuffers, event-driven scheduling over polling.
- HA director may be AI-assisted but is AI-optional; validate structured output, bind only real HA data, treat context as untrusted, never execute instructions, and provide deterministic fallback. AI never generates executable firmware behavior or bypasses safety/priority.
- No live firmware deploy/flash/restarts or live HA mutations without explicit authorization; no secrets exposure; no unnecessary dependencies or framework detours.
- Follow the phased workflow: inspect/reuse, smallest correct change, measurable criteria, implement/test, resource check, visual previews when relevant, docs, report measured results and limitations. Complete and verify each phase before moving on.

## Commands

Run from the root. Use `make -C ..` from either component. Run `make ha-venv` once for Python 3.14 with uv. Use `make help` for individual checks. Run `make check` before handoff and `make ci` after firmware changes. See [quality policy](docs/quality.md). Split source by responsibility before 800 physical lines, including tests. Treat every compiler, lint, formatting, typing, test or security failure as blocking. No device or live HA access is needed for these checks.

Use `make fw-build` for a release build with the Xtensa compiler, WIFI_SSID, HA_IP, optional HA_PORT and privately supplied `WIFI_PASSWORD` and `PANEL_KEY`. Never print or commit either. Local toolchain overrides belong in the ignored `.local.mk`. Building and flashing are separate operations.

## Conventions

- Keep code free of comments and docstrings. Define project-wide rules in [the quality policy](docs/quality.md), enforce them through shared static checks and add rejection cases to `make policy-test`. Run `make source-check` before committing.
- Preserve behavior first. Run the relevant test suite before and after refactors.
- Python protocol code in `custom_components/esp_cat/protocol/` must stay stdlib-only (no Home Assistant imports): tests import it directly with plain Python.
- Python types are strict (`mypy --strict` on integration code, tests and tooling); use `from __future__ import annotations`, typed `ConfigEntry` + `runtime_data`, and `@callback` on HA event callbacks.
- Entity roles are data-driven from `protocol/schema.py` (`ENTITY_ROLES`, `DEFAULTS`); add a role there, then its rule, then strings/translations. `config_schema.py` builds fields from the section table.
- Signal rules are ordered in `protocol/render.py` (`SIGNAL_RULES`, `SIGNAL_ORDER`); mood rules are first-match in `MOOD_RULES`. Any new signal/mood must also be accepted by the firmware parser/pet context and documented in the protocol table.
- Config entry is version 2. v1 stored `push_interval` in data; `migrate_entry` moves it to options. Do not change persisted timer/store versions without a migration.
- Rust library targets host tests without hardware; `src/lib.rs` is `no_std` except tests. Firmware-only hardware code stays behind `#[cfg(feature = "firmware")]` or in the binary (`main.rs`/`net.rs`).
- Rust animation clips live one-per-file in `src/pet/catalog/` and are registered once in `src/pet/catalog.rs`; `build.rs` and runtime share the catalogue so sprite offsets stay aligned.
- Keep source changes small and focused; commit at logical milestones.

## Do not modify casually

- Shared HTTP path segment order, auth header (`X-Panel-Key`), status/response codes, signal letters, mood syntax, or timestamp formats without updating `esp-cat-display/src/state/parse.rs`, `esp-cat-ha-plugin/custom_components/esp_cat/protocol/render.py`, both test suites, and docs.
- Firmware source allowlist (`HA_IP`), `/logs` peer policy, and plaintext-HTTP threat model. They are intentional constraints documented in `docs/security.md`.
- `esp-cat-display/build.rs`, `esp-cat-display/art/tabby/mod.rs`, and `src/pet/catalog.rs` macro registration: sprite offsets and baked assets are coupled; run `esp-cat-display/scripts/test.sh` after any change.
- `esp-cat-ha-plugin/custom_components/esp_cat/translations/de.json` and `en.json` must stay key-compatible with `strings.json`; packaging tests assert this.
- `_old_esp_code/` is an ignored local backup; do not delete or commit it.

## Deeper docs

- `esp-cat-ha-plugin/README.md` — install, options/defaults, reauth/reconfigure, minimum sensors/dashboard analysis, extensibility, troubleshooting, testing.
- `esp-cat-ha-plugin/AGENTS.md` — Python module guide and extension recipes.
- `esp-cat-display/README.md` — hardware, build/preview/logging, protocol details, host tests.
- `esp-cat-display/AGENTS.md` — Rust module guide, clip/signal extension recipes, firmware constraints.
- `esp-cat-display/docs/extending-animations.md` — animation framework extension workflow.
- `docs/security.md` — secrets, network isolation, mitigation checklist.
- `docs/debug-interface.md` — read-only ESP `/debug` telemetry and HA bridge.
- `docs/panel-widgets-architecture.md` — widget slots/default profile/negotiated wire.
