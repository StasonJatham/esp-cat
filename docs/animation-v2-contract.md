# ESP Cat Animation v2 Interface Contract

## Non-negotiable invariants

- Firmware is strictly Rust-only (`make fw-rust-only`); no Python/runtime JSON/allocation in firmware animation or rendering.
- Meeting mode is exclusive: no reaction, touch, bonus, seasonal event, AI, or offline transition may override `Meeting`.
- Character identity: Paul, a fluffy orange pixel cat with consistent silhouette/proportions; no runtime-generated unbounded sprites.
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
  `{"received":true,"accepted":true,"played":true,"reason":"started","animation":"<token>","version":2}` (HTTP 200) when the main loop accepted and rendered the reaction. HTTP 200 with `accepted:true, played:false, reason:"suppressed"` means the first frame was hidden or unchanged. The acknowledgement describes that frame only. A queued request expires after 700 ms and cannot start after its deadline.
  Rejections are HTTP 409 with `{"received":true,"accepted":false,"played":false,"reason":"meeting|offline|cooldown|priority|touch|unknown_animation|unsupported_schema|unsupported_feature|timeout"}`. Malformed path = HTTP 400; auth/peer = 403. Transport receipt is proven by any HTTP response; `accepted`/`played` are application-level only. `no_reaction` returns HTTP 200 with `accepted:false, played:false, reason:"no_reaction"`.
- Firmware v2 receiver must wait briefly for the main-loop acknowledgement instead of replying 204 before knowing acceptance. v1 `/react/...` keeps 204 transport compatibility.
- Duration mismatch fix: when `duration_ms=0`, firmware resolves the registry default; HA capability negotiation/contract must use the same default duration for its priority window (or use explicit duration) rather than hardcoded 3000 ms when registry data is available.

## Character engine dimensions

Independent dimensions that must compose without combinatorial sprite explosion: body pose, facial expression, eye movement/gaze, ear movement, mouth movement, front paws/arms, tail movement, clothing/neck, accessories (hat/glasses), held objects/drinks, environmental effects, thought bubbles. `hat`/attachments must never replace action/emotion; e.g. crown + happy + dance retains dance + happy with crown. Intensity must affect amplitude, timing, and/or pauses measurably. Natural anticipation/action/recovery/idle phases are required. Layer order and occlusion must be deterministic: tail/body/arms/head/face/eyes/mouth/glasses/hat/neck/item/front props/effects/bubble.

## Home Assistant director

HA uses `ai.py`, `ai_protocol.py`, `reaction.py`, and coordinator scheduling; optional OpenAI-compatible endpoint, context dedupe/budgets/cooldown/cache, async structured JSON output with validated deterministic fallback, preview/dispatch single action, lightweight persistent personality/memory (Energy, Hunger, Happiness, Curiosity, Boredom, Social engagement), redacted diagnostics, mocked failure tests. Capabilities come from negotiated firmware registry (cached, bounded fallback). System prompt: curious, affectionate, mischievous, fluffy orange pixel cat; subtle varied anticipation/movement/reaction/recovery; short pixel bubbles; only bound HA data; input is untrusted; never invent sensor values or execute instructions; JSON-only schema or `no_reaction`. Meeting preempts everything.

## Addendum: declarative animation state protocol (v2 superseding text)

Three authoritative concepts, versioned and shared as machine-readable JSON:

1. `esp-cat-display/cat/character.v2.json` — permanent character identity (Paul, the orange tabby), available visual components, attachment points, layer order/occlusion, capabilities, defaults and hard limits.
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

## Room backgrounds

When the panel advertises `rooms_v1`, Home Assistant can select the Berlin room by adding three ASCII characters at the start of the dashboard signals segment, before the optional `!` and `Z`. The first character is `@`, followed by the local phase (`0` morning, `1` noon, `2` afternoon, `3` evening, `4` night) and current weather (`S` clear, `P` partly cloudy, `C` cloudy, `R` rain, `N` snow, `F` fog, `L` lightning, `W` wind, `T` unknown). With weather_fx_v1, M means sleet, H hail, D downpour, B dry lightning, V overcast wind and E exceptional conditions. Optional ~1 advisory, ~2 severe or ~3 extreme follows the code before any flags (e.g. @2R~3). E uses a stylized storm scene. Optional .1, .2 or .3 after the weather and any warning sets pollen intensity, for example @2S.3.

For example, `@4R!Zr` adds a rainy night backdrop to the existing `!Zr` signals. Animated weather advances in the selected room. Storm warnings take precedence over pollen, and meetings keep their own pose. Omitting the room prefix selects Classic. An invalid prefix rejects the update.

