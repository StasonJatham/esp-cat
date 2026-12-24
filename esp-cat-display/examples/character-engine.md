# Character engine and visual matrix

The pixel-cat character is composed from independent dimensions and reusable layers instead of baking every look/action combination.

## Layers and z-order

`src/pet/art.rs` defines `Layer::ORDER`:

`tail -> body -> arms -> head -> face -> eyes -> mouth -> glasses -> hat -> neck -> item -> front_props -> effects -> bubble`

`Layer::occludes(above, below)` and `Layer::ORDER` drive deterministic composition. `Pose::layers()` resolves compatibility visibility (for example, a sleeping curl hides separate head/face/eyes/mouth/tail layers while keeping body, accessories, props, and effects). `LayerSet` is a compact 14-bit mask.

## Independent dimensions

`Pose` carries independent body position/posture/build/markings/breathing/hind legs, head offset/tilt, individual ears, eyes plus independent blink/gaze/brow, mouth shapes, independent front paw lifts/holds, tail sway/curl/style, fur color, attachments (hat/glasses/neck/item/paw items), props, effects, and pixel bubbles rendered by the bubble painter. `LookOverlay` applies the six attachment/style dimensions without touching expression or action fields:

```rust
let pose = LookOverlay::new(hat, glasses, item, fur, build, tail).with(base_pose);
```

This is the hook for Worker 2 / parent integration: v1 `/react` should resolve `Reaction::clip()` from emotion/action only and apply the requested look through `LookOverlay` (or equivalent layer composition) so a crown never replaces happy/dance and espresso never replaces sleepy.

## Motion primitives

`src/pet/art.rs` exposes integer-only deterministic primitives:

- `phase_at(t_ms, intensity)` / `phase_bounds(intensity)` / `cycle_ms(intensity)` with `Idle -> Anticipation -> Action -> Recovery` phases; higher intensity shrinks pauses/anticipation and speeds cycles.
- `scale_amp(base, intensity)` scales amplitude.
- `apply_tracks(pose, t_ms, intensity, mask)` combines bitmask tracks (`TRACK_BLINK`, `TRACK_BREATHE`, `TRACK_NOD`, `TRACK_REACH`, `TRACK_BOUNCE`, `TRACK_WALK`, `TRACK_LOOK`, `TRACK_CHEW`, `TRACK_TAIL`, `TRACK_EARS`, `TRACK_SPEAK`, `TRACK_SWAY`, `TRACK_TAP`) simultaneously.
- `Track { target, motion, repeat, speed_pct, intensity, delay_ms, duration_ms }` and `apply_track_list(pose, &tracks, t_ms, intensity, speed_pct)` mirror the declarative v2 track shape without heap or JSON. `Target`, `MotionKind`, `Effect`, `BubbleKind`, `BubbleIcon`, `Gaze`, `Brow`, `Marking`, and `Transition` tokens align with `cat/character.v2.json`.
- `apply_transition(pose, enter, exit, elapsed_ms, total_ms)` provides `pop_in`/`settle`/`fade`/`slide` pixel transitions.

## Attachment points

`Pose::head_origin()`, `Pose::paw_anchor(side)`, and `Pose::tail_anchor()` are shared anchors used by head/face/eyes/mouth/glasses/hat/neck/item/props/effects so attached layers move with the head/body.

## Build-time layer baking API

`art/tabby/mod.rs` keeps `pub fn cat(p: Pose, f: usize, paper: Color, compact: bool) -> Canvas` compatible with the existing baker and adds:

- `pub fn small(p: Pose, f: usize, paper: Color) -> Canvas` (48x40 direct canvas)
- `pub fn layers(p: Pose, f: usize, layers: LayerSet, paper: Color, compact: bool) -> Canvas`
- `pub fn layer(p: Pose, f: usize, layer: Layer, compact: bool) -> Canvas` (48x224 transparent background `tabby::TRANSPARENT = u32::MAX`)
- `pub fn layer_canvas(p: Pose, f: usize, layer: Layer) -> Canvas` (48x40 transparent)
- `pub use bubble::{draw_bubble, draw_text, text_width, BubbleSpec}` for deterministic pixel thought/speech bubbles with icon/text/value/secondary.

Reusable baking strategy for flash: bake base clip frames once plus attachment/layer strips once with transparent pixels, then compose columns in screen/main without generating the full look x action x emotion matrix (6048 look combinations in the old preset matrix). Column-run asset compression in `build.rs` remains unchanged.

## Host preview matrix

Run from the repository root. Output goes to the ignored display target directory.

```sh
make matrix
```

Outputs:

- `matrix_sheet.ppm`: 9 rows x 5 phase/time samples: crown+happy+dance, sleepy+espresso, laptop+look-around, meeting+headset+speaking+ears, sleeping+breathing+tail, stock+celebration+effects, excited/celebrate crown+shades+bounce+paw+tail+head+coin_rain+sparkle, plus low/high intensity comparison rows.
- `matrix_bubbles.ppm`: thought/speech pixel bubbles with icons, text, value, secondary.

Full panel previews remain available through `examples/preview.rs` scenes `work|laptop|meeting|door|guard|cold|gain|stock|coffee|espresso|latte|sleep`.

## Verifying

```sh
make fw-test
```

`tests/character_visual.rs` covers layer order/occlusion, preserved expression/action with every look token, all required combinations, v2 track/effect/bubble/transition primitives, intensity amplitudes/timing, identity pixels, bounds, compatibility, determinism, and component-vs-combination resource bounds.

## Extending

- New look/attachment variant: add enum variant + parse/as_str + token list in `src/pet/art.rs`, draw it in the matching `art/tabby/` layer file, keep its z-order inside the existing `Layer`, and add a row to `tests/character_visual.rs`.
- New motion: add token to `MotionKind` and `MOTION_TOKENS`, map it to a track bitmask or direct `Pose` channel in `apply_track`, and test amplitude/intensity behavior.
- New effect: add to `Effect`/`EFFECT_TOKENS`, draw in `art/tabby/effects.rs`, and add it to `Pose::effects` (bounded `EFFECT_LIMIT = 4`).
- New bubble icon/kind: add to `BubbleIcon`/`BubbleKind` and `art/tabby/bubble.rs`.
- New layer requires updating `Layer::ORDER` and the matching `src/pet/art.rs`/`art/tabby/mod.rs` dispatch plus the v2 character definition owner.
