# ESP Cat

[Signed Wi-Fi updates and dual-slot USB provisioning](../docs/ota/README.md)

ESP32-S3 desk panel for the office: a 480×320 LCD with Paul, our orange pixel cat, live room climate, WAN rates with optional HA ping (orange from 50 ms, red from 100 ms), clock/date, meeting timer, and Home Assistant mood/reaction events.

![Panel preview: night and day](docs/preview.png)

This directory is the firmware project. The Home Assistant integration lives in `../esp-cat-ha-plugin/custom_components/esp_cat/`.

## Hard rule: firmware is Rust-only

The ESP board runs strictly Rust (`no_std`, allocation-free runtime). Python is forbidden anywhere in `esp-cat-display/`: no `.py` files, no embedded Python, no Python runtime or code generation. Python is allowed only in Home Assistant plugin/dev tooling outside `esp-cat-display/`. `make fw-rust-only` / `esp-cat-display/scripts/rust-only.sh` enforces this and `fw-test`/`fw-build` run it automatically.

## Project structure

```
esp-cat/
├── esp-cat-display/                     This crate (lib + ESP32 binary, Rust-only)
│   ├── Cargo.toml / Cargo.lock   Crate manifest + lockfile
│   ├── build.rs                  Build-time asset baker + cat JSON loader/codegen
│   ├── build/
│   │   ├── json.rs               Strict build-time JSON parser
│   │   ├── cat.rs                cat/states.json validation, codegen, bake poses
│   │   └── duration.rs           Shared JSON duration validation (100..600000 ms)
│   ├── cat/states.json           Data-driven emotions/actions/expressions/looks/durations
│   ├── .cargo/config.toml        Default Xtensa target + linker script flags
│   ├── art/tabby/                Build-time pixel-cat renderer (48×224 sprites)
│   │   ├── mod.rs                Painter, palette recolor, outline, canvas scaling
│   │   ├── palette.rs            Fur palettes and outline styles
│   │   ├── body.rs               Body build (slim/normal/fluffy) and sleep poses
│   │   ├── tail.rs               Tail styles (classic/fluffy/short) + gyration
│   │   ├── arms.rs               Arms/paws (down/wave/hold) + stretch
│   │   ├── head.rs               Head shape and ears (pointed/folded/tufted)
│   │   ├── eyes.rs               Eye/expression shapes
│   │   ├── mouth.rs              Mouth/nose expressions (including eat/sip)
│   │   ├── glasses.rs            Glasses (round/shades/nerd/hearts/aviator/monocle)
│   │   ├── hats.rs               Hats/headwear (headset/cap/beanie/crown/party)
│   │   ├── neck.rs               Neckwear (scarf)
│   │   ├── item.rs               Mouth/held items (cookie/fish/straw/mug/espresso/latte/croissant/donut/strawberry)
│   │   └── props.rs              Pose props (laptop, bowl, door, coins, hearts, butterfly)
│   ├── src/
│   │   ├── lib.rs                Host-testable library surface
│   │   ├── main.rs               ESP32 init: LCD/touch setup + main loop
│   │   ├── net.rs                WiFi tasks, HTTP receiver, /logs streaming, /react route
│   │   ├── display.rs            SPI LCD driver and DMA strip streaming
│   │   ├── screen.rs             Column layout and panel compositing
│   │   ├── state/
│   │   │   ├── mod.rs            Public state re-exports
│   │   │   ├── data.rs           Data snapshot, Mood, wall clock, pet context
│   │   │   ├── parse.rs          HA payload + /react parsers, validation, signals/epoch
│   │   │   ├── auth.rs           HTTP key auth, /logs policy, IPv4 helpers
│   │   │   └── timer.rs          Earliest-start meeting timer
│   │   ├── logbuf/
│   │   │   ├── mod.rs            Level/Entry/constants + log macros
│   │   │   ├── ring.rs           Static ring, locking, clock anchoring
│   │   │   └── json.rs           OTLP JSON writer + stack Buf
│   │   └── pet/
│   │       ├── mod.rs            Pet scheduler: Engine, reactions, priorities
│   │       ├── schema.rs         Shared Context/Feelings/Clip/Mode/Frame schema
│   │       ├── bake.rs           Build-script-only pet module facade
│   │       ├── reaction.rs       Reaction token parsing/mapping + duration resolution
│   │       ├── art.rs            Composable CatLook part enums, tokens, pose helpers
│   │       ├── catalog.rs        Clip registry + sprite offsets
│   │       ├── catalog/blocks.rs Shared step blocks + REACT/drink presets
│   │       └── catalog/*.rs      One animation clip per file
│   ├── tests/panel.rs            Host integration tests
│   ├── examples/preview.rs       Off-device PPM renderer (day | night)
│   ├── scripts/                  build / test / preview / flash / logs helpers
│   └── docs/                     preview.png + extending-animations.md
├── esp-cat-ha-plugin/
│   └── custom_components/esp_cat/ HA integration
└── docs/                         security.md
```