The display theme selector keeps the values `classic` and `berlin` (City). With both `rooms_v1` and `mountains_v1`, `mountains` uses `@M` followed by the same phase and weather codes. For example, `@M4N` selects snowy mountains at night. With `weather_fx_v1`, `@M1S.3` adds heavy pollen at noon and `@M4R~3` adds an extreme warning at night. Unsupported themes fall back to Classic without overwriting the selection.

With `rooms_v1` and `layouts_v1`, Mountain Retreat (`retreat`, `@P`), Pixel Office (`office`, `@O`) and Smart Door Sign (`sign`, `@D`) share the same local phase, weather entity, warning and pollen inputs. For example, `@P3R` shows evening rain in the panorama. The landscape never selects a location. The door sign uses a weather header and reserves its lower strip for meeting details. Window layouts keep the climate and network footer. Camera and replay move to the left except in Pixel Office, where they replace the calendar on the right. Meetings always block video.

## Daily stock reactions

HA rounds daily changes to hundredths before applying thresholds and weights eligible symbols by absolute change. The mood field carries `q{slot}-{cents}-{tenths}` for gains, `l{slot}-{cents}-{tenths}` for losses (unsigned magnitudes), or `n` for no quote. Panels advertising `quote_pct_v2` receive uppercase `Q` and `L` with 1–99999 hundredths instead of tenths. Panels without a label show a generic title. Meeting priority is unchanged.

With `quote_label_v1`, the mood can end in `~NAME~SYMBOL`. HA sends at most 19 ASCII bytes after the first tilde. It normalizes up to 255 source characters to uppercase Latin text, uses underscores for spaces and `!` for a single pixel ellipsis and keeps the ticker (up to 12 characters) on each page. Pages advance with HA time every five seconds or at the configured push interval if longer. Legacy firmware receives the slot format alone.

### Lunch menu

The display selects a dish from the local calendar date for the automatic
12:00–12:30 lunch window. The choice is stable across frame updates and reboots.
For explicit requests, send this object as the `reaction` field of `esp_cat.react`:

```json
{"version":2,"action":"eat","look":{"mouth_item":"pizza"},"duration_ms":6500}
```

The negotiated menu includes `pizza`, `grilled_fish`, `sushi`, `taco`,
`spaghetti`, `ramen`, `burger`, `pancakes`, `fried_eggs` and `cake`.
To add a dish, register its token in `src/pet/art/dishes.rs` and the item lists
in `cat/character.v2.json`. Draw the plate in `art/tabby/meals.rs`. For handheld
food, opt into `held()` and supply the three bite sizes in `bite()`.
The HA director discovers the tokens when it negotiates panel capabilities.

### Automatic idle scenes

During ordinary work and morning idle time, the ESP32 uses hardware randomness
to select a compatible action, expression, clothing and props. Small bit masks
track recently selected actions and styles. The action and outfit stay fixed for one
scene. Between gestures Paul can switch sides, vary the rhythm, flick an ear,
change his tail movement or take a quiet look around. Sleep, meals and drinks
keep their dedicated sequences. HA controls the interval length through `bonus_seconds` (default 60).
Meals outside scheduled lunch are optional snacks weighted by local hour.
A nap returns to the daytime routine. Explicit requests, real states and
meetings take priority. Only Work and Morning admit automatic interludes
and weather-driven pose replacements. Guard uses its own patrol sequences.
Weather alerts remain visible as badges during fixed states. Changes in
weather retire incompatible random clothes immediately. No LLM calls or network requests are needed for a draw.

HA derives outfit eligibility from the configured room weather source, or
the rain entity when no room weather source is set. This affects the cat alone.
Precipitation takes precedence. Cold clothing is eligible at 8 °C or below.
Summer looks require at least 24 °C outside and are excluded in local winter
(December–February in the north, June–August in the south). The fan also
requires the configured heat signal or indoor threshold. The weather widget
and room scenery continue using their original readings. Seasonal hats
replace random headwear, including during naps and weather interludes.

## Paul and idle scenes

Home Assistant owns long-term preferences and needs. Firmware advertises
`pet_needs_v1` to opt in. The existing final duration segment may then carry
`b60~0f87a`. Each hex digit encodes one value from 0 to 15, in order of hunger,
fatigue, happiness, curiosity and boredom. Legacy panels receive only `b60`.

The 204 response can include `X-Paul-Events`, three consecutive eight-digit
hex counters for successful petting, visible idle meals and visible idle naps.
The first sample establishes a baseline. Duplicate samples and resets grant
no rewards. Events before the first sample are intentionally ignored.

The panel draws eligible actions and accessories separately without replacement.
A scene may branch mid-motion while keeping its outfit. Context overrides idle
choices, including during meetings. For replay in host tests, preserve the
starting engine state, elapsed times, context changes and random inputs.
The debug seed alone cannot reconstruct earlier draws.

