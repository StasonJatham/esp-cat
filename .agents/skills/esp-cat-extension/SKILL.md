---
name: esp-cat-extension
description: Use when implementing or debugging ESP Cat Rust animations, wearables, room weather, partial LCD redraws, card exports, or HA to ESP32 animation negotiation.
---

# Extend ESP Cat

Work from the esp-cat root. Follow AGENTS.md and the component guides. Use scripts/agent.sh for every command. Rust and JSON paths below start in esp-cat-display, Python in esp-cat-ha-plugin/custom_components/esp_cat, JS in esp-cat-ha-plugin/dashboard.

## Establish evidence first

Identify the surface (LCD, standalone HA card, or both), trigger and expected end state. Capture one working sibling and a failing case. Choose an invariant, such as a hat change leaving the paws and expression intact. For a bug, reproduce the failure first. Keep a passing control that differs by one input. For a new feature, test the observable result and one forbidden interaction.

## Pick the narrowest route

- One combination of existing capabilities → HA validates with `animation_state.py` and compiles via `compile_state_payload` in `capabilities.py`. Check the panel's negotiated capabilities first.
- New named v2 preset → follow `crown_happy_dance` in `cat/animations.v2.json` and the slots in `cat/character.v2.json`. Check `build/animation/registry.rs`, `build/animation/tracks.rs` and `build/animation/emit.rs`. Assert visible behavior at multiple elapsed times in `tests/animation_contract/runtime.rs` and registration in `tests/animation_contract/registry.rs`.
- New autonomous clip → register once in `src/pet/catalog.rs`. Follow `src/pet/catalog/door.rs` for intermittent movement. Reuse `src/pet/catalog/blocks.rs` and typed `Clip` and `Steps` in `src/pet/schema.rs`. Exercise entry, play, pause, interruption and recovery. Play must return a nonempty static slice with positive durations and indices below the frame count. Add boundary seeds for new branches to `tests/panel.rs`.
- New wearable → follow Crown through `src/pet/art.rs`, `src/pet/art/motion.rs`, `src/pet/art/appearance.rs`, `art/tabby/hats.rs`, `build/accessories.rs` and the applicable slots. Preserve anchors, layers and occlusion in `art/tabby/mod.rs`. Check LCD columns in `tests/panel/accessories.rs`.
- Legacy v1 preset, alias or duration → `cat/states.json` and `build/cat.rs`. Preserve token order, defaults, look_tokens and reaction_clips. A new base needs BASE_TOKENS and bake_pose in `build/cat/bake.rs`.
- New wire input → follow `capability_schema.py`, `src/animation/state.rs`, `src/animation/runtime.rs` and `src/pet/mod.rs`. Check `docs/animation-v2-contract.md`. Cover malformed, oversized and incompatible inputs in `tests/animation_contract/wire.rs`, v1 compatibility and meeting preemption.
- New sensor → follow configurable roles in `protocol/schema.py`, `protocol/render.py`, `src/state/parse.rs` and `src/state/data.rs`. Keep site rules in HA. Test absent, unavailable, malformed and valid values.
- Room weather → trace HA negotiation in `coordinator.py`, the prefix in `protocol/render.py`, then `Weather::parse` in `src/state/data.rs`. Check scheduling in `src/main.rs`, the tick in `src/display.rs` and selection, paint and invalidation in `src/screen/room.rs`. Preserve Classic fallback for unsupported rooms. Exercise City and Mountains, including meeting entry and exit. [Use the working room fixture](EVAL.md#room-preview).
- Standalone card → `examples/dashboard.rs` exports ALL and V2_ANIMATIONS. Add distinct German and English labels in `card.js`. Verify helper selection, meeting override and both label settings. `card.test.mjs` checks registry coverage and frame timing. The card plays baked presets, without arbitrary v2 JSON or extra widgets.

## Rust acceptance criteria

- Parse external bytes once into typed state. Test absent, invalid and maximum-length inputs separately. Use checked conversions, slice patterns and `Option` or `Result` at the boundary. Keep v1 tokens and existing wire discriminants stable.
- Keep the no_std hot path allocation-free. Bake assets on the host. Borrow static frames, reuse bounded buffers and avoid panics on external data. For small integer clocks, test the last tick followed by zero. Use wrapping arithmetic only for intentional cycles.
- For a renderer fix, replay consecutive frames into the previous buffer. Compare the entire result with a fresh render each time. Hold unrelated inputs like RSSI fixed. Measure `DirtyColumns::single_window` spans times `STRIP_BYTES` for the LCD transfer estimate. Counting changed pixels misses strip alignment and gaps.

## Verify the change

Run from the root with host Cargo and rustc on PATH. Use the [exact-test helper](scripts/verify.sh) for focused regressions. It requires each fully qualified name to pass in both default and debug-api builds. Select the relevant command and include your regression in the same target.

```sh
scripts/agent.sh .agents/skills/esp-cat-extension/scripts/verify.sh --test panel clip_catalogue_steps_stay_in_bounds meeting_interrupts_every_guard_pose_and_blocks_other_scenes
scripts/agent.sh .agents/skills/esp-cat-extension/scripts/verify.sh --test animation_contract registry::generated_registry_caps_match_compiled_tables_and_bounds runtime::v2_named_combinations_compose_independently_and_apply_to_pose wire::pipe_state_grammar_roundtrip_and_bounds
scripts/agent.sh .agents/skills/esp-cat-extension/scripts/verify.sh --test character_visual whiskers_respect_the_face_and_foreground_in_every_registered_frame
scripts/agent.sh .agents/skills/esp-cat-extension/scripts/verify.sh --test display_partial berlin_layout_keeps_footer_and_follows_local_time_and_weather storm_warning_keeps_triangle_and_respects_meetings pollen_and_clouds_move_without_changing_the_dashboard
scripts/agent.sh .agents/skills/esp-cat-extension/scripts/verify.sh --example preview preview_resolves_the_catalogue_and_rejects_bad_requests
```

For artwork, adapt `scripts/agent.sh esp-cat-display/scripts/preview.sh target/door-7.ppm door 7`. Check the reported clip and frame. Compare rest, peak and recovery in both themes. A v2 preview shows only its underlying clip. Use the runtime tests and `scripts/agent.sh make dashboard` for composed presets. Use `scripts/agent.sh make matrix` for wearables and `scripts/agent.sh make ha-protocol-test` for HA payload changes.

For renderer performance, compare identical inputs with `scripts/agent.sh esp-cat-display/scripts/test.sh --release --test render_bench -- --nocapture`. Separate host timing, estimated transfer bytes and measured device results.

Finish firmware work with `scripts/agent.sh make ci`, other implementation work with `scripts/agent.sh make check`. Before publishing run `scripts/agent.sh make release-check`. Never flash the offline CI build. Report the failing case, passing control, measured change and any unverified surface.

When editing the skill, run [its evaluation cases](EVAL.md).