## How the cat works

The pet is a deterministic, allocation-free scheduler (`src/pet`) combined with a build-time sprite renderer (`art/tabby/`):

- `Engine` tracks context (online, meeting, door, guard, cold, gain, hour, signals), feelings (tired, hungry, happy, curious, bored, work minutes), an active reaction, and a clip state machine.
- Clips are registered once in `src/pet/catalog.rs`. Each clip defines its trigger, priority, mode (Base/Bonus/Event/Tap/React), cooldown, frame steps, speech bubble, and pose function.
- At build time `build.rs` walks the same catalogue, validates `cat/states.json`, bakes every frame into column-run assets (`OUT_DIR/assets.rs`), and emits generated reaction tables (`OUT_DIR/reaction_tables.rs`). Firmware and build script share one catalogue, so sprite offsets cannot drift.
- At runtime `screen::column` writes 320-pixel columns directly into a DMA strip. There is no framebuffer; day/night themes and speech bubbles are baked variants.
- Meeting (255) always wins. When online, temporary reactions (85) can interrupt Door (84) and Guard (83). On expiry, the current sensor state determines which pose resumes. Bonus/event clips (gain, hearts, chase, rain, heat, box, Christmas, break) run between idle gestures.
- Speech/thought bubbles are baked per clip from `Clip::bubble` (`Text` or `Quote`). Adding a clip with a `Bubble::Text` needs no baker or renderer edits. `Quote` uses a pixel-font thinking bubble for the stock name, live price and change percentage.
- Shared gesture building blocks (`BLINK`, `SWISH`, `FLICK`, `micro()`, `POP`, `REACT`, `coffee_steps`, `coffee_pose`) live in `catalog/blocks.rs`. See [docs/extending-animations.md](docs/extending-animations.md).

Signals: the live HTTP payload supplies online, meeting/active, door, guard, cold, gain, clock, date, climate, and WAN rates, plus optional signal letters. `PRESENT` is derived from `online && !active`; `HOT` only from the HA signal `h`; HA selects at most one holiday outfit via A–L (upper four bits of the existing signal word); `r` enables rain/umbrella, `p` enables parcel/box. Coffee signals are exclusive per report: `k` normal coffee (`Context::COFFEE`, mug), `e` espresso (`Context::ESPRESSO`, small cup), `l` latte macchiato (`Context::LATTE`, tall glass); HA sends exactly one coffee letter while a drink is within its 10-minute window. Morning yawns are a separate bonus gesture with a 45 s cooldown.

### Composable cat parts

`Pose` keeps the existing clip fields (`x`, `y`, `gaze`, `gaze_y`, `eyes`, `twitch`, `mouth`, `tail`, `stretch`, `curl`, `typing`, `prop`, `paint`) and adds `look: CatLook` (default in `sitting()`/`bob()`). `CatLook` covers:

