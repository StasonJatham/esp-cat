# ESP Cat extension checks

Baseline commit `03bea9a`. Run from esp-cat with the same locked host toolchain on each revision. Compare the same inputs. These checks measure defects caught by the workflow. They do not estimate how often a model writes correct code.

## Rust timing mutations

Run `scripts/agent.sh esp-cat-display/scripts/test.sh --test panel clip_catalogue_steps_stay_in_bounds`. Keep the unmodified catalogue as the positive control. For each probe separately, in a temporary test copy replace the borrowed specification with a copy of the Work clip and substitute its play function only for Work. Delegate to the original function outside the listed condition. Each faulty case should fail and identify the offending clip, seed and steps.

| Condition | Replacement step | Before | After |
| --- | --- | --- | --- |
| seed == 0 | (255, 80) | caught | caught |
| seed == 0 | (0, 0) | caught | caught |
| seed % 100 == 99 | (255, 80) | missed | caught |
| seed % 120 == 119 | (0, 0) | missed | caught |
| hungry == 100 | (255, 80) | missed | caught |
| curious == 100 | (0, 0) | missed | caught |

The unmodified control passed both times. Seeds 0 through 599 span the current modulo 4, 10, 100 and 120 cycles. Also check u32::MAX. This does not exhaust all possible future random branches or combinations of feelings.

## Preview integrity

Use `scripts/agent.sh esp-cat-display/scripts/preview.sh target/scene.ppm door 7` with a fresh output name per case. Check exit status before inspecting an image.

- Invalid requests `misspelled 0`, `door abc` and `door 10` previously wrote misleading images. Use the first invalid index for the current Door frame count (now `door 40`). All three invalid requests must be rejected.
- `Yawn 0` previously matched `work 0` byte for byte. It now resolves to Yawn. The Work and Door 7 images remained byte-identical across the change.
- Run `scripts/agent.sh make policy-test` to check the shared skill location and negative controls for stale paths, test targets and make targets.

## Exact Rust regressions

Run each command in the focused verification block of SKILL.md. The helper uses the existing locked project test wrapper. A new test must be named with its module path. To reproduce the comparison, append each argument below to both commands and inspect their exit status.

```sh
scripts/agent.sh esp-cat-display/scripts/test.sh --test panel
scripts/agent.sh .agents/skills/esp-cat-extension/scripts/verify.sh --test panel
```

| Argument for a specific test | Original wrapper | Exact helper |
| --- | --- | --- |
| `clip_catalogue_steps_stay_in_bounds` | pass | pass |
| `accessories::reaction_look_tokens_compose_without_replacing_action_or_emotion` | pass | pass |
| `clip_catalogue_steps_no_such_test` | pass, zero tests | reject |
| `accessories::clip_catalogue_steps_stay_in_bounds` | pass, zero tests | reject |
| `meeting` | pass, five matches per build | reject |
| `clip_catalogue_steps_stay_in_bound` | pass, substring | reject |
| `reaction_look_tokens_compose_without_replacing_action_or_emotion` | pass, missing module | reject |

Also supply `clip_catalogue_steps_stay_in_bounds missing_companion` to the helper. It must fail even though one test passes. The original wrapper still supports intentional broad filters.

## Room preview

Run from the guarded root with host Cargo on PATH. Use synthetic data. The five active slots select the room. A weather token alone can produce Classic twice, even when both preview commands succeed.

```sh
for tick in 0 12; do
  scripts/agent.sh env ESP_CAT_PREVIEW_PATH='21.77/off/42.61/140023122026/above_horizon/34.3/7.8/disabled/-/69/n/@M1S.3/1798095008/0=clock:1400,1=calendar:WXS23_ALPEN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:-' ESP_CAT_WEATHER_TICK="$tick" esp-cat-display/scripts/preview.sh "target/pollen-$tick.ppm" work 0 || exit 1
done
```

Inspect both images. Confirm the mountains, airborne pollen and raised tissue at tick 12. Repeat with `@M1S` and fresh filenames for the no-pollen control. The control must remain identical. For City remove the M after @. Never infer the room or overlay from the printed Work frame.

Observed on the 0.11.5 working tree with Rust 1.96.0, comparing both halves of the 960 × 320 preview. Without the widget profile the two frames were identical. With the profile 24,344 pixels changed, all at x ≥ 228 within each half. The no-pollen control changed zero pixels. These counts describe the fixture and are not golden hashes.
