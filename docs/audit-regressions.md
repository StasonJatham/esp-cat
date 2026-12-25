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

## Display 0.17.7 and Home Assistant 2.25.6

| Area and failure | Change and regression coverage |
| --- | --- |
| Rust credited time before arrival or across interruptions | Measure elapsed desk time from the actual transition. `break_requires_continuous_desk_presence` checks the 90-minute boundary. |
| Resetting the counter cancelled the break | Use elapsed minutes to select a break and presence to sustain it. `break_plays_after_its_counter_resets` checks the next frame and departure. |
| Short bonuses outlasted the selected duration | Clamp initial and subsequent frame deadlines. `short_bonus_expires_even_mid_step` checks a one-second limit. |
| Delayed wakeups left long animations behind | Consume elapsed steps up to the end of the finite clip. `late_gust_matches_an_on_time_door_sequence` compares frames and deadlines. |
| A second API command bypassed guard priority | Check the base state even during a reaction. `reaction_cannot_hide_guard_priority_from_a_second_request` mixes both API versions. |
| HA missed a first positive cat detection | Record the initial state and its departure. `test_first_cat_detection_survives_departure`. |
| Sensor removal kept office time running | Close the interval on removal. `test_removing_presence_sensor_stops_office_time`. |
| Recorder results replaced newer live events | Compare source and timestamp before replacing history. `test_recorder_lag_cannot_replace_newer_event` covers cat and window. |
| Extreme temperature broke dashboard serialization | Reject out-of-range readings before aggregation. `test_extreme_temperature_does_not_break_push`. |
| AI schema fallback continued after meeting start | Check again before the next request. `test_meeting_preempts_schema_retry`. |
| One-off provider credentials shared cached decisions | Skip cache reads and writes for overrides. `test_api_key_override_isolated_from_saved_director_cache`. |
| Value binding included omitted entities | Bind only entities included in the prompt budget. `test_binding_excludes_entities_outside_prompt_budget`. |
| Invalid ports and public IPv6 addresses passed local HTTP checks | Parse IP addresses first and validate ports. `test_reactions.py` checks valid and rejected URLs. |
| Unbounded panel responses loaded before validation | Read bounded chunks through one client and stop immediately at overflow. `test_panel_stops_reading_at_byte_limit`. |
| Malformed nested JSON and authorization errors lost their type | Translate parser recursion failures and classify 401/403 before body processing. `test_bad_json_and_auth_errors_stay_typed`. |
| OTA accepted versions outside the image format | Validate three canonical unsigned 16-bit components. `test_ota_transport`. |
| Connection setup failure consumed an OTA attempt | Restore prior state only on confirmed pre-transfer failure or meeting deferral. Preserve the retry lock for ambiguous transfers. `test_manual_install_after_rejection_and_boot_confirmation`. |
| Pending feedback disappeared between heartbeats | Accumulate counter deltas until consumed. `test_multiple_heartbeats_pending_before_observation`. |