- `ears` (`pointed|folded|tufted`) and `head` (`round|fluffy`)
- `mouth` expression (`neutral|smile|open|chew|sip`) alongside `Pose::mouth` for legacy clips
- `hat` (`none|cap|beanie|crown|party|headset|chef|beret|wizard`) and `neck` (`none|scarf`)
- `glasses` (`none|round|shades|nerd|hearts|aviator|monocle`)
- `item` (`none|cookie|fish|straw|mug|espresso|latte|croissant|donut|strawberry`)
- `build` (`slim|normal|fluffy`), `arms` (`down|wave|hold`)
- `tail` style (`classic|fluffy|short`) plus `Pose::tail` gyration
- `fur` (`orange|gray|black|cream`) and `outline` (`normal|bold|soft`)

Layers render in z-order tail → body → arms → head → eyes → mouth → glasses → hat → neck → item → props → paint callback, then optional bold outline thickening. Every variant renders inside the 48×40 cat canvas; `build.rs` validates the full look-token matrix, expression/part matrix, and all reaction clip frames at build time. Adding a new hat/glasses/item/fur/build/tail/eye/mouth variant requires Rust changes in `src/pet/art.rs` and the matching layer file in `art/tabby/`.

## Data-driven reactions (`cat/states.json`)

`cat/states.json` is the single source of truth for canonical emotions/states, actions, expressions/faces, look presets/defaults, reaction clip poses, and their default durations. Adding or remapping an emotion/state/action to existing expressions/parts/clips requires only a JSON edit + rebuild; no Rust code change. New visual parts still require Rust.

JSON schema (`schema_version: 1`):

- `defaults`: `emotion`, `action`, `intensity` (0..100), `duration_ms` (100..600000)
- `look_tokens`: exact token lists for `hat`, `glasses`, `item`, `fur`, `build`, `tail`; build.rs fails on missing/unknown tokens relative to Rust part enums
- `look_defaults`: default tokens for the six look dimensions; `look_presets.base` must match them
- `expressions`: named face/pose sets with `eyes`, `mouth`, `arms`, `ears`, `head`, `outline` tokens
- `look_presets`: named presets with six look tokens, optional `clip` (baked preset clip) and optional `duration_ms`; every non-default look token must be covered by a preset with a clip
- `reaction_clips`: map snake_case React clip IDs (must exist in catalog as `Mode::React`) to `base` (`bob|sitting|dance|bounce|shiver`), `expression`, `look` preset, and optional `duration_ms`; every React clip must have an entry
- `emotions`: token -> `{ "clip": "<clip>", "duration_ms"?: <ms> }`; canonical tokens are required, extras allowed
- `actions`: token -> `{ "clip": "<clip>"|null, "duration_ms"?: <ms> }`; `null` falls back to the emotion's clip; canonical tokens required, extras allowed

`build.rs` parses JSON strictly (no new crate), validates tokens/clips/required canonical entries/durations, emits `reaction_tables.rs` for runtime parsing/mapping/look presets/durations/expressions, and bakes JSON-defined reaction clip poses. The firmware runtime never parses JSON and stays `no_std` allocation-free. Preview/test/build commands:

```sh
make fw-rust-only
esp-cat-display/scripts/test.sh
esp-cat-display/scripts/preview.sh preview.ppm work 0
ESP_CAT_PREVIEW_PATH='/21.77/off/42.61/140023122026/above_horizon/34.3/7.8/disabled/-/69/n//1798095000/0=clock:1400,1=calendar:-,2=room_status:BUERO,3=pet:-,4=meeting:-,5=sensor:21.77:C:thermo:ROOM_TMP:0,6=sensor:42.61:pct:drop:HUMIDITY:0,7=sensor:34.3:mbit:down:WAN_DOWN:0,8=sensor:7.8:mbit:up:WAN_UP:0' esp-cat-display/scripts/preview.sh widgets.ppm work 0
WIFI_PASSWORD=... PANEL_KEY=... esp-cat-display/scripts/build.sh
```

See `.agents/skills/esp-cat-extension/SKILL.md` for the JSON-only vs Rust-required extension checklist.

## Reaction protocol

Firmware accepts reactions from the Home Assistant IP (`HA_IP`) on TCP 8080:

