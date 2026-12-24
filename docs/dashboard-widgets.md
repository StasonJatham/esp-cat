# Dashboard widgets

Home Assistant edits seven fixed areas. Change a binding or widget without reflashing the display. Meetings and visitor video temporarily override center assignments.

| Area | Default | Wire positions |
| --- | --- | --- |
| Top left | Clock with seconds and date | 0 |
| Top middle | Outdoor weather and optional city | 1 |
| Top right | Panel Wi-Fi signal | 2 |
| Middle left | Animated cat | 3 |
| Middle right | Meeting summary | 4 |
| Bottom left | Office temperature and humidity | 5 and 6 |
| Bottom right | Download and upload | 7 and 8 |

Each bottom editor controls one card. Choose sensor and enable a second reading to keep both channels. A single reading can use the entire width. For backward compatibility the storage and wire format retain nine positions. The plugin maps Wi-Fi to room status and sends weather, normalized entity state, climate and internet as tagged calendar text. BLANK hides a position and WIDE reserves the second position for the first widget.

## Home Assistant options schema

Widget configuration is stored in a single clean options key, `panel_widgets`, a mapping
keyed by slot string `"0"` … `"8"`. Each slot is a mapping with these fields:

| Field | Values / cleaning | Purpose |
|---|---|---|
| `enabled` | bool, default `true` | Disabled areas use explicit blank markers |
| `type` | `clock`, `calendar`, `room_status`, `pet`, `meeting`, `sensor`, weather, wifi_rssi, entity_state, climate, internet | Widget type; invalid/empty falls back to the slot default type |
| `entity_id` | valid HA entity ID or empty | Sensor value entity, or optional room online-status entity |
| `label` | uppercase `[A-Z0-9_]{1,8}` or empty | Sensor short label (`_` renders as space); room_status fallback label |
| `unit` | canonical/safe token `[A-Za-z0-9._-]{1,12}` or empty | Unit override |
| `icon` | `thermo`, `drop`, `down`, `up`, `power`, `co2`, `window`, `wind`, `sun`, `bolt`, `generic` or alias | Sensor icon token |
| `alert_entity` | valid HA entity ID or empty | Truthy state sets the sensor alert flag to `1` |
| `text` | uppercase `[A-Z0-9_.-]{1,12}` or empty | `room_status` static override (`_` renders as space) |

Type-specific behavior:

- **`sensor`**: value comes only from the configured entity state; unit resolution is
  explicit `unit` override → resolved entity `unit_of_measurement` → slot default unit
  (`C`, `pct`, `mbit`, `mbit` for slots 5–8; `generic` for sensors placed in slots 0–4).
  When `entity_id` is empty on bottom slots 5–8, formatting falls back to the legacy role
  key (`temperature_entity`, `humidity_entity`, `wan_down_entity`, `wan_up_entity`).
  Icon defaults are `thermo`/`drop`/`down`/`up` for slots 5–8 and `generic` elsewhere.
- **`room_status`**: payload precedence is `text`, then `label`, then optional `entity_id`
  (`truthy` → `ONLINE`, falsy known state → `OFFLINE`, unknown/unavailable → `-`), else
  `-`. Lowercase/unsafe characters are cleaned to uppercase underscores.
- **`clock`**: `HHMM` from Home Assistant local wall time.
- **`calendar` / `pet` / `meeting`**: payload `-`; firmware renders the classic date/pet/
  meeting presentation from the existing state fields and timers.

Validation preserves entered values on errors in the UI: invalid entity IDs follow the
existing selector errors, while label/unit/icon/type/text/alert errors are reported on the
slot editor form. Cleaning sanitizes unsafe tokens so malformed config cannot inject wire
delimiters.

### Legacy flat keys (bottom sensor compatibility)

The previous bottom-only widget config keys `widget_<N>_<field>` for `N = 0..3`
(`entity_id`, `label`, `unit`, `icon`, `alert_entity`) are accepted on read and migrated to
bottom slots `5..8` (`slot = N + 5`). Canonical `panel_widgets` values take precedence when
both are present. Saving options stores only `panel_widgets`; old flat keys are not
re-written. Existing `temperature_entity`, `humidity_entity`, `wan_down_entity`, and
`wan_up_entity` keys remain valid as legacy fallbacks for bottom slots and legacy state URL
segments.

Alert truthiness matches the shared protocol semantics: boolean `true`, numeric `1`, and
case-insensitive strings `on`, `true`, `yes`, `1`, `home`, `open`, `occupied`, `active`,
`detected`.

## UI layout and branding

The options menu exposes **Entities and sensors**, **Panel widgets / layout**, **AI director
defaults**, **Reaction rules**, and **Save & close**. The widgets menu groups the fixed
areas by region in its labels (three top, two middle and two bottom) and explains the
default profile. Selecting a slot opens the slot editor with enable/type/common fields and
type-specific help for sensor/room_status fields. Changes stay in the draft until
**Save & close**.

The integration branding uses the orange pixel cat itself: `brand/icon.png` /
`icon@2x.png` and the tightly cropped cat `brand/logo.png` / `logo@2x.png` on a clean wide
white canvas (the dashboard preview image is not the logo).

### Alert / window-open recommendation example

Define a Home Assistant binary sensor (or template sensor) that recommends opening windows,
for example when indoor temperature is above the hot threshold:

```yaml
template:
  - binary_sensor:
      - name: "Window open recommended"
        unique_id: window_open_recommended
        state: "{{ states('sensor.room_temperature') | float(0) > 26 }}"
```

Edit slot `5` in **Panel widgets / layout**:

- `enabled`: true
- `type`: `sensor`
- `entity_id`: `sensor.room_temperature`
- `label`: `ROOM_TMP`
- `icon`: `thermo`
- `unit`: empty (auto `C`)
- `alert_entity`: `binary_sensor.window_open_recommended`

Stored options shape:

```json
{
  "panel_widgets": {
    "5": {
      "enabled": true,
      "type": "sensor",
      "entity_id": "sensor.room_temperature",
      "label": "ROOM_TMP",
      "unit": "",
      "icon": "thermo",
      "alert_entity": "binary_sensor.window_open_recommended",
      "text": ""
    }
  }
}
```

When on, the emitted slot is for example `5=sensor:27.4:C:thermo:ROOM_TMP:1`; the
firmware renderer highlights that widget or shows the alert/window hint. When off, alert is
`0`.

## Wire contract (negotiated)

The legacy state path keeps its 13 segments and optionally appends one trailing widget
segment after the epoch segment:

```text
POST /<temp>/<on|off>/<humidity>/<HHMMDDMMYYYY>/<above_horizon|below_horizon>/<down>/<up>/<status>/<session>/<total>/<mood>/<signals>/<epoch>/<widget_segment> HTTP/1.1
```

`<widget_segment>` is ASCII, comma-separated, `slot=type:payload`, fixed slots `0..8`
ascending, each at most once, bounded to **512 bytes** (or the firmware-advertised
`max_bytes` if smaller), with no `/`, `:`, `;`, `,`, or `=` inside payload tokens:

```text
0=clock:1400,1=calendar:-,2=room_status:BUERO,3=pet:-,4=meeting:-,5=sensor:21.8:C:thermo:ROOM_TMP:0,6=sensor:43.9:pct:drop::0,7=sensor:34.3:mbit:down::0,8=sensor:7.8:mbit:up::0
```

Payloads:

- `clock`: `HHMM` four digits.
- `calendar`: `-`.
- `room_status`: `-` or uppercase `[A-Z0-9_.-]{1,12}` (`_` displays as space).
- `pet` / `meeting`: `-`.
- `sensor`: `value:unit:icon:label:alert` exactly as the sensor widget contract:
  - `value`: `-` for unknown/unavailable/non-numeric, or ASCII signed decimal
    `[+-]?[0-9]+([.][0-9]+)?`; HA rounds to at most 2 decimals, trims trailing zeros, and
    clamps magnitudes above `99999.99` to `-`.
  - `unit`: safe token `[A-Za-z0-9._-]{1,12}`, max 12 chars. Common aliases map (`°C` →
    `C`, `%` → `pct`, `Mbit/s`/`Mbps` → `mbit`, `km/h` → `kmh`, `hPa` → `hpa`, `lx` →
    `lux`); unknown units sanitize to a short safe token or `generic`.
  - `icon`: one of the built-in icon tokens above.
  - `label`: optional uppercase `[A-Z0-9_]{1,8}` or empty.
  - `alert`: `0` or `1`.

An empty segment means default legacy rendering; Home
Assistant omits the trailing slash when no widgets are emitted. Malformed/oversized output
is never sent: compilation bounds and validates the segment and returns empty on failure so
the legacy POST is used.

### Capability negotiation and legacy fallback

Home Assistant reads `GET /v2/caps` and advertises widget support only when the negotiated
capabilities include `widgets_v2` or `panel_widgets` (feature token, truthy top-level flag,
or a supported `widgets`/`panel_widgets` capability object). Normalized capabilities retain
optional `widget_types`, `widget_slots`, and `max_widget_bytes` limits.

- **New firmware with widgets support:** pushes append the compiled widget segment after the
  epoch; optional firmware type/slot limits filter or fall back unsupported slots/types.
- **Legacy firmware / caps failure / no widget feature:** the integration sends the exact
  old state POST without any widget segment (13 segments). Caps failure never triggers
  reauth and is reported in capabilities diagnostics (`widgets_supported: false`).
- Coordinator snapshots include all configured widget `entity_id` and `alert_entity` states
  and attributes; state changes on those entities trigger immediate pushes and heartbeat
  pushes carry current widget values. Values come only from validated HA entity states and
  attributes, never invented by AI.

## Extension steps

Adding a new sensor icon or unit requires coordinated HA + Rust changes:

1. **Home Assistant tokens**: add the canonical token to `ICONS`/`UNITS` (and optional
   aliases to `ICON_ALIASES`/`UNIT_ALIASES`) in
   `esp-cat-ha-plugin/custom_components/esp_cat/widgets.py`.
2. **Rust parser**: add the variant and `from_token`/`token` arms in `WidgetIcon` or
   `WidgetUnit` in the firmware widget parser.
3. **Rust rendering/font assets**: add the glyph/bitmap to the Rust baked assets and render
   it in the firmware widget/layout code.
4. **Tests and docs**: extend `esp-cat-ha-plugin/tests/test_widgets.py`,
   `esp-cat-ha-plugin/tests/test_integration.py`, the Rust parser tests, and this document.

Adding a new widget type requires coordination across the type registry, firmware parser
and renderer, capability advertisement, options translations, and tests. Slot count and
fixed region geometry are part of the wire contract.

## Tests

Pure Home Assistant widget/capability tests (stdlib only, no HA install needed):

```sh
python3 -m unittest esp-cat-ha-plugin/tests/test_widgets.py
python3 -m unittest esp-cat-ha-plugin/tests/test_protocol.py
```

Full integration flow, snapshot, capability-negotiation and push tests run with `make
ha-check` (ruff, mypy strict, pure tests, pytest integration tests). Firmware remains
strictly Rust; run `make fw-rust-only` and the host Rust tests for parser/renderer changes.
