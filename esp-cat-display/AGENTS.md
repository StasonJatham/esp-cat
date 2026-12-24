# esp-cat-display AGENTS.md

**MANDATORY — Work only in the current esp-cat checkout. This applies to every agent and subagent.**

Follow the [project boundary](../AGENTS.md) before any action. Use `scripts/agent.sh` from the project root.

ESP32-S3 Rust firmware for the ESP Cat panel: `no_std` runtime, allocation-free pet scheduler, baked LCD assets, HTTP receiver on port 8080, OTLP JSON `/logs` export, and `/react` reaction receiver. The crate is also a host-testable library.

## Mandatory release verification

**Every deployment requires live verification on both Home Assistant and the physical ESP Cat display with real data, real load and measured performance.**

Apply the [root release checklist](../AGENTS.md#mandatory-release-verification) after deploying either component.

## Hard rule: Rust-only on the ESP board

Firmware is strictly Rust-only. Python is forbidden anywhere in `esp-cat-display/`: no `.py`/`.pyi`/`.pyc` files, no embedded Python, no Python runtime or code generation, no Python tooling invoked by firmware scripts. Python is allowed only in the Home Assistant integration and host dev tooling outside `esp-cat-display/`. `make fw-rust-only` / `esp-cat-display/scripts/rust-only.sh` enforces this and runs automatically in `fw-test`, `fw-build`, and `check`. All firmware extensions must be pure Rust (build-time generation is Rust in `build.rs`).

## Quality checks

Follow the [quality policy](../docs/quality.md). Run `make fw-test` for host validation and `make ci` for the isolated release build. Keep the target linker layout in `panel.x` synchronized with the ESP32-S3 SDK. The compiler stages are in `build/animation/` and `build/cat/`. Shared motion, appearance and poses live in `src/pet/art/`, rendering in `src/screen/`, and focused tests in the matching `tests/` subdirectories.

## Commands

From repo root:

```sh
make fw-rust-only             # enforce Rust-only firmware
make fw-test                  # esp-cat-display/scripts/test.sh (host tests)
make fw-build                 # esp-cat-display/scripts/build.sh (release firmware)
make preview matrix
esp-cat-display/scripts/logs.sh debug
```

Firmware build env:

```sh
export WIFI_PASSWORD='...'   # compiled in; never commit
export PANEL_KEY='...'       # shared with Home Assistant
```

Use the [pinned device toolchain](README.md#building-firmware). Override `ESP32_RUST_ROOT`, `CARGO_HOME`, `CARGO_NET_OFFLINE`, `HOST_TRIPLE`, and `CARGO_TARGET_XTENSA_ESP32S3_NONE_ELF_LINKER` as needed for the local toolchain link. `scripts/test.sh` targets the host triple; `scripts/build.sh` builds `--features firmware -Z build-std=core,alloc`.

## Module map

| Path | Responsibility |
|---|---|
| `src/main.rs` | ESP32 init, LCD/touch setup, main event/redraw loop (data + reaction + touch), panic handler |
| `src/net.rs` | WiFi reconnect/runner tasks, TCP HTTP receiver, request routing (`/react`, state POST, `/logs`), signals |
| `src/state/mod.rs` | public re-exports for panel state boundary (`parse`, `parse_react`) |
| `src/state/data.rs` | `Data` snapshot, `Mood`, `wall_ms()`, pet `Context` mapping |
| `src/state/parse.rs` | HTTP request-line parser: state POST, `/react` (10 segments), stamp/year/mood/signals/epoch |
| `src/state/auth.rs` | constant-time `X-Panel-Key`, `/logs` peer level parsing, IPv4 helpers, tap zones |
| `src/state/timer.rs` | earliest-start meeting timer (`Timer`) |
| `src/logbuf/mod.rs` | `Level`, `Entry`, ring constants, log macros |
| `src/logbuf/ring.rs` | static ring + locking, uptime/wall clock anchoring, ring queries |
| `src/logbuf/json.rs` | OTLP JSON head/tail, record writer, stack `Buf` |
| `src/display.rs` | SPI LCD driver + 6-column DMA strip streaming (firmware only) |
| `src/screen.rs` | column compositor, bubbles, stock quote overlay, calendar |
| `src/pet/mod.rs` | `Engine`, reaction active state/expiry, `Context`, catalog re-exports |
| `src/pet/schema.rs` | shared `Context`, `Feelings`, `Bubble`, `Mode`, `Clip`, `Frame`, duration constants |
| `src/pet/bake.rs` | build-script-only pet facade (schema + art + catalog) without runtime reaction tables |
| `src/pet/reaction.rs` | `Reaction`, `Emotion`/`Action` generated tokens, parsing, look preset mapping, duration resolution |
| `src/pet/art.rs` | look enums and poses. See `src/pet/art/motion.rs` for tokens and `src/pet/art/appearance.rs` for parsers |
| `src/pet/catalog.rs` | `register!` macro, `Id` enum, clip offsets/bubbles; explicit paths to clips |
| `src/pet/catalog/*.rs` | one animation clip per file; reusable blocks/react/drink presets in `blocks.rs` |
| `cat/states.json` | data-driven emotions/actions/expressions/look presets/clip poses/default durations |
| `build.rs`, `build/json.rs`, `build/cat.rs`, `build/duration.rs` | build-time UI/sprite baker, strict JSON parser, JSON validation/codegen/pose bake, duration range |
| `art/tabby/mod.rs` | pixel-cat painter, palette recolor, outline thickening, canvas scaling |
| `art/tabby/palette.rs` | fur palette and outline colors |
| `art/tabby/body.rs`, `tail.rs`, `arms.rs` | body build/sleep, tail styles/gyration, arms/paws/stretch |
| `art/tabby/head.rs`, `eyes.rs`, `mouth.rs` | ears/head shape, eye expressions, mouth/nose eat/sip |
| `art/tabby/glasses.rs`, `hats.rs`, `neck.rs`, `item.rs` | glasses, headwear, scarf, held/drink items |
| `art/tabby/props.rs` | laptop, bowl, door, coins, hearts, butterfly props |
| `tests/panel.rs` | host integration tests (rendering, reactions, coffee, pet priorities, parser, log ring, plugin contract) |
| `examples/preview.rs` | off-device PPM preview renderer |

## Key invariants

- `src/lib.rs` is `no_std` except tests; hardware code is gated by `#[cfg(feature = "firmware")]` (`display`) or lives in the binary crate (`main.rs`, `net.rs`). Runtime has no heap; generated tables are static slices/`match` code.
- Rust-only: never add Python files/codegen/runtime under `esp-cat-display/`.
- No comments or doc comments in `.rs` files; documentation belongs in README/AGENTS/docs.
- `build.rs` includes `src/pet/bake.rs` via `#[path]` (not `src/pet/mod.rs`, so `reaction.rs` can include the generated `OUT_DIR/reaction_tables.rs` without a build-script cycle) and uses the exact same `catalog.rs` registration as runtime; any clip/art/JSON change must compile and pass `esp-cat-display/scripts/test.sh`.
- `build.rs` reads `cat/states.json` with the strict Rust JSON parser in `build/json.rs`, validates tokens against Rust part enums/registered clips/required canonical tokens/durations (`100..600000`), emits `OUT_DIR/reaction_tables.rs`, and bakes JSON-defined `Mode::React` clip poses. It also validates the full look-token matrix, expression/part matrix, and reaction frames at build time.
- Clips: add `src/pet/catalog/<name>.rs` with `pub const SPEC: Clip` and `pub fn pose(f: usize) -> Pose`, then add one `Id:module:"catalog/<name>.rs"` entry to the `register!` list in `src/pet/catalog.rs`. Shared blocks/presets live in `catalog/blocks.rs`. Every `Mode::React` clip must also have a `reaction_clips` entry in `cat/states.json` (build fails otherwise).
- State parser contract (`src/state/parse.rs`): `POST /<temp>/<on|off>/<humidity>/<HHMMDDMMYYYY>/<above_horizon|below_horizon>/<down>/<up>/<status>/<session>/<total>/<mood>[/<signals>[/<epoch>]]`, auth header `X-Panel-Key`, `keep/keep` WAN carry-over, 12-digit last-session stamp, optional signal letters and UTC epoch. The Home Assistant integration must stay in lockstep; `tests/panel.rs::ha_plugin_payload_contract` checks it.
- Reaction path contract: `POST /react/<emotion>/<action>/<intensity>/<duration_ms>/<hat>/<glasses>/<mouth_item>/<fur>/<build>/<tail> HTTP/1.1` with `X-Panel-Key`, HA `HA_IP` allowlist, `204` success, `400` malformed, `403` auth/peer. `duration_ms` `0` or `-` means use JSON-defined default duration for the selected animation/state; explicit nonzero clamps `100..600000`; intensity clamps `0..100`. Priority/cooldown orchestration is HA-side and not in the path. Keep existing state POST and `/logs` unchanged.
- Signal letters: `r` rain (`RAIN`), `p` parcel (`PARCEL`), `h` hot (`HOT`), `k` normal coffee (`COFFEE`), `e` espresso (`ESPRESSO`), `l` latte macchiato (`LATTE`). HA sends exactly one coffee letter while a drink is in its 10-minute window. `PRESENT` is derived; `HOT` also from climate >= 26 °C.
- New signal: add `Context::XXX` bit + `signal_from_char` arm in `src/pet/schema.rs`, map derived state in `state/data.rs::Data::context`, gate/ship a clip (or JSON mapping), and add matching rule in Python `protocol/render.py` + docs/tests.
- New mood: extend `Mood` and `Mood::parse` in `src/state/data.rs`, map in `Data::context`, adjust `src/screen.rs` rendering if needed, add Python `MOOD_RULES` + docs/tests.
- Logging is allocation-free static ring: `logbuf::log` formats into fixed `MSG_LEN`, OTLP record + comma fits `Buf<768>`, no heap in logging path. `/logs` uses constant-time auth and source allowlist (`HA_IP` plus optional compile-time `LOG_CLIENT_IP`).
- Network receiver uses `UPDATES: Signal<..., Data>` and `REACTIONS: Signal<..., Reaction>` in `src/net.rs`; `Data::OFF` signals offline, heartbeat loss, or network down. `keep/keep` WAN values are only carried for <15 s. Reactions do not update heartbeat/last_seen/WAN state.
- Reaction engine semantics: reaction clips have internal priority 85 and 1 s cooldown; Meeting/Door/Guard preempt/reject reactions, touch petting (90) takes over and clears a reaction, offline rejects/preempts, Cold (80) yields to a reaction and resumes after expiry. Active reactions expire at `until` and return to the current base clip.
- Hardware pinout and secrets are documented in `esp-cat-display/README.md`; never commit `WIFI_PASSWORD`/`PANEL_KEY` or device flash backups.

## Extension recipes

Use the [ESP Cat extension skill](../.agents/skills/esp-cat-extension/SKILL.md) for v1 and v2 changes, registration steps and targeted tests.

## Verification checklist

- `make fw-rust-only` (no Python in firmware).
- `make fw-test` (host unit and integration tests).
- `make fw-build` when touching `main.rs`, `net.rs`, `display.rs`, `build.rs`, JSON, or any `#[cfg(feature = "firmware")]` code.
- `esp-cat-display/scripts/preview.sh preview.ppm <scene> <frame>` when touching art/catalog/layout.
- Never test secrets against the live panel; use `scripts/logs.sh` from the allowed HA host or test previews locally.
