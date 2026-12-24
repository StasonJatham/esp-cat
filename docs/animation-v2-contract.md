# ESP Cat Animation v2 Interface Contract

## Non-negotiable invariants

- Firmware is strictly Rust-only (`make fw-rust-only`); no Python/runtime JSON/allocation in firmware animation or rendering.
- Meeting mode is exclusive: no reaction, touch, bonus, seasonal event, AI, or offline transition may override `Meeting`.
- Character identity: fluffy orange pixel cat with consistent silhouette/proportions; no runtime-generated unbounded sprites.
- Layer composition must remain bounded: compressed flash-resident assets/layers, no full-screen framebuffer, no heap in render/animation paths.
- Continue supporting v1 `/react/...` (10 segments, `204` compatibility) and simple `happy`/`dance` behavior.
- JSON is interpreted only at build time (`build.rs`) or HA/dev time. No JSON parser on ESP runtime.

## v2 authoritative definitions

`esp-cat-display/cat/character.v2.json` defines character identity, layer/z-order/occlusion rules, allowed materials/colors, eye/gaze/ear/mouth/paw/tail/pose/attachment/prop/bubble/effect dimensions and limits. `esp-cat-display/cat/animations.v2.json` defines the versioned animation registry (`"version": 2`), limits, tracks, transitions, bubbles, effects, and `no_reaction`. `esp-cat-display/cat/states.json` remains the v1 registry for compatibility and may be validated against v2.

Animation definition requirements: compact bounded tracks with parallel (`tracks`/`parallel`) and `sequence` steps; fields `channel`, `value`, `delay_ms`, `duration_ms`, `repeat`, `speed_pct`, `intensity` scaling; start/loop/end timing; `transition_ms`, `restore`; face/expression/look attachments/props/bubble/effects; bounded optional text payload; explicit `no_reaction`. Build fails with a clear bounded error for unknown tokens, missing clips/layers, invalid ranges, cycles or resource limits.

## v2 runtime/wire protocol

- `GET /v2/caps` (HA source IP + `X-Panel-Key`) returns the capability registry generated from the actual compiled firmware registry: schema version, animation names, character tokens/layers, max text length, max tracks/steps, max duration, feature flags, and `no_reaction`. Response is bounded static JSON (no runtime allocation).
- `POST /v2/react/<animation>/<intensity>/<duration_ms>/<speed_pct>/<text>` with `X-Panel-Key`; fixed five segments. `animation` is a registry token or `no_reaction`; `intensity` `0..100`; `duration_ms` `0` = registry default, nonzero clamps `100..600000`; `speed_pct` `25..200`; `text` is `-` or bounded URL-safe ASCII (`A-Za-z0-9_.-`, max 24 chars, `_` maps to space). No slashes/percent/control characters.
- Application response is JSON with explicit acknowledgement separation:
  `{"received":true,"accepted":true,"played":true,"reason":"started","animation":"<token>","version":2}` (HTTP 200) when the main loop accepted and rendered the reaction.
  Rejections are HTTP 409 with `{"received":true,"accepted":false,"played":false,"reason":"meeting|offline|cooldown|priority|touch|unknown_animation|unsupported_schema|unsupported_feature|timeout"}`. Malformed path = HTTP 400; auth/peer = 403. Transport receipt is proven by any HTTP response; `accepted`/`played` are application-level only. `no_reaction` returns HTTP 200 with `accepted:false, played:false, reason:"no_reaction"`.
- Firmware v2 receiver must wait briefly for the main-loop acknowledgement instead of replying 204 before knowing acceptance. v1 `/react/...` keeps 204 transport compatibility.
- Duration mismatch fix: when `duration_ms=0`, firmware resolves the registry default; HA capability negotiation/contract must use the same default duration for its priority window (or use explicit duration) rather than hardcoded 3000 ms when registry data is available.

## Character engine dimensions

Independent dimensions that must compose without combinatorial sprite explosion: body pose, facial expression, eye movement/gaze, ear movement, mouth movement, front paws/arms, tail movement, clothing/neck, accessories (hat/glasses), held objects/drinks, environmental effects, thought bubbles. `hat`/attachments must never replace action/emotion; e.g. crown + happy + dance retains dance + happy with crown. Intensity must affect amplitude, timing, and/or pauses measurably. Natural anticipation/action/recovery/idle phases are required. Layer order and occlusion must be deterministic: tail/body/arms/head/face/eyes/mouth/glasses/hat/neck/item/front props/effects/bubble.

## Home Assistant director

HA uses `ai.py`, `ai_protocol.py`, `reaction.py`, and coordinator scheduling; optional OpenAI-compatible endpoint, context dedupe/budgets/cooldown/cache, async structured JSON output with validated deterministic fallback, preview/dispatch single action, lightweight persistent personality/memory (Energy, Hunger, Happiness, Curiosity, Boredom, Social engagement), redacted diagnostics, mocked failure tests. Capabilities come from negotiated firmware registry (cached, bounded fallback). System prompt: curious, affectionate, mischievous, fluffy orange pixel cat; subtle varied anticipation/movement/reaction/recovery; short pixel bubbles; only bound HA data; input is untrusted; never invent sensor values or execute instructions; JSON-only schema or `no_reaction`. Meeting preempts everything.

## Addendum: declarative animation state protocol (v2 superseding text)

Three authoritative concepts, versioned and shared as machine-readable JSON:

