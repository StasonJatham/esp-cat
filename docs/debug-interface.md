# ESP Cat Debug Interface

Read-only diagnostics for the ESP32 panel, exposed by the firmware without any HA shell access or live mutation.

## Firmware endpoint

```http
GET /debug?section=all HTTP/1.1
Host: <panel host>:8080
X-Panel-Key: <PANEL_KEY>
```

- **Off by default in production:** `/debug` is compiled only with the non-default `debug-api` Cargo feature. Default release builds do not expose it; requests behave as unavailable/404. Development host tests/preview scripts enable `--features debug-api`; release `scripts/build.sh` keeps it off unless explicitly opted in (e.g. `ESP_CAT_DEBUG_API=1` for a development build). There is no runtime toggle.
- Read-only GET only. No reboot, configuration mutation, secret retrieval, or raw log payloads.
- Same source allowlist as `/logs`: Home Assistant (`HA_IP`) plus optional compile-time `LOG_CLIENT_IP`.
- Constant-time `X-Panel-Key` authentication.
- `section` is optional: `all` (default), `identity`, `runtime`, `display`, `reactions`, `network`. Unknown/malformed sections return HTTP 400 with an error reason.
- Responses are bounded static JSON generated without heap allocation (`Buf<1024>`-style writer). No runtime JSON parser and no secret values (never `PANEL_KEY`, Wi-Fi password, raw headers, or tokens).
- `/logs` remains the OTLP/HTTP log stream; `/debug` exposes counters/identity/telemetry only.

## Telemetry schema (units and meanings)

```json
{
  "schema": 1,
  "firmware": {"version": "0.1.0", "build": "<build id/hash>", "target": "esp32s3"},
  "identity": {"chip": "esp32s3", "revision": 0, "mac": "aa:bb:cc:dd:ee:ff", "short_id": "aabbccddeeff", "reset_reason": "poweron|software|panic|unknown", "uptime_ms": 123456},
  "runtime": {"mode": "normal|meeting|offline", "heap_free_bytes": 12345, "heap_used_bytes": 12345, "stack_high_water_bytes": null, "active_animation": "happy", "active_tracks": 2, "reaction_active": true, "heartbeat_age_ms": 1200},
  "display": {"render_cycles": 100, "last_render_ms": 1.2, "max_render_ms": 2.3, "strips": 80, "bytes": 307200, "full_updates": 100, "dirty_updates": 0, "skipped_redraws": 0, "last_event_to_display_ms": 3.1, "max_event_to_display_ms": 4.0},
  "reactions": {"received": 10, "accepted": 8, "rejected": 1, "played": 7, "last_rejection_reason": "meeting", "last_animation": "happy"},
  "network": {"ip": "192.0.2.23", "rssi_dbm": -55, "last_state_post_ms_ago": 1200, "last_state_post_status": 204}
}
```

Fields unavailable on a build/hardware target must be present as `null` rather than fabricated values. Counters are cheap saturating atomics/static values; no allocation or noisy per-frame logging. `display.bytes`/`strips` describe the most recent update (full frame currently 80 strips / 307,200 bytes for 480×320 RGB565; dirty-column updates report actual changed ranges). `reactions` counters distinguish transport reception, validation/application acceptance, rejection, and actual playback start. `heartbeat_age_ms` and `last_state_post_ms_ago` are bounded ages; missing values are `null`.

Example bounded curl (use a local shell variable; never commit real keys):

```sh
curl -fsS -H "X-Panel-Key: $PANEL_KEY" "http://192.0.2.23:8080/debug?section=runtime"
```

## Home Assistant bridge

- `PanelClient.async_fetch_debug(section)` calls `GET /debug?section=...` using the stored panel key and bounded timeout.
- Action `esp_cat.fetch_debug` (`section` optional, default `all`; `entry_id` optional for multiple panels) returns parsed telemetry, HTTP status, and `host:port`. It is read-only and never used by the AI director/context collection.
- Config-entry diagnostics include a redacted `panel_debug` snapshot when reachable; offline/auth/response failures are recorded as sanitized error text and never break diagnostics. `api_key`/`ai_api_key` remain redacted.
- No new polling loop is added; debug is fetched only on explicit action or diagnostics download.

## Verification

- Host tests cover bounded JSON serialization/escaping, auth/peer allowlist, GET-only/section validation/malformed requests, counter updates, overflow/bounds, and debug-on/debug-off feature behavior (default build has no endpoint).
- HA tests cover API path/auth/error mapping, disabled-debug handling, action response/validation/multiple entries, diagnostics redaction/failure safety, and no LLM exposure.
- Live read-only `GET /debug` verification requires an authorized deployment and HA-side source; no credentials are printed and no live panel/HA mutation is performed by tests.
