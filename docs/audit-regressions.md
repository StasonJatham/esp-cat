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
