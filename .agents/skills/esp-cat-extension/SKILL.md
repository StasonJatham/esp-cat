---
name: esp-cat-extension
description: Use for ESP Cat Rust animation and accessory changes, visual regressions, new clips, v1 reactions, v2 tracks and capability mismatches between Home Assistant and the ESP32.
---

# Extend ESP Cat

Start at the esp-cat root. Follow AGENTS.md and esp-cat-display/AGENTS.md. Run commands through scripts/agent.sh. Rust and JSON paths start in esp-cat-display. Python paths start in esp-cat-ha-plugin/custom_components/esp_cat.

## Choose the smallest change

Trace a working sibling from input to LCD. Specify a visible result and an invariant that must survive. Reproduce the problem or add a failing assertion first.

- Existing combination requested once? Use a v2 state. Reuse an existing action, compatible tracks and look. HA validates in `animation_state.py` and calls `compile_state_payload` in `capabilities.py`. Check negotiated capabilities before changing firmware.
- Reusable named animation? Start with `crown_happy_dance` in `cat/animations.v2.json`. Check `cat/character.v2.json` for identity, slots and layers. Follow `build/animation/registry.rs`, `build/animation/tracks.rs` and `build/animation/emit.rs`. Assert the new name and behavior in `tests/animation_contract/registry.rs` and `tests/animation_contract/runtime.rs`. A changed count alone proves nothing.
- Legacy alias, expression, look preset or duration? Use `cat/states.json` and `build/cat.rs`. Keep v1 defaults and token ordering stable. For a new base update BASE_TOKENS there and bake_pose in `build/cat/bake.rs`. Register genuinely new clips once in `src/pet/catalog.rs` alongside a sibling module. Cover each React clip in reaction_clips.
- New wearable? Trace crown through `src/pet/art.rs` (enum), `src/pet/art/motion.rs` (tokens), `src/pet/art/appearance.rs` (parse and round trip), `art/tabby/hats.rs` and `build/accessories.rs`. Update look_tokens, preset coverage and applicable v2 slots. Register new layers in `art/tabby/mod.rs`. `build.rs` already watches the directory. Test the actual LCD columns in `tests/panel/accessories.rs`.
- New input or track? Trace the HA compiler through parse_pipe_state in `src/animation/state.rs`, composition in `src/animation/runtime.rs` and react_v2 in `src/pet/mod.rs`. Check HA fallback defaults in `capability_schema.py` and the root docs/animation-v2-contract.md. Reject malformed, oversized and incompatible inputs in `tests/animation_contract/wire.rs`. Preserve meeting preemption and v1 behavior.
- New HA signal or mood? Follow the existing coffee signal or guard mood from `protocol/render.py` through `src/state/parse.rs`, `src/state/data.rs` and `src/pet/schema.rs`. Keep sensor selection configurable. Test old payloads, the new value and a malformed value.

## Rust constraints

Keep runtime Rust `no_std`, heap-free and bounded. Parse JSON only at build time. Prefer typed enums and borrowed slices. Check conversions and indexing at input boundaries. Return existing errors on invalid input. Avoid panics, unsafe code, lint exemptions and comments. Keep HA rules off the board.

Reuse anchors and shared layers. Check both themes, moving frames and foreground occlusion in `tests/character_visual.rs`. For example, adding a hat must change pixels while preserving expression and action. Compare partial repaint against full render in `tests/display_partial.rs`.

## Verify from the repository root

Run the relevant fast check while iterating. These are host tests with the locked dependency tree.

```sh
scripts/agent.sh esp-cat-display/scripts/test.sh --test animation_contract
scripts/agent.sh esp-cat-display/scripts/test.sh --test character_visual --test panel --test display_partial
```

For visuals run `scripts/agent.sh make preview matrix`. Inspect the changed scene and adjacent frames explicitly. The default preview is work. For a renderer change compare the same inputs before and after with `scripts/agent.sh esp-cat-display/scripts/test.sh --test render_bench -- --nocapture`. Separate host timings from device measurements.

Finish with `scripts/agent.sh make ci` for firmware or `scripts/agent.sh make check` otherwise. Report changed behavior, tests run, evidence and remaining gaps. Never flash the offline CI build.