```
POST /react/<emotion>/<action>/<intensity>/<duration_ms>/<hat>/<glasses>/<mouth_item>/<fur>/<build>/<tail> HTTP/1.1
X-Panel-Key: <PANEL_KEY>
```

- `emotion`: canonical JSON emotion/state token; defaults include `neutral|happy|excited|curious|loved|surprised|sad|sleepy|hungry|cold|angry|scared|proud|bashful|relaxed` plus extra JSON states such as `christmas`, `coffee`, `espresso`, `latte`
- `action`: canonical JSON action token; `auto|idle|wave|dance|eat|drink|jump|sleep|look|purr|shiver|patisserie|artist|magic|sweetheart|pilot` plus JSON extras such as `coffee|espresso|latte`; `auto`/`idle` use the emotion mapping
- `intensity`: integer, clamped to `0..100`
- `duration_ms`: integer milliseconds or `-`; `0`/`-` uses the JSON-defined default duration for the selected clip/action/emotion (fallback `defaults.duration_ms`); explicit nonzero values clamp to `100..600000` ms
- `hat`: `none|cap|beanie|crown|party|headset|chef|beret|wizard`
- `glasses`: `none|round|shades|nerd|hearts|aviator|monocle`
- `mouth_item`: `none|cookie|fish|straw|mug|espresso|latte|croissant|donut|strawberry`
- `fur`: `orange|gray|black|cream`
- `build`: `slim|normal|fluffy`
- `tail`: `classic|fluffy|short`
- Response: `204 No Content`, connection closed; malformed request `400`; wrong key or non-HA peer `403`
- The action or emotion selects the baked clip. Hat, glasses and mouth-item layers follow its head anchor on the LCD. Meeting mode clears reaction accessories.
- Priority/cooldown orchestration is handled by Home Assistant and is not in the `/react` path. Firmware reaction clips use internal priority 85 (above Door, Guard, Cold and Work. Touch petting takes over) and a 1 s internal clip cooldown; meeting/offline preempt reactions, and active reactions expire back to the current base clip.

## Hardware and firmware

- MCU: ESP32-S3 (16 MB flash, 8 MB PSRAM)
- Display: 480×320 LCD over quad SPI (40 MHz), pins SCK 47, SIO0 21, SIO1 48, SIO2 40, SIO3 39, CS 45, backlight 1
- Video requires ESP Cat HA plugin 2.4 or newer. The middle-right video widget streams through separate fixed 27,648-byte receive and display buffers. A bounded 52 KiB compressed packet buffer supports lossless zlib differences. The first frame resets the reference on each connection. No clip is cached on the ESP32.
- Touch: I²C addr `0x3b` (SDA 4, SCL 8), IRQ 11. Corner tap (x 256–320, y 402–480) toggles day/night theme; other taps trigger the petting clip when online
- WiFi station: SSID from `WIFI_SSID`; password is read at compile time from `WIFI_PASSWORD` (not stored in the repo)
- HTTP receiver: port 8080; state POSTs and `/react` accepted only from Home Assistant (`HA_IP`); `/logs` allowed only from that HA IP or an optional compile-time `LOG_CLIENT_IP`; requests require constant-time `X-Panel-Key: $PANEL_KEY` auth
- Panel address used by HA: `http://<panel-ip>:8080/...`
- Security: the build uses OpenSSL to derive a SHA-256 verifier for `PANEL_KEY`. Flash contains the verifier and `WIFI_PASSWORD`, and the panel speaks plaintext HTTP; the HA-IP allowlist is not TLS. Flash reads reveal secrets. See [docs/security.md](../docs/security.md) for the threat model and mitigation checklist.

### Wi-Fi recovery

The panel needs the local network to reach Home Assistant. Losing internet access alone leaves the local dashboard running. No external connectivity checks are sent.

The station retries indefinitely. Association and IPv4 setup each have a 20-second deadline. Retry delays start at 0.5–1 second, double with jitter and cap at 30–60 seconds. A minute of stable connectivity resets the delay. Three consecutive stalls restart the radio driver. Ordinary access point absence only triggers retries. The HTTP listener follows DHCP changes. A local HA outage leaves Wi-Fi connected while the panel waits for dashboard updates.

