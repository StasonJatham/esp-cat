# Panel Widget Architecture

The panel is a composition of widget slots. The current dashboard is the **default widget profile**, not hardcoded layout logic: each region is an interchangeable widget whose type and config are edited in the Home Assistant integration. The plugin stays entity-agnostic (arbitrary configured entities/helpers), and firmware stays deterministic Rust with bounded static rendering.

## Widget slots (fixed layout geometry)

| Slot ID | Region | Default type | Purpose / default rendering |
|---|---|---|---|
| `0` | top-left | `clock` | HH:MM clock from HA/local time |
| `1` | top-center | `calendar` | weekday + date (day/month/year) |
| `2` | top-right | `room_status` | room label / online-offline status |
| `3` | main-left | `pet` | animated cat character composition |
| `4` | main-right | `meeting` | meeting status panel, elapsed/total/last session |
| `5` | bottom-0 | `sensor` | default temperature (thermo, C) |
| `6` | bottom-1 | `sensor` | default humidity (drop, pct) |
| `7` | bottom-2 | `sensor` | default WAN download (down, mbit) |
| `8` | bottom-3 | `sensor` | default WAN upload (up, mbit) |

Widget types are registry tokens. Built-ins: `clock`, `calendar`, `room_status`, `pet`, `meeting`, `sensor` (entity value/unit/icon/short label/alert, replacing the old four-bottom-slot-only widget model). Unsupported type in a slot or disabled slot falls back to the default profile or hides that content without panics; geometry is fixed so a type never draws outside its region. All current visuals (orange cat, red meeting presentation, compact top/bottom bars, light/dark themes) remain the default profile.

## Home Assistant configuration

Options expose a reproducible widget profile per slot: `enabled`, `type`, and type-specific config:
- `sensor`: arbitrary `entity_id` (empty may use legacy role fallback per existing widget mapping), optional `label` (<=8 uppercase token), `unit` override, `icon`, `alert_entity` (truthy shows alert/window hint, e.g. ventilation/window-recommendation helper).
- `clock`/`calendar`/`room_status`: optional static label/entity/text override for room status; default derives from HA time/date/configured room/online status.
- `pet`/`meeting`: no entity duplication needed beyond existing core roles (meeting entity/timers); config only enables/positions the widget profile.
Sanitized helper/template sensors (e.g. combined meeting sensor, window-open recommendation, coffee program, stock attributes) live on the HA side where the live setup lacks a clean entity; the integration consumes generic role/widget options and contains no hardcoded live entity IDs. Default profile auto-populates the current layout so a fresh install looks unchanged.

## Compact wire contract (negotiated)

Home Assistant sends widget state only when firmware capabilities advertise `widgets_v2`/`panel_widgets` (new firmware). Legacy firmware continues receiving the existing state POST without widget extension. New firmware accepts an optional trailing widget segment after the epoch segment:

```
POST /<legacy state 13 segments>/<widget_segment> HTTP/1.1
```

`<widget_segment>` is bounded <=512 bytes, ASCII, comma-separated slot entries; no `/`, `:`, `;`, `,`, `=` inside payload tokens (payload fields use `:` as defined below; each slot entry is `slot=type:payload`):

```text
0=clock:1400,1=calendar:-,2=room_status:BUERO,3=pet:-,4=meeting:-,5=sensor:21.8:C:thermo:ROOM_TMP:0,6=sensor:43.9:pct:drop::0,7=sensor:34.3:mbit:down::0,8=sensor:7.8:mbit:up::0
```

- Slot `0..8` fixed IDs; each at most once; unknown/malformed/out-of-range slot/type or oversized payload is rejected (state parser returns 400/none; no partial update).
- `clock` payload `HHMM` digits; `calendar` payload `-` or short date/weekday derived from HA wall time; `room_status` payload `-` or uppercase `[A-Z0-9_.-]{1,12}` (`_` displays as space); `pet`/`meeting` payload `-`; `sensor` payload `value:unit:icon:label:alert` exactly as existing widget contract (`-` unknown value, unit/icon/label safe tokens, alert 0/1).
- Disabled slots may be omitted; omitted slots render empty/default per renderer policy. Empty widget segment is allowed and means default legacy rendering.
- HA sends current widget segment on state changes/heartbeat; dynamic sensor values come only from validated HA entity states/attributes, never invented by AI. Capabilities (`GET /v2/caps`) include supported widget types/slots/features and limits; fallback to legacy state URL occurs if firmware lacks widget negotiation.

## Firmware rendering

`screen.rs`/widget renderer owns fixed slot rectangles and type renderers using the existing compressed flash assets/column compositor and bounded integer math; no heap, no runtime JSON, no full-screen framebuffer. Dirty-column/partial-display updates are tracked per changed region/slot where safe. Pet/meeting widgets preserve Meeting exclusivity (meeting presentation always wins when active). New widget types require Rust renderer implementation + capability registration; changing type/config/entity/widget layout via HA requires no firmware change. Long text is bounded and rendered with reusable pixel glyphs/truncation/clip to slot bounds; no arbitrary unbounded text rendering.