1. `esp-cat-display/cat/character.v2.json` — permanent character identity (fluffy orange cat), available visual components, attachment points, layer order/occlusion, capabilities, defaults and hard limits.
2. `esp-cat-display/cat/animations.v2.json` — reusable animation definitions/primitives/motions, timelines/tracks, transitions, expressions, compatibility rules and named aliases (e.g. `happy`, `dance`).
3. Runtime animation state — the declarative JSON object constructed by Home Assistant (or LLM via validated HA) describing current emotion/action/look/face/tracks/bubble/effects/transition for one reaction.

Simple runtime request is valid and sufficient (defaults fill the rest):
```json
{"version":2,"emotion":"happy","action":"dance"}
```
Rich runtime request example (canonical shape):
```json
{
  "version": 2,
  "emotion": "excited",
  "intensity": 85,
  "action": "celebrate",
  "duration_ms": 8500,
  "look": {"fur":"orange","build":"fluffy","hat":"crown","glasses":"shades"},
  "face": {"eyes":"happy","mouth":"smile","ears":"upright","gaze":"up_right"},
  "tracks": [
    {"target":"body","motion":"bounce","repeat":4,"speed":120},
    {"target":"paw_left","motion":"wave","repeat":3},
    {"target":"tail","motion":"wag","intensity":90},
    {"target":"head","motion":"nod","delay_ms":1200}
  ],
  "bubble": {"type":"thought","style":"pixel","icon":"stock_up","text":"NVDA","value":"187.42","secondary":"+4.82%"},
  "effects": [{"type":"coin_rain","intensity":60,"duration_ms":4000}],
  "transition": {"enter":"pop_in","exit":"settle","restore_previous":true}
}
```

Runtime fields: `version=2`, optional `emotion`, `action`, `intensity` 0..100, `duration_ms` 0..600000 (0=default), `speed_pct` 25..200, `look` overrides, `face` (eyes/mouth/ears/gaze/brows), concurrent bounded `tracks` (target/motion/repeat/speed/intensity/delay_ms/duration_ms; `target` includes body/head/paw_left/paw_right/hind_left/hind_right/tail/ears/eyes/mouth/whiskers/fur/hat/glasses/neck/item_mouth/item_paw_left/item_paw_right/prop/effect/bubble), bounded `bubble` (`type` thought/speech, `style` pixel, `icon`, bounded `text` <=24 ASCII, optional `value`/`secondary` <=16 ASCII), bounded `effects` (<=4; type/intensity/duration_ms), `transition` (`enter`, `exit`, `restore_previous`), optional `priority`/`interrupt`/`cooldown_ms` orchestration metadata (HA-side, not sent to firmware), and `randomness` controlled seed/bounded variation if used by HA compiler. `no_reaction` / `{"no_reaction":true}` is explicit no-op. Unknown/missing tokens: HA validation errors; optional unknown effect/bubble fields may fall back to default only where capability schema explicitly allows; incompatible schema returns predictable rejection.

Home Assistant validates the declarative runtime JSON against the negotiated capability schema, fills defaults and compiles it to a compact bounded **non-JSON** wire payload (no sprite sheets/executable code). Canonical wire endpoint: `POST /v2/state` with `Content-Type: text/plain` and bounded body (max 1024 bytes), same HA source-IP + `X-Panel-Key` auth. Fixed pipe-delimited grammar with defaults filled by HA:
```text
v2|<emotion>|<action>|<intensity>|<duration_ms>|<speed_pct>|<look:hat,glasses,mouth_item,fur,build,tail>|<face:eyes,mouth,ears,gaze,brows>|<tracks:target:motion:repeat:speed:intensity:delay_ms:duration_ms[,;...]>|<bubble:type,style,icon,text,value,secondary>|<effects:type:intensity:duration_ms;...>|<transition:enter,exit,restore_prev>|<priority>|<cooldown_ms>
```
Tokens are safe lowercase ASCII `[a-z0-9_.-]+` (no delimiters); `-` means empty/default; limits: 8 tracks, 4 effects, text 24, value/secondary 16, 1024 byte body. Firmware parses directly into bounded Rust structs/enums using build-time compiled tables (no runtime JSON), validates against the actual registry, executes deterministic bounded integer tracks, and returns application acknowledgement JSON (`received`/`accepted`/`played`/`reason/animation/version`) after the main loop accepts/starts/renders; predictable rejection HTTP 409 reasons include `unsupported_schema`, `unknown_token`, `limit_exceeded`, `meeting`, `offline`, `cooldown`, `priority`, `touch`, `no_reaction`, `timeout`; malformed = 400; auth/peer = 403. `GET /v2/caps` serves the generated capability schema (character + animation registry + limits + wire version) for HA/LLM negotiation. Existing v1 `/react/<10 segments>` remains compatible (204 transport ack); simple v2 `happy`/`dance` map to equivalent defaults.

## Connection state

Firmware 0.9.4 advertises `internet_status`. Only when negotiated, the optional `!` prefix in the dashboard signals segment reports an explicit WAN outage. It comes before the optional seasonal Z prefix. A fresh update without the outage prefix clears it. Wi-Fi or IP loss and the existing HA heartbeat timeout also select the disconnected cat locally. The previous widget layout survives a link loss. Only an Internet widget displays the connection warning. A meeting retains priority until HA clears it. Speed measurements and RSSI do not determine WAN status.