### Building firmware


Use [espup](https://github.com/esp-rs/espup) for Espressif Rust with rust-src. Install [Xtensa GCC esp-15.2.0_20251204](https://github.com/espressif/crosstool-NG/releases/tag/esp-15.2.0_20251204) for your host and put its bin directory on PATH.

```sh
cargo install espup --locked
espup install --targets esp32s3 --toolchain-version 1.100.0.0
. "$HOME/export-esp.sh"
make ci
```

Run these commands from the repository root. The build uses jq to remap absolute source paths and checks the Rust compiler and linker versions before compiling with the committed Cargo.lock. A standalone toolchain may instead set ESP32_RUST_ROOT to a directory with cargo/bin and rustc/bin. Host tests and previews always use the host toolchain. The app descriptor defaults to the Unix epoch for reproducible builds. Set SOURCE_DATE_EPOCH to a fixed release timestamp if needed. The CI image contains dummy credentials. Never flash it.

For a real firmware build use private environment variables.

```sh
export WIFI_SSID='your-wifi' HA_IP=192.168.1.10 HA_PORT=8123
read -rsp 'Wi-Fi password: ' WIFI_PASSWORD && echo
read -rsp 'Panel key: ' PANEL_KEY && echo
export WIFI_PASSWORD PANEL_KEY

esp-cat-display/scripts/build.sh   # release ELF: target/xtensa-esp32s3-none-elf/release/esp-cat
esp-cat-display/scripts/flash.sh   # optional: flash over USB (PORT=/dev/cu.usbmodem...)
```

Notes:
- Default builds read the checked-in label masks from `build/labels.raster`. After changing label text, position or size, run `ESP_CAT_FONT='/System/Library/Fonts/Supplemental/Arial Bold.ttf' make labels` at the repository root, inspect `make preview matrix` and commit the masks. Only this regeneration step needs skrifa, ab_glyph_rasterizer and the reference font (SHA-256 `d72db21f9242aedd6b917d8549ad5921766b24d5f8d0becfda2ff4c620b3c2e0`). No font file is distributed.
- `build.sh` prefers `CARGO_TARGET_XTENSA_ESP32S3_NONE_ELF_LINKER`; otherwise it searches `ESP_IDF_TOOLS_PATH` / `IDF_TOOLS_PATH` for `xtensa-esp32s3-elf-gcc`, then `PATH`. Set one of those or the explicit linker variable if the toolchain lives elsewhere.
- Overrides: `ESP32_RUST_ROOT`, `RUSTC`, `CARGO_HOME`, `CARGO_TARGET_DIR`, `CARGO_TARGET_XTENSA_ESP32S3_NONE_ELF_LINKER`, `ESP_CAT_FONT`. `CARGO_HOME` is your normal Cargo home; the scripts do not force a temporary cache or offline mode, so set `CARGO_HOME`/`CARGO_NET_OFFLINE` yourself if needed. Optional compile-time `LOG_CLIENT_IP=<ip>` allows `/logs` from one extra client address; an invalid value logs a warning and falls back to HA-only access.
- `esp-cat-display/scripts/flash.sh` flashes the built ELF directly. To create a merged flash image at `0x0`, use the bundled `espflash` from the same toolchain (`espflash save-image --chip esp32s3 --merge --skip-padding <elf> firmware.bin`).
- Back up the original firmware before flashing. Keep that backup out of Git.

### Host tests and preview

The panel logic compiles and runs on the host without hardware:

```sh
esp-cat-display/scripts/test.sh
# target defaults to the host triple from `rustc -vV`; override with HOST_TRIPLE=<triple>

esp-cat-display/scripts/preview.sh preview.ppm work 0
# scenes: work | meeting | door | guard | cold | gain | coffee | espresso | latte | any registered v2 animation; frame selects a pose frame
```

Preview output is a 960×320 PPM (night on the left, day on the right). Convert with `sips -s format png preview.ppm --out preview.png` or `ffmpeg`.

Tests cover:
- HA payload parsing, plugin payload contract, overlapping session timer logic, `/react` parsing, clamping, auth and malformed tokens (`src/state/`)
- every baked cat sprite against the DMA strip cache, day and night; look/coffee sprite non-empty and distinct variation
- JSON generated tables, duration range validation, christmas 60 s default, coffee/espresso/latte mappings
- reaction mapping for all canonical emotions/actions, look preset mapping, Engine reaction start/expiry/default duration/override/clamps/priorities/touch/meeting/offline/cooldown
- layout isolation outside the cat area and tinted active meeting panel
- pet scheduler priorities, cooldowns, gestures returning to rest, touch petting, coffee signal variants
- feelings progression, 90-minute break reminder, optional signal mapping
- clip catalogue frame-step invariants (run at build time too)
- log ring wrap, level filtering, JSON escaping and OTLP record format; HA wall-clock parsing
- HTTP route/level/auth/IPv4 parsing, source-IP policy, and payload timestamp/year validation

## Logging export (OTLP JSON)

Firmware keeps a static, allocation-free ring of the last 32 log entries (bounded message size, ~4 KB RAM) at Error/Warn/Info/Debug. The existing HTTP server on port 8080 exposes it as OTLP/HTTP JSON (`ExportLogsServiceRequest`), authenticated with the same `X-Panel-Key` using a constant-time comparison. `/logs` is served only to the Home Assistant IP (`HA_IP`) plus, if set at compile time, one optional `LOG_CLIENT_IP` address. An invalid `LOG_CLIENT_IP` logs a warning at boot and falls back to HA-only. Log export is bounded by a 2 s timeout and stops cleanly on socket errors. The endpoint is plaintext HTTP; `esp-cat-display/scripts/logs.sh` run from a non-HA machine needs a matching compiled-in `LOG_CLIENT_IP`, otherwise run it on the HA host:

```sh
# all levels (default); use ?level=info|warn|error to filter
export PANEL_HOST=192.168.1.50:8080
esp-cat-display/scripts/logs.sh debug
```

- Each record has `severityNumber`/`severityText`, escaped `body.stringValue`, `timeUnixNano` when HA wall time is known, plus `uptime_ms` and `seq` attributes.
- No heap, no per-request buffer allocation: records are formatted into a stack chunk and streamed over TCP.
- Forward to an OpenTelemetry collector without conversion:
  `esp-cat-display/scripts/logs.sh | curl -fsS -X POST -H "Content-Type: application/json" --data-binary @- http://otel-collector:4318/v1/logs`
- Logging covers boot/LCD, WiFi connect/disconnect/failures, IP, HA heartbeat loss, payload state transitions, mood/clip changes, touch/theme, and rejected HTTP requests. The panic handler only prints to serial and resets, so panics are not in the log ring. Export polling itself is not logged to avoid self-noise.

## Home Assistant integration

The Home Assistant custom integration lives in `../esp-cat-ha-plugin/custom_components/esp_cat/`. It is configured through the Home Assistant UI (config flow/options) and owns timers, entity mapping, retrying pushes, the 10-minute coffee window (including coffee type detection `k`/`e`/`l`), reaction priority/cooldown orchestration, and optional log fetching. See `../esp-cat-ha-plugin/README.md` for installation, configuration, and the current payload/signal mapping.

## Panel protocol

The device listens on TCP 8080 and expects:

```
POST /<temp>/<on|off>/<humidity>/<HHMMDDMMYYYY>/<above_horizon|below_horizon>/<down>/<up>/<headset|hold|disabled|without|empty|unclear>/<session>/<total_minutes>/<mood>[/<signals>[/<epoch_seconds>]] HTTP/1.1
X-Panel-Key: <PANEL_KEY>
```

- `session`: `s<seconds>`, `a<minutes>`, `-`, or 12-digit last-session stamp `DDMMHHMMHHMM` (day+month + start `HH:MM` + end `HH:MM` without colons, e.g. `241208590951` → `24.12.`, `08:59/09:51`)
- `mood`: `d` door, `g` guard, `c` cold, `q<symbol 0..3>-<cents>-<pct_tenths>` stock gain (e.g. `q3-12732-24` = NVIDIA 127,32 €, +2,4 %), `n` normal
- `signals` (optional): any of `r` rain, `s` snow, `u` sun, `o` overcast, `w` warm, `f` frost, `p` parcel, `h` hot, `k` normal coffee, `e` espresso, `l` latte macchiato (HA tracks a 10-minute window after a drink was made and sends exactly one of `k`/`e`/`l` while active); empty segment is accepted. A single additional uppercase code selects the occasional outfit in [HA configuration](../esp-cat-ha-plugin/README.md#holiday-outfits). Duplicate or unknown codes reject the request
- `epoch_seconds` (optional): UTC Unix timestamp in seconds after `signals`; HA sends it for wall-clock sync
- Response: `204 No Content`, connection closed

Theme toggle is local on the panel and resets when the `day` flag changes.

## Consolidated sources

This project merged:
- `brain-buero-panel/deploy/esp-cat-ha-plugin/buero-panel` — deployed panel firmware baseline
- `esp32-panel` — ESP32-S3 port, refined UI/cat art and the pet catalogue
- `.codex-task-data/panel.oWD2hV4D/petbase` — pet integration snapshot/reference build

Left out on purpose: old `.venv` symlink, build outputs, device backup binaries, stale preview GIFs/variants, and secrets. The new tree builds from source and is the only working copy going forward.

## v2 animation, widgets and debug interfaces (current repo)

- `GET /v2/caps` returns bounded capability JSON generated from the compiled registry (`esp-cat-display/cat/character.v2.json` + `animations.v2.json`), including animation defaults, motions, limits, `no_reaction` and `widgets_v2`/`panel_widgets` slot/type capabilities.
- `POST /v2/state` accepts compact bounded pipe payloads (<=1024 bytes) compiled by HA from declarative runtime animation JSON; `POST /v2/react/<animation>/<intensity>/<duration_ms>/<speed_pct>/<text>` remains supported. Responses distinguish received/accepted/played/rejected with JSON acks; Meeting/offline/touch/priority/cooldown remain deterministic invariants. Legacy `POST /react/...` and 11-segment state posts remain compatible.
- State POST may append an optional bounded widgets segment (<=512 bytes) for slots 0..8 (`clock`, `calendar`, `room_status`, `pet`, `meeting`, `sensor`) only after capability negotiation; invalid/oversized segments are rejected. See `../docs/panel-widgets-architecture.md`.
- `GET /debug?section=...` is compile-time gated behind non-default Cargo feature `debug-api` (development scripts enable it; release build requires `ESP_CAT_DEBUG_API=1` to opt in); it returns bounded read-only identity/runtime/display/reaction/network JSON with no secrets. See `../docs/debug-interface.md`.
- The production AXS15231B streams each changed frame in one continuous window using six-column DMA strips. Room themes reuse unchanged columns in a single 300 KiB RGB565 buffer allocated once in external PSRAM. Camera frames and notification overlays bypass the buffer. If allocation fails, the panel renders directly into DMA strips. Partial windows remain available for host tests only.
- The default dashboard uses the original baked typography and icons. Change the source entity in HA while retaining the matching unit and icon. The clock, BUERO label and four standard readings keep their original positions. Sensor labels remain metadata in these slots. A window alert adds a small marker. Custom widget types still use the overlay renderer.


### Door and drink scenes

The HA door helper owns the delay. While it is active, the cat wears a scarf, shivers and glances back at an open door, independently of the temperature. Meeting mode preempts this scene. The coffee clips use the mouth as their sip anchor and keep the paws on the cup throughout lift, sip and return.

Use `make preview` to build the host renderer. Its arguments are output path, scene and zero-based frame number. Try `door 2`, `espresso 3`, `latte 0` or `patisserie 1`.

## Weather timing

The normal bonus scheduler chooses a matching weather scene alongside other idle behaviors. A weather change only changes eligibility. Each weather clip has a ten-minute cooldown. Meetings, open-door and guard alerts preempt weather. Render `rain`, `snow`, `sun`, `overcast`, `warm` or `frost` using the host preview. The door and indoor cold scenes use a separate short one-pixel shiver with at least 18 seconds of rest afterwards.

### Doorstep video

Firmware 0.4.0 pairs with ESP Cat HA 2.3.0. Use the existing delayed person sensor. The HA integration sends a per-visit credential to the trusted panel and starts FFmpeg only when the panel opens its HTTP/1.0 stream. One connection carries 240×216 planar YUV410p frames, each 58,320 bytes. Frames stay in memory. The control socket remains available for regular updates and meeting interruption. The first complete frame switches the right widget to video. A stop command, lost connection or stalled frame restores the dashboard. The LAN transport uses plaintext HTTP, so keep both devices on a trusted network.

## Panel API

Open `http://<panel-ip>:8080/` for Swagger UI or download `/openapi.json`. Both GET routes are public on the panel network. The browser fetches integrity-pinned Swagger UI assets from jsDelivr. The endpoint list, example and JSON remain local and usable without internet. No online validator or interactive API submissions are enabled.

Run the example on the configured Home Assistant host with `PANEL_KEY` set privately. HTTP exposes credentials to observers, so use a trusted network. Read `GET /v2/caps` first. The panel accepts compiled text at `POST /v2/state`. Send declarative JSON through the HA integration.

Edit the route docstrings and examples in `build/openapi.rs`. Cargo generates both documents in the build output directory. Run `make fw-test` from the repository root to verify the sample against the firmware parser and check debug route visibility.

### Doorbell

The authenticated HA host sends an empty POST to `/v2/bell` with Content-Length 0. The display plays the baked bell animation for ten seconds with or without a video feed. HA owns clip selection and arbitration. Existing visitor streaming continues using the same buffer. Meeting and offline states clear the bell immediately.

For a ring during a meeting HA sends `POST /v2/bell/quiet` instead. The small amber icon stays in the left clock margin for 30 seconds. No video is requested and the meeting animation remains unchanged.

### Rooms

Choose the classic dashboard or the Berlin apartment under **Assign sensors → Weather and events** in ESP Cat for Home Assistant 2.14 or later. The plugin chooses the local solar phase and weather. Neither geographic coordinates nor weather credentials travel to the display. Without a local weather reading the window uses a neutral sky. The time, climate, meeting and internet widgets keep their existing sources.

The apartment uses the clock, weather, Wi-Fi, pet and meeting layout. A different upper or central widget layout, an opened message or a visitor video uses the classic positions to keep custom content and touch targets intact. Closing the message or video restores the room. A meeting retains the apartment and always shows the headset and timer.

Rust compiles the scenery in `build/rooms.rs` into shared RGB565 column assets. The render path in `src/screen/room.rs` composites the existing pet and widgets. To add a room, register its option and capability in HA and the wire decoder, supply its paint function, and test the layout and incremental redraw against a fresh frame in `tests/display_partial/widgets.rs`.

### Room information panel

Firmware advertising `idle_v1` accepts an optional `,K0,main,detail,` after the room weather suffix and before other signals. K is W (window), P (printer), B (bin), S (sunset), N (sunrise) or C (cat). The digit selects icon state. Main and detail allow 11 and 22 ASCII bytes, respectively. Underscore encodes space, ! encodes percent, ~ encodes ü and @ encodes ä. The HA integration selects the source, computes the values and omits the extension in meetings. The firmware enforces meeting priority independently.

Panels advertising `office_v1` also support E for combined charge and live watts, F for forecast Wh and local peak time, A for office and headset status, H for occupied time, R for PC and rack watts, U for UPS and T for a two-hour temperature trend. Example `,E1,9.7,1010_229,` shows 9.7% charge, 1010 W production and 229 W usage. The level digit controls the icon. These cards share the same bounded idle fields and meeting override.
