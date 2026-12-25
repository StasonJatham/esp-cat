# Regression coverage for the audit of 5ebc406

Run `make check` for the host checks and `make release-check` for both ESP32 builds, HA startup and dashboard checks. The table maps the missing assertions to the suites that own them.

| Finding | Previous coverage gap | Enforced check |
| --- | --- | --- |
| 1 LCD telemetry | Debug JSON shape alone did not verify partial transfers | animation_contract/debug_contract measures strip and byte counters, skipped and full redraws. A const assertion checks the frame geometry. |
| 2 Playback | Wire tests equated acceptance with playback | animation_contract/wire, composed_pixels and test_panel_api distinguish a first draw from suppression, identical frames, hidden widgets and preemption. |
| 3 Badge | Hit tests missed idle polling | notifications checks badge, touch, release and dialog separately. |
| 4 Video pacing | Frame skipping tests used tiny packets | test_visitor checks a multi-chunk packet with free and congested buffers and compares transmitted bytes. |
| 5 Stream end | Packet counting missed socket EOF | state/visitor checks complete, partial and empty buffers for raw and delta data. |
| 6 Deadline | The timeout status had no execution boundary test | animation_contract/runtime checks dispatch before, at and after expiry. Queued state is private to V2Request. |
| 7 Stock identity | Manual quotes always had a symbol | test_protocol checks a named sensor without a symbol alongside an unrelated stock. |
| 8 Rejected state | HA had no real placeholder response | test_panel_api and animation_contract/wire cover null, legacy rejection and invalid tokens. |
| 9 Failed setup | Reload tests assumed a successful start | test_integration retries after failed platform forwarding and checks push count. |
| 10 Coffee | Timer tests bypassed actual sensor events | test_integration exercises an attribute-only update during the original window. |
| 11 Cached fallback | Success covered without failure metadata | test_ai_services checks cached fallback source, flag and reason. |
| 12 AI transport | Manual service errors were covered separately | test_ai_services verifies native HA error translation. |
| 13 Removal | Unload and permanent removal were conflated | test_integration verifies store retention on unload and deletion on removal. |
| 14 Visitor API | OpenAPI path existence missed validation | animation_contract/wire checks both content types and the token pattern. state/visitor tests the parser. |
| 15 Timing | Separate v1 and v2 tests missed divergence | animation_contract/runtime compares dance frames, due times and expiry in lockstep. |
| 16 Signals | Registry labels did not verify emitted signals | test_protocol checks all coffee letters and expiry in a combined signal. Strict typing requires string emitters. |

Host tests use synthetic frames and simulated events. Physical touch, Wi-Fi throughput and LCD transfers require a device check after deployment.

## Follow-up audit of 87fcd1f

| Finding | Regression check |
| --- | --- |
| 1 Notification length | test_notifications, notice_http and animation_contract/wire cover a 474-byte envelope, rejection at 475, published limit and progress after rejection. |
| 2 WAN source | test_widgets moves Internet away from slots 7 and 8 with unrelated readings and checks the wire values. |
| 3 Playback flags | test_panel_api checks receipt, acceptance, playback, status and reason consistency. |
| 4 Duplicate actions | test_state_services counts legacy and v2 POSTs after a lost reply and allows retry before transmission. test_device_controls checks meeting preemption. |
| 5 Meeting history | test_state_services injects a future and an overflowing end time while preserving the daily total. |
| 6 Replay overlap | test_replay checks overlap before trimming and caps the preview request at 60 seconds. |
| 7 Cooldown | animation_contract/runtime checks espresso and latte at 0, 999 and 1000 ms. |
| 8 Restore | animation_contract/runtime checks the preceding composition just before, at and after expiry without an intervening tick. |
| 9 No-op | animation_contract/wire rejects invalid intensity, duration, speed and text even for no_reaction. |
| 10 Stale weather | card.test.mjs checks unavailable, unknown and valid weather with the same temperature. |
| 11 Disabled inputs | test_widget_validation and test_widgets check subscription lists including active alerts and hidden sensors. |
| 12 First transition | animation_contract/runtime checks numeric rest positions at entry and motion during playback. |
| 13 Response encoding | test_panel_api injects a decoding error and checks the exception type used by inbox recovery. |
| 14 HTTP framing | notice_http feeds the same ambiguous headers to both parsers. |