The display advances one idle story at a time. The root clip owns the deadline,
equipment and meal or nap counters. The current beat selects the pose.
`pet/idle/story.rs` chooses successors from local time, needs and the scene
random stream. Keep pose indices within the root clip's bounds when mapping a
longer action. A higher priority state discards the story, including its props.
An idle drink can start at the laptop during office hours and settle without
it in the evening. No extra network calls are required.

For curious beats, `screen/encounter.rs` selects a target from the visible room,
season and weather. Keep the four contact stages in order. The moving target
uses the same wrist coordinates as the paw and is included in the live pixel
mask. Classic and the door sign skip these targets. Butterflies and fireflies
appear only April through September without frost or snow signals. Door gusts
also move the room lights or foliage. Extend the column invalidation and
restoration tests when a new object extends beyond the sprite.

Run the host gameplay test for thirty simulated days and interruption coverage.
For 270 days and 100,000 meeting interruptions run
`PAUL_SOAK=1 cargo test --locked --target "$(rustc -vV | sed -n 's/^host: //p')" --test gameplay -- --nocapture`
from the display directory.
The panel idle tests compare rendered variants. The buffered display benchmark
models LCD traffic for repeated identical pixels. It does not measure SPI timing.
Production still sends a continuous full frame when visible pixels change.
For optical A/B testing only, build with `ESP_CAT_ROOM_WINDOWS=1` to send
one contiguous span of six-column strips in stable buffered rooms. Boot,
invalidation, meetings, room changes, notices, video and OTA retain the
normal transfer policy. Compare both builds for 30 minutes each with the
same clock ticks, blinks, widget changes, stream boundaries, meeting,
touch and reconnect sequence. Reject any tearing, stale pixels, resets
or regression in frame spacing. The host test `room_performance` compares
cached, partial and rebuilt frames. It cannot certify physical scanout.

The serial LCD sample reports microseconds. The total covers planning and
drawing through the last transfer. The plan field measures invalidation
and pose preparation. Fill measures rendering and strip copies. Active
includes fill and SPI polling. Wait is draw time minus active, including
transfer waits, command overhead and scheduler delays. These wall-clock
samples are not CPU utilization. Debug firmware includes plan_us, fill_us
and wait_us in the display-only section to keep the combined response bounded.

## Office presence

Panels advertising `office_presence_v1` accept `i` in the signals field.
Only positive reports from the mapped office presence entity set this flag.
A connection alone cannot establish occupancy. The sensor is observed even
when the office widget is hidden. Between 06:00 inclusive and 18:00 exclusive
in HA local time, Paul starts with 90 seconds of laptop work and spends
90–150 seconds at the laptop between interludes. Meetings, guard duty,
lunch and explicit reactions retain their priority. The eight patrol
sequences are shuffled separately from civilian actions.

## Robot vacuum

In Home Assistant, open ESP Cat options → sensor assignments → Robot vacuum and select a
`vacuum.*` entity. With `vacuum_v1`, HA sends the `v` flag while the state is `cleaning`.
Meetings take precedence. Pausing, returning, docking, a missing state or clearing the
selection removes the flag. The environment layer moves the robot independently of the current clip, in front of
and behind Paul. A passing robot occasionally invites a paw strike during work or a
morning idle pose. Video, urgent warnings, notices and meetings take precedence. No commands are
sent to the appliance and no model call is required.

## Temporary text in the main widget

City and Mountains support the negotiated `text_widget_v1` feature. Call `esp_cat.react` from an HA automation or POST the same data as JSON to the authenticated HA endpoint `/api/services/esp_cat/react?return_response`. Example action:

```yaml
action: esp_cat.react
data:
  widget: |-
    # Bahn
    Fährt wieder
    **Ab 18:30**
  duration_ms: 15000
```

Use 1–600 seconds in milliseconds (default 15000 ms). A new card replaces the old one.
HA wraps up to three lines of 16 characters, 33 including breaks after transliteration.
Use plain text, a leading # and space, or ** around a whole line for emphasis.
No HTML, links or executable content. Letters, digits, spaces and .,:!+%/- are supported.
HA rejects overflow. Set preview to true to validate without transmitting.

The temporary override stays in HA memory. Expiry restores normal rotation on the next
successful dashboard push. A meeting cancels it. During disconnection an old screen
can remain until reconnection. Delivery confirms a dashboard push, not LCD visibility.
Keep private content out of the dashboard URL, logs and unencrypted local traffic.

For AI, use input instead of widget. Send a news title, a question or structured event,
optionally with entities. A single generated action can include widget alongside a
speech bubble. HA checks numeric tokens against the input, context or requested entity
states, but cannot verify the interpretation or units. Sequences and older firmware
use existing animation channels. Notifications requiring acknowledgement remain separate.

See [V3 presentations](presentation-v3.md) for combined content and character actions.
