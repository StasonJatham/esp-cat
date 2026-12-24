# esp-cat-ha-plugin AGENTS.md

**MANDATORY — Work only in the current esp-cat checkout. This applies to every agent and subagent.**

Follow the [project boundary](../AGENTS.md) before any action. Use `scripts/agent.sh` from the project root.

`custom_components/esp_cat` is a Home Assistant custom integration that pushes panel state to the ESP Cat firmware over LAN HTTP. It is configured entirely in the UI and forwards mapped sensor values with legacy timer fallbacks. Python stays on the Home Assistant/tooling side only; firmware is strictly Rust (`esp-cat-display/`), and no Python is ever added under `esp-cat-display/`.

## Mandatory release verification

**Every deployment requires live verification on both Home Assistant and the physical ESP Cat display with real data, real load and measured performance.**

Apply the [root release checklist](../AGENTS.md#mandatory-release-verification) after deploying either component.

## Commands

From repo root:

```sh
make ha-lint
make ha-typecheck
make ha-protocol-test
make ha-test
make ha-check
```

Use Python 3.14.2+ in the 3.14 series. Run `make ha-venv` from the repository root. Always use the checked-in lock and [quality policy](../docs/quality.md). Run `make ha-protocol-test` for the stdlib-only tests.

## Module map

| File | Responsibility |
|---|---|
| `protocol/schema.py` | `EntityRole` registry, defaults, constants, limits, signal order, coffee kinds/letters |
| `protocol/values.py` | numeric parsing, state truthiness, formatting, snapshot helpers |
| `protocol/timers.py` | persisted `PanelTimers` for meeting total/session and coffee window/kind |
| `protocol/config.py` | config normalization, form validation, coffee state matching, v1→v2 migration |
| `protocol/render.py` | stock gains, ordered signal/mood rules (coffee `k`/`e`/`l`), `build_panel_url` |
| `protocol/__init__.py` | public re-exports; stdlib-only boundary |
| `roles.py` | re-exports role tables to integration modules |
| `widgets.py` | pure stdlib 9-slot panel widget profile: defaults, nested `panel_widgets` cleaning/validation, legacy `widget_0..3_*` migration, compact widget segment compiler and entity-ID collector |
| `reaction.py` | pure stdlib canonical reaction token sets/defaults, aliases, normalization/merge/path/signature, canonical Carbon `CAT_SYSTEM_PROMPT` |
| `capabilities.py`, `capability_schema.py`, `negotiation.py` | pure stdlib v2 capability parsing/fallback from `esp-cat-display/cat/*.v2.json` contract, widget capability tokens/limits (`widgets_v2`/`panel_widgets`), runtime state validation/defaults/bounds, pipe wire compiler (`POST /v2/state`), v2 react path, ack parser |
| `director.py`, `director_context.py`, `ai_context.py` | pure stdlib capability-driven prompt/JSON Schema generation, bounded context/fingerprint/cache/cooldown, AI decision validation/bubble dynamic binding, deterministic fallback, state→reaction conversion |
| `personality.py` | pure stdlib bounded persistent personality/memory metrics, decay/clamp, interactions/cooldowns, redacted snapshot, reset/override |
| `rules.py` | pure stdlib rule defaults/validation, state/event/threshold/condition matching, rule cooldowns |
| `ai_protocol.py` | pure stdlib OpenAI-compatible URL checks/normalization, response/JSON extraction, context redaction/compaction, AI validation (timeout/temperature/max tokens/JSON Schema) |
| `ai.py` | OpenAI-compatible chat-completions client (`AiClient`) using HA aiohttp session; structured JSON Schema preferred with validated raw JSON fallback; usage tracking |
| `const.py` | integration constants, defaults derived from `protocol/schema.py` |
| `config_schema.py` | voluptuous panel/options/entities/widget-slot/AI/rule schemas, input cleaning (includes `panel_widgets`) |
| `config_flow.py` | config, menu-based options flow (entities/widgets/AI/rules/save with slot editor), reconfigure, reauth transitions |
| `api.py` | `PanelClient` aiohttp wrapper + error classes (`/logs`, `/v2/caps`, `/v2/state`, `/v2/react`, `/debug`, `POST /...`, `async_react`) |
| `coordinator.py`, `dispatch.py` | setup validation, state/rule/widget-entity listeners, snapshot collection, push/retry loop with negotiated widget segment, coffee kind tracking, unified reaction dispatcher (priority/duration/cooldown), store, reauth trigger, unload |
| `entity.py` / `binary_sensor.py` | base entity/device info + connectivity diagnostic sensor |
| `diagnostics.py` | redacted config/connection/timer/AI/rule diagnostics + capabilities/personality/director/debug snapshot (failure-safe, debug off-by-default) |
| `__init__.py` | integration services `fetch_logs`, `fetch_debug`, `react`, `react_ai`, `personality`, entry setup/unload/migration |
| `strings.json`, `translations/{en,de}.json` | UI labels/errors/exceptions (keys must match) |
| `services.yaml`, `icons.json`, `manifest.json`, `brand/` | packaging/UI metadata |

## Key flows and patterns

- `async_setup_entry` loads persisted timers, performs `async_first_push` (auth → `ConfigEntryAuthFailed` + reauth flow; connection/response → `ConfigEntryNotReady` retry), starts listeners/heartbeat, forwards platforms, and registers reload-on-update listener.
- Pushes serialize through `_lock`; timers save before POST; auth failure starts reauth once; connection/response retry up to 3 attempts and flip `binary_sensor.esp_cat_panel_connected`. `async_push` compiles a bounded `0..8` widget segment with `format_widget_segment` and passes it to `build_panel_url` only when `caps_supports_widgets(caps, negotiated)` is true; legacy firmware or capability lookup failure uses the 13-segment POST without widgets.
- Widgets: canonical options key `panel_widgets` maps slot strings `"0"`..`"8"` to `{enabled,type,entity_id,label,unit,icon,alert_entity,text}`; default profile auto-populates slots 0–8 as clock/calendar/room_status/pet/meeting + four legacy-fallback sensors (slots 5–8). Legacy flat `widget_0..3_*` keys migrate to bottom slots 5–8. Coordinator config runs `clean_widgets_settings`; `async_start` tracks all configured widget `entity_id`/`alert_entity` entities; `_build_snapshot` includes their HA state/attributes; widget/alert state changes request immediate pushes. `protocol/render.py` `build_panel_url(..., widget_segment=...)` only appends safe ASCII `<=512`-byte segments after epoch.
- Coffee: `coffee_program_entity` changes update last recognized kind (`coffee`/`espresso`/`latte_macchiato` via configurable state lists); `coffee_entity` trigger records timestamp + kind in `PanelTimers` (persisted `coffee_kind`, backward-compatible old store); signals emit exactly one of `k`/`e`/`l` for the 10-minute default window; look `mouth_item` uses firmware tokens `mug`/`espresso`/`latte` (aliases `coffee`/`kaffee` → `mug`, `latte_macchiato` → `latte`).
- Unified reactions: coordinator checks meeting preemption first, then validates/normalizes via `reaction.py` / `capabilities.py` runtime state. When negotiated `GET /v2/caps` supports state wire it compiles bounded pipe payload (<=1024 bytes) and posts `/v2/state`, parses JSON ack (`received`/`accepted`/`played`/`reason`, 409 rejected/no_reaction outcomes), uses registry default duration for priority window when `duration_ms=0`, enforces signature cooldown/priority; otherwise falls back to v1 `/react/<emotion>/<action>/<intensity>/<duration_ms>/<hat>/<glasses>/<mouth_item>/<fur>/<build>/<tail>` with 204 transport ack. Direct service, `react_ai`, and rules all go through it. Preview paths (`preview: true`) validate/compile without dispatch.
- Rules: coordinator loads `reaction_rules` from options (invalid rules skipped with warning), subscribes once per unique state entity and once per event type, checks trigger/threshold/condition, per-rule cooldown by rule id, then dispatches (meeting always suppresses).
- Director/personality: `react_ai` builds context only from bound/requested HA entities plus redacted untrusted input, dedupes/budgets/fingerprints/caches/cooldowns, builds prompt/schema from capabilities, validates AI runtime state/bubble dynamic values against context, and falls back deterministically on AI failure/schema incompatibility (unless `fallback: false`). Personality persists via separate HA `Store` per entry and is evolved/saved on push and dispatch.
- v2 capabilities: `async_first_push` refreshes capabilities after push; failure/incompatibility falls back to bundled capabilities and v1 wire without triggering reauth. Wire format/ack expectations must stay aligned with [`../docs/animation-v2-contract.md`](../docs/animation-v2-contract.md) and `esp-cat-display/cat/*.v2.json`.
- Read-only debug: `esp_cat.fetch_debug` calls `GET /debug?section=...` (401/403 auth, 404/501/disabled -> `PanelDebugDisabledError` -> `debug_disabled`, bounded JSON/size); diagnostics includes `panel_debug` failure-safe; never include debug data in LLM/context.
- Options flow is menu-based (`init` menu: entities, widgets, ai, rules, save): draft is held on the flow instance and only persisted by Save & close; entities form validates via `validate_entities_settings`; widgets menu lists slots grouped by region and opens `widget_edit` via `async_step_slot_N`/`async_step_widget_edit`, validating with `validate_widget_slot` and preserving field values on errors; AI form validates via `validate_ai_settings`; rules manager supports add/edit/delete.
- `config_flow.py` validates connection using `GET /logs?level=error` with the supplied key before saving.
- `migrate_entry(1, ...)` moves `push_interval` from entry data into options; `CONFIG_ENTRY_VERSION = 2`.

## Adding/changing features

- New entity role: add `EntityRole(key, section)` in `protocol/schema.py`, default in `DEFAULTS`, use it in a rule or `build_panel_url`, add labels/descriptions to `strings.json` + both translations, and tests. Options schema picks it up automatically for existing sections.
- New signal: add evaluator + entry to `SIGNAL_RULES` and `SIGNAL_ORDER` in `protocol/render.py`; implement corresponding firmware `Context::...` bit/letter/parse/clip; document and test both sides. Coffee letters are dynamic `k`/`e`/`l` via `PanelTimers.coffee_signal`.
- New mood: add rule to `MOOD_RULES` in `protocol/render.py`; add firmware `Mood` variant/parse/context; update docs/tests.
- New reaction token/visual item: update canonical sets in `reaction.py` (and `CAT_SYSTEM_PROMPT` derives from them), rule schema/tests, and keep aligned with `esp-cat-display/cat/` JSON definitions. Existing-token emotion/state/action/expression/look-preset mappings are JSON-only under `esp-cat-display/cat/`; new visual items (hats/eyes/mouth items) need Rust. Firmware is strictly Rust; never add Python under `esp-cat-display/`. See [`.agents/skills/esp-cat-extension/SKILL.md`](../.agents/skills/esp-cat-extension/SKILL.md).
- New AI/rule field: update `DEFAULTS`/`normalize_config`, `clean_entities`, `validate_entities_settings`/`validate_ai_settings`, options schema/flow/menu, strings + en/de, tests.
- New widget field/type/icon/unit: update `widgets.py` defaults/cleaning/validation/wire compiler, widget slot schema/strings en/de/icons, `docs/dashboard-widgets.md`, pure `tests/test_widgets.py` and integration widget flow/push tests; widget types and icons additionally require firmware Rust parser/renderer + capability advertisement. Keep `panel_widgets` entity-agnostic with no hardcoded live entity IDs.
- New v2 capability/token: rely on negotiated caps/fallback definition; update `capabilities.py` defaults/limits/compiler, `director.py` prompt/schema/fallback, tests, and docs. See [`../docs/animation-v2-contract.md`](../docs/animation-v2-contract.md) and [`.agents/skills/esp-cat-extension/SKILL.md`](../.agents/skills/esp-cat-extension/SKILL.md).
- New HA platform: add module, append `Platform.X` to `PLATFORMS` in `const.py`, implement `async_setup_entry` using `entry.runtime_data`; add entity translations.
- UI schema/default changes: update `config_schema.py` using `DEFAULTS` (avoid duplicate literals), strings/translations, and flow tests.

## Guardrails

- No comments or docstrings in `.py` files; docs live in README/AGENTS.
- Python is allowed only on the Home Assistant/plugin/dev-tooling side; firmware is strictly Rust. Never add Python under `esp-cat-display/`.
- Keep `protocol/` stdlib-only; do not import Home Assistant/voluptuous/aiohttp there. `reaction.py`, `rules.py`, and `ai_protocol.py` are pure stdlib and unit-tested without HA.
- Keep secrets out of logs/diagnostics/context; `api_key` and `ai_api_key` are redacted in diagnostics, context redacts secret-like keys, and keys are never included in push URLs or AI responses.
- Packaging tests compare `strings.json` with `translations/en.json` and enforce matching DE keys/sections; update all three together (including widget/AI/rule options steps and service fields).
- Preserve the exact URL segment order, stock gain formatting, coffee signal semantics (`k`/`e`/`l`, one active letter), forward-compatible timer persistence, and unified reaction path (`.../intensity/duration_ms/...`) unless deliberately changing the firmware contract.
- Keep Python reaction token sets and v2 capability fallback/compiler aligned with firmware `esp-cat-display/cat/*.v2.json` and `states.json`; tests check fallback animation coverage when firmware JSON is present. Document splits in `docs/ai-reaction-api.md`.
- Keep v2 wire payload grammar exact (`look:`/`face:`/`tracks:`/`bubble:`/`effects:`/`transition:` prefixes, `|` fields, `;` lists, `:` subfields, `-` empty, max 1024 bytes) and never send JSON/sprites/executable code from HA to `/v2/state`.
- Debug mode is firmware compile-time off by default; HA must handle missing/disabled `/debug` gracefully and never expose debug data to LLM/context/external services.
- Keep the widget wire contract aligned with `docs/panel-widgets-architecture.md` and `docs/dashboard-widgets.md`: slots `0..8`, `slot=type:payload`, ASCII safe tokens, <=512 bytes, appended after epoch only when negotiated caps advertise `widgets_v2`/`panel_widgets`; legacy firmware receives no widget segment. Keep `widgets.py` stdlib-only and entity-agnostic.
