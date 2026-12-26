# ESP Cat Panel — Home Assistant integration

[Pair a panel for manual or automatic firmware updates](../docs/ota/README.md). Manual installation is the default.

Paul is the same orange tabby on the physical display and the standalone dashboard card.

`custom_components/esp_cat` is a Python custom integration for Home Assistant that maps
Home Assistant entities to the ESP Cat panel HTTP protocol. It owns the panel timers,
pushes state over the LAN, retries failed pushes, exposes connection status, and adds a
diagnostics download, a log-fetch action, read-only debug telemetry (`esp_cat.fetch_debug`),
direct structured reactions (`esp_cat.react`), validated v2 declarative state dispatch
(`POST /v2/state` via negotiated `GET /v2/caps`), optional OpenAI-compatible AI director
reactions (`esp_cat.react`), persistent personality/memory (`esp_cat.personality`), and
deterministic UI rules.
Everything is configured in the UI — no YAML packages, automations, `input_text`,
`input_datetime`, or Jinja templates are required.

Python here stays entirely on the Home Assistant side. The ESP32 firmware is strictly Rust
and never runs Python or calls AI; no Python is ever added under `esp-cat-display/`. See
[`../docs/ai-reaction-api.md`](../docs/ai-reaction-api.md) for the complete structured reaction,
rule, AI, and firmware `/react/...` contract and the token source-of-truth split with
`esp-cat-display/cat/` JSON definitions.

The integration uses native Home Assistant patterns: a typed `ConfigEntry` with
`runtime_data`, config/options/reconfigure/reauth flows, selectors and expandable sections,
test-before-configure and test-before-setup, translations (English/German), diagnostics
with secret redaction, local brand images, and clean unload of listeners/timers.

## Standalone dashboard card

Use ESP Cat on an existing Home Assistant dashboard without installing the integration or owning a panel. Only the single bundled JavaScript file is needed. It includes the same pixel art and animation tracks as the Rust renderer. It uses the current user's Home Assistant states and timezone, with no external requests, tokens, cameras or service calls.

1. Copy the release file `esp-cat-card.js` to `/config/www/esp-cat-card.js`.
2. In advanced mode go to **Settings → Dashboards → Resources**, add `/local/esp-cat-card.js?v=1` as a JavaScript module and reload the browser. Change the version suffix when replacing the file.
3. Edit any dashboard, select **Add card → ESP Cat** and choose optional entities in the visual editor. The cat appears alone by default. Enable **Show current state** for a short label underneath. **Transparent background** works with either setting.

```yaml
type: custom:esp-cat-card
show_state: true
scene: auto
meeting: binary_sensor.office_meeting
presence: binary_sensor.office_occupied
animation: input_select.cat_animation
weather: weather.home
```

All mappings are optional. The animation selector lists every registered Rust clip and named v2 preset. Use the exact identifier after the dot as the state of a sensor or helper, e.g. `Door`, `LookPilot` or `crown_happy_dance`. Use `auto` to return to the configured default. A meeting always wins. The card plays baked poses and timing, without arbitrary v2 JSON, data bubbles or other dashboard widgets. Previously configured room readings are ignored. Automatic mode follows the HA clock, including lunch from 12:00 until 12:30 and a brief weather appearance every ten minutes. The meeting signal overrides everything, including petting. Other signals in descending priority are internet offline, visitor, open door and guard mode or an empty room. Choose a helper that already implements any desired delay. Unavailable inputs are ignored. Tap the cat for a short reaction. Offscreen cards pause, and reduced motion shows a still pose.

Developers can run `make dashboard` at the repository root with the host Rust toolchain, Node.js 22+, OpenSSL and ImageMagick 7. The result is `.tools/releases/esp-cat-card.js`. This build does not modify the ESP32 image.

## Installation

1. Copy `custom_components/esp_cat` from this repository to your Home Assistant
   configuration directory as `config/custom_components/esp_cat`.
2. Restart Home Assistant.
3. Go to **Settings > Devices & services > Add Integration > ESP Cat Panel**.
4. Enter the panel **host** (IP or hostname, without `http://` or a path, for example
   `192.168.1.50`), **port** (`8080`), and the **panel key** or its [HA secret reference](../docs/security.md).
5. Home Assistant tests the connection before saving. On success, open **Configure** on
   the integration entry to assign the optional entities described below.

The integration requires Home Assistant 2026.3 or newer to show the bundled `brand/`
images in the UI; older versions still load the integration and can display brand images
from the Home Assistant brands CDN if present.

Try the [quickstart helpers](examples/quickstart.yaml) for a meeting toggle and two climate sliders. The [setup guide](../README.md#4-try-one-helper) explains the mappings.

## Configuration parameters

The initial config flow asks for mandatory connection data only:

| Field | Required | Default | Notes |
|---|---|---|---|
| `host` | yes | empty | IPv4/hostname without scheme, port, path, spaces, or `:`. Empty is rejected. |
| `port` | yes | `8080` | TCP port 1–65535. |
| `api_key` | yes | empty | Use `!secret esp_cat_panel_office` to store only a reference in the config entry. |

Test-before-configure sends `GET /logs?level=error` with the supplied key. HTTP 200
saves the entry; 401/403 gives `invalid_auth` (wrong key or this Home Assistant source IP
is not allowed by the firmware); network errors give `cannot_connect`; other statuses
give `invalid_response`. Field validation errors are `invalid_host`, `invalid_port`, and
`invalid_key`.

Each panel is uniquely identified by `host:port`. The entry title is
`ESP Cat Panel (<host>:<port>)`. Existing installations that stored `push_interval` in
entry data (config entry version 1) are migrated automatically to version 2 with that
value moved into options; connection data, entry ID, and unique ID are preserved.

### Reconfigure

Open the integration entry menu and choose **Reconfigure** to change the panel host, port,
or key. The flow pre-fills the current values, rejects duplicates (`already_configured`),
validates the connection, updates the title and unique ID, and reloads the entry. If the
panel IP changed, update the firmware's Home Assistant allowlist as well.

### Reauthentication

When the panel rejects the stored key or Home Assistant's source address (HTTP 401/403)
during setup or a later push, Home Assistant starts a reauth flow. Enter the current panel
key; it is validated against `/logs` before saving and the entry reloads without changing
other settings. During initial setup an auth failure also puts the entry in setup error
until reauthenticated; a connection failure puts it in setup retry.

## Configuration options (behavior and entities)

Open **Configure → Assign sensors**. Room climate opens first. Expand Meetings,
Internet or another group to select existing entities and helpers. Confirm the form,
then select **Save & close**. Clearing a source removes its assignment.

The form shows a snapshot of the four default readings when opened. Expand
**Widget sources and outdoor temperature** to select a weather entity or an outdoor
temperature sensor for the weather widget. Edit the city in **Widgets and display → Top center**.
The device page also offers door delay in minutes and animation duration in seconds.
A different sensor selected in a bottom widget overrides its default. Clear that
widget source to follow the main assignment again. Personality sliders are disabled
by default on new installations. Enable them individually from the device entity list.

### Info panel outside meetings

In **Assign sensors → Info panel · City and Mountains** choose one widget. Original layout is the default. Keep the room's clock, weather or date, Wi-Fi, pet and meeting slots enabled. A meeting immediately restores the full meeting panel. Firmware without `idle_v1` keeps the original layout.

| Widget | Home Assistant sources |
|---|---|
| Ventilation | Office window contact. Shows elapsed time while open and the most recent complete opening interval when closed. |
| 3D printer | Percent complete and estimated finish timestamp from the same printer. |
| Next collection | A waste sensor with ISO date attributes and collection types or a waste calendar with a start time and event title. |
| Daylight | The configured sun entity supplies elevation, next sunset, dusk and sunrise. |
| Cat in the hall | The selected cat occupancy sensor, cat count or detection timestamp. |

For the window and cat, enable Recorder for those entities. Setup reads up to 128 recent changes per selected entity within ten days. The entry stores the last observed event with its entity ID. Changing the source cannot transfer an old event to the new sensor. No video or images are needed.

### Meetings, door and coffee

| Field | Default | Semantics |
|---|---|---|
| `meeting_entity` | empty | Any entity whose state is truthy (`on`, `true`, `yes`, `1`, `home`, `open`, `occupied`, `active`, `detected`) means a meeting is active. A calendar entity or a binary sensor both work; the integration tracks elapsed and total time itself. |
| `coffee_entity` | empty | Entity that enters `coffee_trigger_state` when a coffee is finished (for example a finished binary sensor). |
| `coffee_program_entity` | empty | Optional sensor with the active coffee program (for example `sensor.kaffeevollautomat_aktives_programm`). The last recognized type is remembered until the finished event. |
| `coffee_trigger_state` | `on` | Comma-separated case-insensitive state list meaning “coffee made”. Program names are not filtered. |
| `coffee_window_minutes` | `10` | Minutes the coffee-mug/drink signal stays active after a coffee (1–1440). |
| `coffee_espresso_states` | `Espresso` | Comma-separated case-insensitive program states for espresso (signal `e`). |
| `coffee_latte_states` | Milk drink presets | Comma-separated program names, matched without case sensitivity. Signal `l` shows milk foam after the first sip. |
| `coffee_coffee_states` | `Coffee, Kaffee` | Comma-separated case-insensitive program states for normal coffee (signal `k`, also the fallback when unmatched/empty/missing). |
| `bonus_seconds` | 60 | Minimum seconds per random scene including weather and holidays (1–900, firmware 0.8+). Each new scene uses the latest value. Meetings, alerts and loss of the triggering condition take priority. |
| `visitor_entity` | empty | Binary sensor indicating someone is at the door. Use the already delayed HA sensor. A rising edge keeps the live widget visible for 60 seconds or until the sensor clears, whichever comes later. The first video frame activates the watch expression. Meetings take priority. |
| `visitor_property_entity` | empty | Optional binary person sensor. An on/off transition on a separate property sensor triggers a 10-second watch expression outside meetings. When a replay camera is configured, an off-to-on transition also requests the Frigate preview from six seconds before to four seconds after detection. A delayed matching MQTT review does not restart the same clip. The manual replay test also checks Recorder for a more recent perimeter crossing within the last hour. |
| `doorbell_entity` | empty | Optional binary doorbell. An off-to-on transition rings the cat’s bell for ten seconds. With Frigate configured, the preceding minute plays as an accelerated 60-second loop in the small video widget. |
| `visitor_camera_entity` | empty | HA camera exposing a local RTSP stream without embedded credentials or query. Firmware 0.6 and plugin 2.6 negotiate lossless zlib-compressed differences at up to 4 fps live and 6 fps replay. Live video uses 160×144 YUV410p for the 240×216 widget. Firmware 0.4.1–0.5.1 requests 2 fps. Older panels use 240×216 at 3 fps. HA needs FFmpeg on PATH. The temporary bearer token and video travel over unencrypted HTTP. Use a trusted network. |
| `replay_camera`, `replay_zone` | empty | Optional Frigate camera and zone identifiers. Requires one loaded Frigate integration plus MQTT. Completed person alerts in this zone play an accelerated preview in the middle-right widget for 60 seconds. Live door video and meetings take precedence. |
| `replay_topic` | `frigate/reviews` | MQTT reviews topic for that Frigate instance. |
| `visitor_framing` | `fit` | Show the entire camera image with padding, or fill the widget with the `left`, `center` or `right` crop. |
| `door_entity` | empty | Entity whose truthy state means the door is open. |
| `door_delay_minutes` | `10` | Minutes the door must remain open before the door mood starts (0–1440). Uses the entity's `last_changed`. |
| `guard_entity` | empty | Any truthy guard sensor. The office package combines an explicitly empty room with the manual switch using OR. Select `binary_sensor.buero_guard_active` and toggle `input_boolean.buero_guard_mode` to guard even while occupied. Meetings always take priority. |

### Room climate and weather

In **Configure → Assign sensors → Weather and events**, select **Room → Berlin apartment**. The window follows Home Assistant local time and the configured location. Choosing the Berlin artwork does not change your location. Panels without `rooms_v1` keep the classic dashboard.

Morning starts at civil dawn (sun elevation −6°), noon at 11:00, afternoon at 14:00, and evening at 18:00 or when the sun drops to 6° after 14:00, whichever comes first. Night starts below −6°. Without solar elevation the five local transitions are 06:00, 11:00, 14:00, 18:00 and 22:00.

| Field | Default | Semantics |
|---|---|---|
| `temperature_entity` | empty | Room temperature sensor shown in °C. Also enables the hot signal and is the cold-mood fallback when no separate cold sensor is set. |
| `cold_temperature_entity` | empty | Optional separate temperature sensor for the cold mood; empty uses `temperature_entity`. |
| `humidity_entity` | empty | Room humidity sensor shown in %. |
| `room_theme` | `classic` | Choose Classic, City (`berlin`), Mountains (`mountains`), Mountain Retreat (`retreat`), Pixel Office (`office`) or Smart Door Sign (`sign`). The latter three require layouts_v1. All scenes use HA local time and the configured room weather entity. |
| `room_weather_entity` | empty | Optional local `weather.*` for the window. Defaults to `rain_entity`. An unavailable reading sends an unknown condition. |
| `sun_entity` | `sun.sun` | Sun entity; `above_horizon` selects day rendering, anything else renders night. |
| `cold_threshold` | `19.0` | Temperatures below this value (°C) trigger the cold mood. |
| `hot_threshold` | `26.0` | Temperatures at or above this value (°C) enable the hot signal (`h`). |

### Internet and events

| Field | Default | Semantics |
|---|---|---|
| `wan_down_entity` | empty | Download speed sensor in Mbit/s. |
| `wan_up_entity` | empty | Upload speed sensor in Mbit/s. |
| `latency_entity` | empty | Optional latency in ms. Enable the average round-trip time sensor in Home Assistant Ping and select it under Internet. Firmware 0.10.12 or newer shows it beside rounded speeds. |
| `internet_entity` | empty | Optional connectivity sensor. Off, offline, disconnected, false or zero reports an outage. Unknown and unavailable are inconclusive. The office example uses the native Ping integration for 1.1.1.1 and 8.8.8.8. Select binary_sensor.buero_panel_internet after configuring both probes, or use your own router sensor. The example waits for both probes to fail for ten seconds. |
| `holiday_entity` | empty | Active calendar or text sensor for [holiday outfits](#holiday-outfits). |
| `rain_entity` | empty | Weather or rain sensor. Accepts a weather entity, a condition sensor or the original binary rain sensor. |
| `parcel_entity` | empty | Entity whose truthy state means a parcel arrived; enables the parcel signal (`p`). |

### Stock gains (`stocks`, collapsed)

Four fixed quote slots in firmware bubble order: 0 World IT, 1 Realty Income, 2 S&P 500,
3 NVIDIA. Each is a sensor whose state is the price in EUR and whose attributes provide
the gain data the firmware needs:

| Field | Semantics |
|---|---|
| `stock_0_entity` … `stock_3_entity` | Sensor for slot 0–3. Sent only when the state is a valid positive price (0–10000), `currency == "EUR"`, `change_pct`, `traded_today` is truthy, `last_updated` is today, and the rounded price/cents and percentage/hundredths fit the protocol bounds. Every 15 minutes selection is weighted by absolute daily change. A configured slot selector overrides the draw. Both manual price and change must have been updated today in HA local time. An explicit false `traded_today` blocks either input. The selector itself may stay unchanged. |
| `stock_gain_threshold`, `stock_loss_threshold` | Independent positive percentages, both default to 1.5. Automatic celebrations require a gain strictly above the threshold. Sad reactions require a decline at least as large as the loss threshold. |

### Advanced (`advanced`, collapsed)

| Field | Default | Semantics |
|---|---|---|
| `push_interval` | `5` | Update interval in seconds (2–300). Heartbeat scheduling is capped at 20 seconds. Watched changes trigger updates independently. |

### Panel widgets and dashboard layout (`panel_widgets`)

In the ESP Cat integration, open **Configure → Panel widgets / layout**. Choose one of seven fixed areas, edit the widget, return to the main menu and save. The first choice suggests the original content.

| Area | Default | Guidance |
| --- | --- | --- |
| Top left | Clock and date | 206 × 40, also fits weather |
| Top middle | Weather | 194 × 40, choose an outdoor sensor and city |
| Top right | Wi-Fi | 80 × 40, best for icons or short values |
| Middle left | Animated cat | 240 × 224 |
| Middle right | Meeting summary | 208 × 224 |
| Bottom left | Temperature and humidity | Two readings or one wide widget |
| Bottom right | Download and upload | Two readings or one wide widget |

Every area accepts clock, calendar, weather, Wi-Fi, pet, meeting, climate, internet, numeric sensor, room status or entity state. Compact versions adapt to the available space. Entity state displays up to 12 normalized characters. Weather uses the selected source or the weather signal. Meetings and visitor video temporarily own the center.

Choose **sensor** on a bottom card and enable the second reading to edit two sensors independently. Disabling it gives the first reading the full card. The seven editors preserve the existing nine wire positions so existing sensor pairs keep their assignments. Titles describe positions and suggested defaults.

- **Sensor slots** accept an arbitrary entity, optional label (`[A-Z0-9_]{1,8}`), unit
  override (or entity `unit_of_measurement`, then slot default), icon token/alias, and
  optional `alert_entity` whose truthy state sets alert `1`. Empty entity on bottom slots
  5–8 falls back to the legacy role entity, preserving existing configs.
- **Room status** accepts optional `text` (max 12, `[A-Z0-9_.-]`), `label`, or an entity
  whose truthy state renders `ONLINE`, falsy `OFFLINE`, unknown `-`.
- **Clock/calendar/pet/meeting** need no extra entity; disabled areas use an explicit blank marker.
- Legacy flat keys `widget_0_*` … `widget_3_*` are accepted and migrated to bottom slots
  `5..8` on save; canonical `panel_widgets` wins when both exist.
- The integration appends one trailing widget segment to the state POST only when
  negotiated `GET /v2/caps` advertises `widgets_v2`/`panel_widgets`. Legacy firmware and caps
  failures receive the exact old 13-segment POST. All configured widget/alert entities are
  included in coordinator snapshots and state-change listeners. See
  [`../docs/dashboard-widgets.md`](../docs/dashboard-widgets.md) for the full wire contract,
  capability limits and the window-open alert example.

## Holiday outfits

With a holiday source configured and firmware 0.9.2 or newer, hatless animations wear a Santa hat from December 7 through 29 and a party hat from December 30 through January 2. Dates follow the Home Assistant local clock every year, even when the calendar has no event. Existing headwear and meeting mode take priority. Clear the holiday source to disable both seasonal hats and holiday outfits.

Upgrade the panel first. In **Assign sensors → Weather and events**, choose a dedicated calendar or text sensor. Blank disables seasonal outfits. Calendar entities supply their active event title through `message`. The match ignores case, accents, punctuation and spaces. Unrecognized, inactive or unavailable inputs send no code. For a regional observance, return an outfit name from your own template. Exact aliases live in [HOLIDAY_OUTFITS](custom_components/esp_cat/protocol/schema.py).

| Code | Sensor value | Examples |
| --- | --- | --- |
| A | christmas | Christmas Eve, Orthodox Christmas |
| B | bloom | Easter, Nowruz, Ridván |
| C | crescent | Ramadan, Eid al-Fitr, Eid al-Adha |
| D | candle | Hanukkah, Yule, Obon |
| E | lotus | Vesak, Mahavir Jayanti |
| F | lantern | Lunar New Year, Mid-Autumn Festival, Shogatsu |
| G | diya | Diwali, Bandi Chhor Divas |
| H | harvest | Vaisakhi, Passover, Onam |
| I | quiet | Good Friday, Ashura, Yom Kippur, Paryushana |
| J | confetti | Holi, Purim, Navratri |
| K | starry | Epiphany, Guru Nanak Jayanti, Birth of the Báb |
| L | evergreen | New Year, winter solstice |

For occasional breaks from guard duty, bind the panel and card guard inputs to `binary_sensor.esp_cat_wachkatze` from the office package. It follows `binary_sensor.buero_guard_active` for six of every eight minutes. The two-minute break starts after either two or four minutes, selected once per cycle. The regular scene rules apply during breaks. The underlying occupancy and security sensors never change.

The optional [office package](examples/esp_cat_helpers.example.yaml) supplies `sensor.buero_panel_holiday` for 2026–2035. It rotates overlapping choices hourly, then returns off outside its range. Each outfit is a random bonus with a ten-minute cooldown. Meetings preempt it.

Dates are civil-day defaults for selected traditions. Use a community calendar for regional variations, other observances, local moon sightings or sunset boundaries. The offline generator uses national holiday calendars, Gregorian and Orthodox Easter, diaspora Jewish dates and Umm al-Qura dates. Additional sources include the [Bahá’í date table](https://bahaisofhilo.org/wp-content/uploads/2016/02/20141211_UHJ_50-Yr_Table_of_Dates_English.pdf), [Paryushan dates](https://manyfaithscalender.com/festivals/paryushan-parva/) and [Elon University](https://www.elon.edu/u/truitt-center/events-and-programs/multifaith-calendar/). Review the annual date tuples before extending the range. Regenerate from this directory with these development-only packages.

```sh
uv run --locked --group calendar python examples/holiday_calendar.py
```

## Use cases

- **Desk status panel:** meeting active/elapsed/daily total, coffee finished, door/guard
  alerts, cold room, sun day/night, and rain/parcel/hot notifications on the pixel panel.
- **Office dashboard companion:** the same entities that drive a Lovelace dashboard drive
  the panel; the integration adds no YAML helpers or templates.
- **Maintenance and logs:** watch `binary_sensor.esp_cat_panel_connected` and call
  `esp_cat.fetch_logs` to pull the panel's OTLP JSON log ring from Home Assistant.

## Direct sensor values

In the ESP Cat options, open **Entities** to map values prepared by HA. Use
**Widgets** to change the four readings without changing their artwork.
The [example package](examples/esp_cat_helpers.example.yaml) is the site-specific
part. Replace its source IDs or use existing helpers with the same units.

| Mapping | HA state |
|---|---|
| Meeting | Binary, on for the entire meeting |
| Current meeting | Elapsed seconds |
| Previous start and end | Two ISO timestamps or Unix seconds |
| Meetings today | Total minutes including active time |
| Current drink | coffee, espresso, latte_macchiato or off |
| Door, guard, cold, hot, parcel | Binary signals. Use door delay 0 for an alert that HA already delays |
| Active quote, price, change | Slot 0 through 3 or off, price in EUR and positive percentage points |

Any direct meeting time mapping selects sensor mode for all four time fields.
Map all four to avoid gaps. HA controls history, expiry, overlap and midnight
rollover. The panel advances the seconds between reports. A missing previous
interval or total displays a dash. The stock slot refers to the four names
baked into the current artwork. A missing selection suppresses the quote.

The example tracks the combined meeting binary sensor with Recorder history
statistics from local midnight. Keep that sensor included in Recorder. The
completed meeting template retains its last transition and also reads the
pre-existing session helper for continuity. A generic integration installation
does not require that helper.

## Data updates and legacy timers

The integration uses `local_push`. It listens for changes to mapped sensors and
active widget sources. It also schedules a [heartbeat](../docs/connectivity.md)
every `min(push_interval, 20)` seconds. Each dashboard attempt builds the firmware
path from the current entity snapshot and wall clock, then sends a `POST` with
`X-Panel-Key`. The panel acknowledges acceptance with `204 No Content`.

- **Meeting:** only when all four time mappings are empty, the integration tracks elapsed and total time. While active it sends
  `s<seconds>`; after a session it sends the last session as `DDMMHHMMHHMM`, and the daily
  total in minutes resets at local midnight. Elapsed/total are persisted in Home
  Assistant `Store`, including across restarts, and the last session expires after eight
  days.
- **Coffee:** without a drink mapping, entering the trigger state records a timestamp. The coffee signal stays active for
  `coffee_window_minutes` (default 10), persisted in `Store`.
- **Door:** `d` is emitted only after the door has been truthy for `door_delay_minutes`
  since its `last_changed`.
- **Mood priority:** first match wins — door (`d`), guard (`g`), cold (`c`), stock gain
  (`q<slot>-<price_cents>-<pct_tenths>`), otherwise normal (`n`).
- **Coffee type:** `coffee_entity` finishing records the type from `coffee_program_entity`'s
  current or last recognized state (`coffee`, `espresso`, or `latte_macchiato`; unmatched,
  empty, or missing program state falls back to normal `coffee`). The kind is persisted in
  `PanelTimers` (`coffee_kind`, backward-compatible with old store data).
- **Widgets:** configured widget sensor/alert/status entities are tracked in the same
  snapshot and state-change listener path; pushes append the bounded `0..8` widget segment
  after the UTC epoch only when negotiated firmware capabilities advertise
  `widgets_v2`/`panel_widgets`.
- **Signals:** emitted in `r`, `p`, coffee-letter, `h` order after the mood, followed by the
  UTC epoch timestamp. Exactly one coffee letter appears while the coffee window (default 10
  minutes) is active: `k` normal coffee, `e` espresso, `l` latte macchiato; normal ordering
  stays `rpkh` when rain, parcel, coffee, and hot are all active. Look mouth-item tokens match
  firmware JSON (`mug` normal coffee, `espresso`, `latte`); `coffee`/`kaffee` normalize to
  `mug` and `latte_macchiato` normalizes to `latte`.
- **Retries:** each push tries up to three times (immediate, 0.35 s, 1.0 s) for connection
  or unexpected-response errors. Auth errors do not retry; they start reauth. Connection
  and response failures mark the connectivity sensor off and log once; the next heartbeat
  or state change tries again. Initial setup raises `ConfigEntryNotReady` on connection
  failures so Home Assistant retries setup.
- **Unload:** listeners, the push task, and subscriptions are cancelled and cached timers
  are flushed to `Store`.

## Supported devices

Any ESP32-S3 ESP Cat panel running the `esp-cat-display/` in this repository that exposes the
`POST /<segments…>` state route and `GET /logs` on port 8080. The panel itself is not
discovered; add it by host and port. The integration can manage multiple panels, one
config entry per unique `host:port`.

## Display firmware over Wi-Fi

Use the native **Display firmware** update entity under the panel device.
An existing single-slot panel first needs a USB installation with OTA partitions,
recovery bootloader and matching keys. The integration does not repartition a
running panel. Keep the signing private key on the build host.

For each panel, stage the raw 32-byte signing public key and its encrypted,
signed package under the Home Assistant configuration directory. Use the
config entry ID from the integration, not the device ID.

```text
esp_cat/firmware/<entry_id>.pub
esp_cat/firmware/<entry_id>.ota
```

Restrict access to administrators. Publish each file with an atomic rename.
Never put firmware under `www`. HA checks at startup and hourly in both modes.
Use `homeassistant.update_entity` to check immediately. Without a public key,
the update entity stays unavailable and makes no network requests.

Choose **Install** manually or opt in per display under **Configure → Assign
sensors → Refresh and duration → Install firmware automatically**. Automatic installation
is off by default. HA checks the signed header, connected panel key ID, readiness,
version and meeting state before upload. Dashboard pushes pause during upload.
After reboot HA sends fresh data and checks the panel reports the new version
and confirmed boot. A failed transfer requires a manual retry or a newly
signed package, preventing repeated automatic reboot attempts.
If a meeting starts during preparation before upload, HA restores the previous
attempt record. The same package remains eligible at the next check after the meeting.
The panel verifies the encrypted image itself. The local HTTP status channel is not
authenticated by the panel to HA and is not remote attestation.

## Device controls

Open **Settings → Devices & services → ESP Cat → Devices → ESP Cat Panel**.
Wave, Feed, Purr and Dance use the same dispatch rules as `esp_cat.react`.
The buttons are unavailable while disconnected or in meeting mode. Last interaction
shows the most recently recorded action. Legacy transport cannot confirm playback.

The seven optional 0–100% sliders edit the cat's stored personality in Home Assistant.
Values evolve with time and interactions. Moving a slider does not send an animation.
Push interval (2–300 seconds) saves the existing option and reloads the integration.
Meeting mode follows the configured meeting entity. Reaction protocol and Widget
support show what the integration negotiated at setup. Use **Configure** on the
integration entry for data sources, widget slots, AI and reaction rules.

## Supported functions

- Entity roles for meeting, coffee, door, guard, temperature, cold override, humidity,
  sun, WAN down/up, rain, parcel, and four stock slots.
- Seven-area panel widget profile (`clock`, `calendar`, `room_status`, `pet`, `meeting`,
  arbitrary `sensor` widgets) with legacy bottom-widget fallback and negotiated
  `widgets_v2`/`panel_widgets` wire segment.
- Derived timers: meeting elapsed/daily total/last session, coffee window, door delay.
- Mood and signal formatting exactly matching the firmware protocol contract.
- Connectivity diagnostic binary sensor (`binary_sensor.esp_cat_panel_connected`,
  entity category diagnostic, device class connectivity).
- `esp_cat.fetch_logs` action: optional `level` (`debug` default, `info`, `warn`, `error`)
  and `entry_id` when multiple panels exist; returns `{"status": 200, "body": "<OTLP JSON>"}`.
- `esp_cat.react` action: direct structured reaction dispatch (nested `reaction` mapping and/or
  flat fields, flat overrides nested) through the unified normalizing/scheduling dispatcher.
- `esp_cat.react` supports `preview: true` (validate/return without panel dispatch) and
  `text` (short bubble text).
- `esp_cat.react` action: optional OpenAI-compatible AI animation director using collected
  HA context; supports `input` (arbitrary untrusted text/structured event), `preview` (no
  dispatch), and `fallback` (default true deterministic validated fallback when AI is
  unconfigured or initially unreachable). Invalid generated states get up to two
  correction prompts. Three invalid replies fail the action and send nothing, even
  with fallback enabled. Prompt/schema/validation are generated from negotiated firmware
  capabilities (`GET /v2/caps`) with a bounded fallback schema matching
  `esp-cat-display/cat/*.v2.json`.
- `esp_cat.personality` action: inspect, override (bounded metrics) or reset persistent
  Energy/Hunger/Happiness/Curiosity/Fatigue/Boredom/Social engagement state.
- `esp_cat.fetch_debug` action: read-only panel debug telemetry (`section` optional:
  identity/runtime/display/reactions/network/all). Firmware debug mode is compile-time off
  by default (404/disabled in production/opt-in builds only); disabled maps to translated
  `debug_disabled`. Debug data is never sent to AI/LLM or external services.
- Meeting mode preempts every animation path (direct, rules, AI, preview/fallback) and
  returns `reason: meeting` without dispatching. v2 acks distinguish received/accepted/
  rejected/played/no_reaction; HTTP 409 rejections are returned as structured rejected
  results.
  and the built-in cat system prompt, with per-call `base_url`/`model`/`api_key` overrides.
- Deterministic UI reaction rules (state/event triggers, optional thresholds/conditions,
  reaction fields, per-rule cooldown) managed natively in the options menu; no AI required.
- Coffee kind detection (`coffee`/`espresso`/`latte_macchiato`) with `k`/`e`/`l` signals and a
  10-minute default window.
- Redacted diagnostics download (entry data/options, coordinator config, connection state,
  timers; panel and AI keys and secret-like rule/context keys redacted).
- English and German UI translations; local `brand/` icon and logo.

## Minimum sensors and dashboard analysis

To keep the previous meeting after a migration, the meeting entity can expose
`last_meeting_start` and `last_meeting_end` as Unix timestamps. The integration
imports a completed interval from the past eight days only if its own history
is empty. It leaves today's total and active meeting timer unchanged.

The panel renders every protocol segment on each push, and the integration fills missing
roles with safe placeholders (`unknown`, `off`, `n`, empty signals). No role other than
the connection data is mandatory, so start from the connection and add roles by value.
The minimum practical setup for a useful hardware desk dash is deliberately small:

| Tier | Inputs / integrations | Why it is enough |
|---|---|---|
| **0 — plugin alone** | Config entry (`host`, `port`, `api_key`); Home Assistant's built-in `sun.sun` is the default sun source. | Panel receives day/night, meeting off, unknown climate, WAN disabled, normal mood, no signals, clock/epoch. The integration's own `binary_sensor.esp_cat_panel_connected` and `fetch_logs` action are available, and timers persist even with no entities configured. |
| **1 — minimum useful hardware dash** | One meeting source, one room temperature sensor, one room humidity sensor. A calendar integration or existing binary sensor suffices for meetings. | Makes the protocol's core fields meaningful: meeting active/elapsed/daily total, temperature/humidity display, hot signal and cold mood fallback. Sun/day-night is already covered by `sun.sun`. No plugin-supplied hardware sensor is required. |
| **2 — recommended extras** | Coffee-finished entity (e.g. Siemens EQ500), door contact, guard/empty-room entity, weather entity for occasional outfits, parcel entity, WAN speed sensors, up to four stock sensors. | Adds the remaining firmware clips/signals (coffee mug, door, guard, rain, parcel, WAN rates, stock gain bubble) only when the corresponding entities already exist. |

Recommended Home Assistant integrations (all existing standard integrations, not hard
dependencies of this plugin): built-in `sun`; a calendar integration such as built-in
Local Calendar, Google Calendar, or CalDAV for meetings; your existing room
temperature/humidity sensor; a weather integration (for example Met.no) for rain; a
WAN-speed integration (for example Speedtest or a router/Fritz!Box integration) for WAN
rates; a coffee-machine integration exposing a finished sensor; and a stock integration
that exposes price plus `change_pct`, `traded_today`, and `currency` attributes. The
integration provides its own device controls and diagnostics. Dashboard data comes
from mapped entities and derived timers.

For a Home Assistant Lovelace dashboard, no dashboard is required for panel operation.
If you want a maintenance view, the minimum is one Entities card containing the
configured source entities and `binary_sensor.esp_cat_panel_connected`; no template,
helper, or automation is needed.

## Example: Siemens EQ500 coffee machine

Use the entity that reports a finished coffee program and optionally the active program sensor
so espresso/latte/normal coffee are distinguished:

- `coffee_entity`: `binary_sensor.kaffeevollautomat_programme_finished`
- `coffee_trigger_state`: `on`
- `coffee_program_entity`: `sensor.kaffeevollautomat_aktives_programm`
- `coffee_espresso_states`: `Espresso`
- `coffee_latte_states`: `Latte Macchiato, Latte, Caffe latte, Cappuccino, Flat white, Milk froth, Warm milk, Milchschaum, Milchkaffee, Espresso macchiato, XL cappuccino, XL latte macchiato`
- `coffee_coffee_states`: `Coffee, Kaffee`

Because program names are not filtered for the finished trigger, Espresso, Latte Macchiato,
and Coffee all open the coffee window automatically. Home Assistant remembers the last
recognized program type even if the sensor changes to rinsing/ready before the finished event,
and sends `e`, `l`, or `k` for 10 minutes by default. An earlier live observation handled
the Espresso finished event at 05:22 UTC through this entity.

## Actions

| Action | Fields | Notes |
|---|---|---|
| `esp_cat.fetch_logs` | `level` optional (`debug` default, `info`, `warn`, `error`), `entry_id` optional | Calls the panel's `GET /logs?level=…` with the stored key and returns `{"status": 200, "body": "…"}`. With multiple config entries you must pass `entry_id`; with none loaded an error is raised. |
| `esp_cat.react` | `entry_id` optional, `reaction` mapping optional, flat `emotion`/`action`/`animation`/`intensity`/`hat`/`glasses`/`mouth_item`/`fur`/`build`/`tail`/`priority`/`duration_ms`/`cooldown_ms` | Validates/normalizes, applies priority/cooldown scheduling, and POSTs `/react/<emotion>/<action>/<intensity>/<duration_ms>/<hat>/<glasses>/<mouth_item>/<fur>/<build>/<tail>`. Flat fields override nested `reaction`. Returns `status` (204 dispatched, 200 suppressed), `dispatched`, `reason` (`dispatched`/`priority`/`cooldown`), normalized `reaction`, `path`, and `host`. |
| `esp_cat.react` (AI) | `entry_id` optional, `entities` optional, `context` optional mapping/string, `input` optional arbitrary text/dict, `preview` optional (no dispatch), `fallback` optional (default true), per-call `base_url`/`model`/`api_key` optional | Collects configured entity states + extra entities/time/context (secret-like keys redacted), calls the configured OpenAI-compatible `/chat/completions` endpoint with the cat system prompt, validates the reaction, dispatches it, and returns the same shape plus `ai: {base_url, model}` (never the key). With multiple config entries you must pass `entry_id`. |

### Touchscreen notifications

Choose **ESP Cat Panel → Show notification** in an automation or call `esp_cat.notify`
with this JSON as action data. Include `entry_id` when you have more than one panel.

```json
{
  "message": "Coffee is ready! Tap to confirm.",
  "duration_seconds": 45,
  "require_ack": true
}
```

Set `duration_seconds` on every call (1–86400 whole seconds). The panel counts visible
time and pauses during meetings. Use 1–150 printable ASCII characters or äöüÄÖÜß°€,
without line breaks. By default the message expires after its display time.
With `require_ack` enabled, an expired message stays behind the red badge until
confirmed on the touchscreen. Deferring a message also leaves a badge. Tap the
badge to reopen the oldest pending message for its full duration.

Home Assistant keeps up to four messages per panel in a private local store.
A successful call queues the message, even if the panel is temporarily offline.
A full inbox rejects new messages. New messages appear before deferred ones.
The panel receives only the current bubble or a text-free badge. Meetings and
camera views pause the timer. Home Assistant polls while the inbox is active,
resumes after a restart and clears the display when the inbox empties.
Deleting the integration entry removes its inbox.

The store is local, unencrypted and may be included in backups. Messages travel
over HTTP and may appear in Home Assistant traces. Avoid sensitive content.

### AI defaults and reaction rules

In **Configure**:

- **AI defaults**: optional `ai_base_url` (HTTPS or local/LAN HTTP; root, `/v1`, or full
  `/chat/completions` accepted), `ai_model`, `ai_api_key` (password, redacted),
  `ai_timeout_seconds` (5–60, default 15), and `ai_system_prompt` (empty uses the built-in
  cat prompt in `reaction.py`, the canonical Carbon director prompt; capability registry and
  JSON Schema are appended dynamically from negotiated caps). Additional optional fields:
  `ai_temperature` (0.0-2.0, default 0.4), `ai_max_tokens` (0 uses the provider default, positive integers set an explicit budget),
  `ai_json_schema` (prefer structured JSON Schema output, default true). Per-call the AI branch of `react` overrides are `base_url`, `model`, and
  `api_key`; non-empty overrides win, and `api_key: ""` sends no key.
- **Reaction rules**: menu with Add rule, Edit rule, Delete rule, and Back. Rules support
  `state` triggers (`entity_id`, optional `from_state`/`to_state`, numeric threshold
  operator/value), `event` triggers (`event_type`, optional `event_data` key/value or JSON
  match), optional condition entity/operator/value, reaction fields, `enabled`, per-rule
  `cooldown_ms`, plus shared priority/duration orchestration. Rules dispatch through the same
  unified API and work with no AI provider.

See [`../docs/ai-reaction-api.md`](../docs/ai-reaction-api.md) for schemas, token tables,
examples, the copy-paste cat system prompt, firmware path/response behavior, and the
`esp-cat-display/cat/` JSON token source-of-truth split. Firmware extension workflow lives in
[`.agents/skills/esp-cat-extension/SKILL.md`](../.agents/skills/esp-cat-extension/SKILL.md).

## Diagnostics

Download diagnostics from the integration entry page. The download includes the entry
version, redacted data/options, coordinator connection state and last error, redacted
effective config, and persisted timer state. `api_key` is replaced with `**REDACTED**`.

## Branding

The integration name is **ESP Cat Panel** (`manifest.json`, config flow, device info,
`integration_type: hub` with a panel configuration link on the device page). The cat itself
is the logo/icon: `custom_components/esp_cat/brand/` contains `icon.png` (256×256),
`icon@2x.png` (512×512), and tightly cropped orange-cat `logo.png` (768×256) /
`logo@2x.png` (1536×512) centered on a clean wide white canvas (not the dashboard preview
image). Home Assistant 2026.3+ loads local brand images directly. UI strings, option
descriptions, menu labels, services and icons are translated in English and German.

## Extensibility

`protocol/` is a stdlib-only package split by responsibility: `schema.py` (roles,
defaults, constants), `values.py` (parsing/formatting/snapshots), `timers.py`
(`PanelTimers`), `config.py` (normalization/validation/migration), and `render.py`
(signal/mood rules and URL builder); `__init__.py` re-exports the public API and
`roles.py` re-exports role tables for the integration. To add a new sensor role:

1. Add an `EntityRole("<key>", "<section>")` entry to `ENTITY_ROLES` in
   `protocol/schema.py` and a default in `DEFAULTS` (usually `""`). `ENTITY_FIELDS`,
   `ROLES_BY_SECTION`, and the options-flow entity fields are generated automatically
   from this table. If you need a new section, also add it in `config_schema.py`
   (`entities_schema`) and in the translations/icons for `options.step.init.sections`.
2. Use the field in the relevant rule or URL builder in `protocol/render.py` (for
   example a signal evaluator or `build_panel_url`).
3. Add labels/descriptions for every new field and section in `strings.json`,
   `translations/en.json`, and `translations/de.json`.
4. Add a unit test in `tests/test_protocol.py` for the new behavior and, if UI-facing, a
   flow test in `tests/test_integration.py`.

For a new derived signal, add an evaluator returning its letter or an empty string to the ordered `SIGNAL_RULES`.
For a new mood, add an evaluator to `MOOD_RULES` (first match wins). Both
require matching firmware support (signal letter or `Mood` variant) and updated protocol
docs. Keep `protocol/` free of Home Assistant imports so the protocol tests stay pure
Python. See [`AGENTS.md`](AGENTS.md) for the module map and agent-oriented checklists.

## Troubleshooting

| Symptom | Check |
|---|---|
| `invalid_auth` during setup/reauth or `panel_auth_failed` from the action | The panel key matches the firmware `PANEL_KEY`, and the Home Assistant source IP is the one allowed by the firmware (set with `HA_IP`). |
| `cannot_connect` / setup retry | Host and port are correct, the panel is powered, on the same LAN/VLAN, and reachable from Home Assistant. |
| `invalid_response` | Wrong device/port is answering, or firmware does not expose `GET /logs`; verify the panel address and firmware. |
| `already_configured` during add/reconfigure | Another entry already uses that `host:port`; edit that entry instead. |
| Entity shows `unknown` on the panel | The configured entity is missing, unavailable, or has a non-numeric state outside the allowed range (temperature 0–99.9 °C, humidity 0–100 %, speed 0–9999.9). |
| Coffee clip does not appear | The coffee entity must enter one of the comma-separated trigger states; window length and trigger state are in options. |
| `multiple_entries` from `fetch_logs`/`fetch_debug`/`react`/`personality` | Pass `entry_id` when more than one panel is configured. |
| `debug_disabled` from `fetch_debug` or diagnostics `panel_debug.error` | Firmware debug endpoint is compile-time off by default; use an opt-in development build exposing `GET /debug`. |
| Coffee type not detected | Check `coffee_program_entity` reports one of the configured program states before (or at) the finished trigger; last recognized state is reused, otherwise normal `coffee`/`k` is sent. |
| `ai_not_configured` / `ai_request_failed` / `ai_invalid_json` / `ai_invalid_reaction` | Set AI defaults or per-call `base_url`/`model`; check the endpoint is OpenAI-compatible and reachable, and the model returns one valid reaction JSON object. Use HTTPS or local/LAN HTTP without credentials/query. |
| Stock mood never appears | Check all five stock conditions: positive EUR price, `currency: EUR`, `change_pct`, truthy `traded_today`, and `last_updated` today. |
| Duplicate reauth prompt | Auth errors start reauth once per coordinator lifetime; finish or dismiss the flow, then reload the entry after fixing the key/source IP. |

## Known limitations

- The panel and integration speak plaintext HTTP on port 8080; `PANEL_KEY` and state
  payloads are visible to the LAN. Use an isolated IoT VLAN and do not expose the panel
  to the internet. See [`../docs/security.md`](../docs/security.md).
- Flash contains the Wi-Fi password and a panel key verifier. Legacy firmware stores both keys directly.
- The integration can only configure entities that already exist in Home Assistant; it
  does not create template sensors, calendar events, or dashboard cards.
- Panel discovery, local push from panel to Home Assistant, and panel-side configuration
  are not implemented; add the panel manually and all behavior lives in Home Assistant.
- Panel `/debug` telemetry is read-only, bounded and debug mode is compile-time off by
  default; production/opt-in absence is handled as `debug_disabled` and never breaks
  diagnostics. Debug data is not exposed to LLM context or external services.
- v2 state wire is used only after successful `GET /v2/caps` negotiation; otherwise the
  integration safely falls back to v1 `/react/...` (204 transport ack) with bundled
  capability schema for prompts/validation.
- The panel widget segment is sent only when negotiated caps advertise
  `widgets_v2`/`panel_widgets`; legacy firmware still receives the exact 13-segment state
  POST without widgets. Calendar/pet/meeting widget payloads are placeholders (`-`) and
  rely on the firmware classic rendering and existing state fields.
- The template/binary-sensor helper for a window-open alert lives in Home Assistant; the
  integration stays entity-agnostic and ships no hardcoded live entity IDs.
- Stock bubbles require the exact price/attribute contract above and EUR currency.
- Timers use Home Assistant local wall-clock time; changing timezone or clock can affect
  meeting rollover and session stamps.

## Removal

1. Go to **Settings > Devices & services > ESP Cat Panel** and delete the integration
   entry. This removes its configuration, options, and stored timer state.
2. To uninstall completely, stop Home Assistant, delete
   `config/custom_components/esp_cat`, and restart.

## Local testing

For everyday plugin development, run `uv sync --locked` in this directory, then `.venv/bin/python -m pytest -W error -q tests`. The default group contains test and lint tools. The standalone holiday generator and its date stubs are optional.

For full verification, run `make ha-venv && make ha-check` from the repository root. This includes the calendar group so strict mypy checks the generator too. The equivalent full install from this directory is `uv sync --locked --group calendar`.

Production uses Home Assistant's own runtime and aiohttp. Install only the custom component. Keep extra runtime requirements empty in pyproject.toml and manifest.json unless the component gains an external dependency. See [quality policy](../docs/quality.md) before updating the test environment.

The stdlib suite (`make ha-protocol-test`) covers protocol rendering, coffee type signals/persistence, reaction normalization/path,
rules matching/cooldowns, AI URL/content/context helpers, and packaging key checks.
The integration and service suites cover config/options/reconfigure/reauth flows, menu-based options
editor (entities, AI defaults, rule add/edit/delete/save), setup/unload, reauth and retry
behavior, state-change pushes, coffee kind detection and expiry, diagnostics redaction,
`fetch_logs`, `fetch_debug` (section validation, multi-entry, disabled/auth/offline,
diagnostics redaction), `react` (capability-driven prompt/schema, preview,
fallback, cache/cooldown, dynamic bubble binding, no_reaction), `personality` persistence,
v2 state compile/ack outcomes, meeting preemption, rule engine triggers/conditions/
cooldowns/priority, and v1→v2 migration.

`tests/test_widgets.py` is the pure stdlib widget profile/validation/wire-segment suite
(`python3 -m unittest esp-cat-ha-plugin/tests/test_widgets.py` from repo root);
`tests/test_integration.py` also covers widget options editing, default profile, legacy
migration, snapshot values and negotiated widget push segments. Firmware is strictly Rust;
Python tests and integration code live only on the Home Assistant/tooling side.

## Weather outfits

Choose **Assign sensors → Weather and events → Weather or rain sensor**. The stored field is still `rain_entity`. A binary rain sensor keeps its prior behavior. For the full set, select a weather entity or use `sensor.buero_panel_weather` from [the helper package](examples/esp_cat_helpers.example.yaml). Update the panel firmware before enabling extended conditions.

| Source state | Signal | Occasional scene |
|---|---|---|
| Rain, sleet, hail or binary on | `r` | Yellow raincoat and umbrella |
| snowy, snow | `s` | Ski suit, goggles and drifting flakes |
| sunny | `u` | Sunglasses and Hawaiian shirt |
| cloudy, partlycloudy, fog, windy-variant | `o` | Knit sweater and drifting cloud |
| warm, hot | `w` | Hawaiian shirt and cold drink |
| cold, windy | `f` | Beanie, scarf and visible breath |

The example helper uses local Celsius readings. Precipitation wins, followed by daytime warmth at 24 °C or above, cloud cover, then cold at 8 °C or below. Change those rules in HA. An unavailable source produces no weather scene. The standalone indoor heat and door alerts use their own inputs.

## Verify panel video

Build with your own WIFI_SSID and HA_IP (the IPv4 address that sends panel updates). HA_PORT defaults to 8123. Use a direct, reachable HTTP endpoint on a trusted LAN. TLS-only proxies and RTSP URLs containing credentials are unsupported. No HA access token goes on the panel.

In Developer Tools → Actions, run `esp_cat.test_video` as administrator. Select entry_id if several panels are installed. Leave replay off for a 30-second camera test or turn it on for a 60-second loop of the latest completed matching Frigate event. This leaves occupancy and door automations alone. HA keeps the accelerated preview in memory for the event and streams paced frames to the small widget. The ESP32 holds only the current and incoming frames. USB output `Visitor LCD` counts completed display transfers. A meeting stops playback. A live door alert preempts replay. Frigate review alerts do not distinguish travel direction.

### Doorbell and overlapping video

In Configure → Assign sensors → Security, select the doorbell binary sensor, the Frigate replay camera and the entrance zone. The bell uses the camera timeline directly and needs no matching zone event. It also works without a camera. Use firmware 0.10.11 or newer for the bell animation. Motion alone, startup, unavailable states and repeated on events do not ring the bell.

During a meeting only a small silent bell appears beside the clock for 30 seconds. No video or character changes are allowed. The apartment door live view has priority over replays. A ring replaces a perimeter replay and blocks incoming perimeter clips while the new replay loads and plays. Another distinct ring restarts the window. An unavailable preview leaves the bell animation alone. Video stays on the server and is streamed to the small widget.

With `office_v1` firmware, select Solar & battery, Solar forecast, Presence & headphones, Office time today, Homelab & PC, UPS reserve or Room temperature trend in the City and Mountains info panel. Map the corresponding sensors in Assign sensors. Solar uses combined charge in percent (sum of stored Wh divided by sum of rated Wh times 100), generation and consumption in W or kW. Use a Home Assistant template helper for unequal batteries. Missing inputs must propagate as unavailable. Power updates follow entity changes. Forecast uses remaining energy today and tomorrow's energy in Wh or kWh plus tomorrow's peak timestamp. Presence accepts present/empty or on/off and headphones accept with/without or on/off. Uncertain readings retain the prior indication for up to 30 seconds. Office time and the two-hour temperature history use Recorder. UPS runtime takes seconds or minutes, charge and load take percent. The existing meeting view always takes priority.

Choose **Slideshow** under **Assign sensors → Info panel** to cycle through an ordered list instead of showing one card. Select widgets in playback order and set the duration from 5 to 3600 seconds per card (default 60). Choose a printer status entity as well as progress and completion time for the print slide. Only running, printing, on or active states with valid progress below 100% and an ETA can appear. Unavailable cards are skipped. The timer cancels during meetings and gives the interrupted card a fresh interval on return. The connection diagnostic exposes the most recent successfully sent slide as `last_sent_slide`. This is a delivery confirmation, not a physical screen readback.

### Tell Paul a story with one request

Use the Home Assistant action below or send its data as JSON to
`POST /api/services/esp_cat/react?return_response` with Home Assistant authentication.
Select an entry with `entry_id` if you have multiple panels.

```yaml
action: esp_cat.react
data:
  reaction:
    sequence:
      - {action: look, duration_ms: 1500}
      - {action: wave, emotion: happy, duration_ms: 2000}
      - {action: jump, duration_ms: 1200}
      - {action: dance, duration_ms: 3500}
      - {action: sleep, duration_ms: 4000}
```

For AI direction replace the entire data object with
`{"input":"Tell a five-step story. Look around, wave, jump, dance, then sleep.","fallback":false}`.
Use `preview: true` in data to inspect the plan without playing it. AI may also choose a single
action. For exact choreography use the explicit sequence.

HA checks all 2–5 steps against the negotiated v2 state capabilities before sending any.
Each needs an action. Omitted durations use the panel defaults. Maximum 10 seconds per step
and 30 seconds total. Nested stories and no-reaction steps are invalid.
HA sends one ordinary state per step and waits between steps without locking the connection.
Allow time for inference, playback and network overhead in your client timeout.
The response includes the plan in `state.sequence` and individual confirmations in `steps`.
A successful response confirms the last step started. It does not certify its full duration.
A meeting, panel rejection, hidden frame, unload or superseding reaction stops continuation.
Connection errors fail the service. Paul’s panel history records individual API actions.

For `deepseek-v4.1-flash`, the AI options offer **Thinking mode**. Off (fast) is the default.
Low requests reduced reasoning effort. Provider default omits both parameters. Other model IDs
always use their provider defaults. Story prompts request compact steps and leave defaults to HA.
No additional token cap is imposed.

### Let Paul react to an event

Send text, an object or a list in `input` or `context`. An automation can use the current
state of a device without adding a permanent role. For example, on a state change to
cleaning, use the following action with your own vacuum entity.

```yaml
action: esp_cat.react
data:
  entities: [vacuum.office]
  context:
    previous: "{{ trigger.from_state.state if trigger.from_state else 'unknown' }}"
  preview: true
```

Remove preview to play. The AI chooses a single reaction, a short story or no reaction.
A phrase such as “in drei Schritten” or “in five steps” in the input text requests an
exact length (2–5). Invalid replies get two correction attempts before failure.
Dates and measurements in raw records do not specify a story length. For precise
choreography use a manual sequence.

Explicitly requested entities take priority within the 24-entity budget. The serialized
context is limited to 6,000 characters, separate from the provider token budget. Send
compact samples for long histories. If you select one quote sensor with symbol and
change_pct, HA supplies its price and percentage to the bubble. Without confirmed
trading today, the label says Last. Background market automations remain unchanged.

Selected states, supporting context and input are sent to the configured model provider.
Remove private calendar details, credentials and personal information before sending.
Use state-change triggers instead of sending every measurement.
