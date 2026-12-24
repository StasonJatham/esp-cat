# Extending the pet framework

The cat is an allocation-free pixel-pet engine. Every animation is a module in `src/pet/catalog/` registered once in `src/pet/catalog.rs`.

## Adding an animation

1. Create `src/pet/catalog/<name>.rs`:

```rust
use super::*;

pub const SPEC: Clip = Clip {
    mode: Mode::Bonus,
    priority: 20,
    cooldown: 60_000,
    trigger: |c, f| c.gain && f.happy < 80,
    weight: |f| 4 + f.curious / 20,
    play: |r, _| micro(r, &[(0, 400), (1, 300), (2, 500), (3, 700)]),
    bubble: Bubble::Text("Nice!"),
    ..BONUS
};

pub fn pose(f: usize) -> Pose {
    Pose { prop: Prop::Coins, eyes: Eyes::Money, ..bob(f) }
}
```

2. Add one line to the `register!` list in `src/pet/catalog.rs` (the enum variant, module name, and module file name must agree):

```rust
Nice:nice,
```

That is all. `build.rs` reads the same catalogue, bakes every sprite frame and bubble, and `screen.rs` lays out compact clips automatically; no central rendering edit is needed.

## What a clip can configure

- **mode**: `Base` (resting/day scene), `Bonus` (random extra), `Event` (triggered special), `Tap` (touch)
- **priority**: higher wins; `Meeting` is 255 and exclusive
- **frames**: baked frame count (4 for bubbles/bonus, 12 for daily clips)
- **enter/play**: static step tables `(frame, milliseconds)`; `Blocks` like `BLINK`, `SWISH`, `FLICK`, `micro()`, `POP` are in `catalog/blocks.rs`
- **pause / cooldown**: rest time after a gesture and minimum gap before the clip can repeat
- **trigger(ctx, feelings)** and **weight(feelings)**: context gates and weighted random choice
- **bubble**: `None`, `Text("...")`, or `Quote` (pixel-font stock bubble with name, price and change percentage)

Poses use reusable parts in `src/pet/art.rs`: `eyes`, `mouth`, `gaze`, `twitch`, `tail`, `stretch`, `curl`, `typing`, `prop`, a `paint` callback for one-off accessories, and `look: CatLook` for composable parts (ears/head, mouth expression, hat, neck, glasses, item, build, arms, tail style, fur, outline). Palette and character proportions live once in `art/tabby/` (`mod.rs`, `palette.rs`, one layer file per part family); the baker rejects unknown stamp characters and out-of-bounds pixels and validates the look/expression matrices at build time.

Reaction emotions, actions, expressions, look presets, reaction clip poses and default durations are defined in `cat/states.json` and compiled into generated tables by `build.rs`. Editing existing tokens/clips is JSON-only; see `../AGENTS.md` and `.agents/skills/esp-cat-extension/SKILL.md`.

## Context signals

`pet::Context` carries `online`, `meeting`, `door`, `guard`, `cold`, `gain`, `hour`, `minute`, `christmas`, and `signals`:

- `RAIN` (`r`) — umbrella clip
- `HOT` (`h`, or climate ≥ 26 °C automatically) — fan clip
- `PARCEL` (`p`) — box clip
- `COFFEE` (`k`) — coffee-mug clip; HA sends `k` while the last coffee is under 20 minutes old
- `PRESENT` (derived from `online && !active`) — work minutes, triggers the 90-minute break reminder

HA sends optional signal letters after the mood (`.../mood/rp`), optionally followed by UTC epoch seconds (`.../mood/rp/1798123456`). Stock gains carry `<symbol>-<price_cents>-<change_pct_tenths>` after `q`. A new signal needs a `Context::XXX` bit and a letter arm in `Context::signal_from_char`; `state::parse` calls `parse_signals`, and `Data::context` maps the result into the pet context. Gate any new clip on `c.has(Context::...)`. Also map the new signal in the Home Assistant plugin (`../esp-cat-ha-plugin/custom_components/esp_cat`, see `../esp-cat-ha-plugin/README.md`); entity mapping is configured in the UI. Adding a new mood state still touches `Mood`, `Mood::parse`, and `Data::context` in `src/state/data.rs`.

## Feelings

`Feelings` updates every engine sync/minute: `hungry` (lunch window), `tired` (morning/evening), `happy` (touch + decay), `curious`/`bored` (idle while at desk, reset by meeting/offline/night), `work_minutes` (desk session). Clip weights and triggers read them directly.

## Testing checklist

Run `esp-cat-display/scripts/test.sh` (from the repo root). The suite validates the clip catalogue, bakes/renders every sprite frame through both themes and the DMA cache, and covers bonus selection, cooldowns, and priority rules. Add a focused test for any new trigger/priority rule in `tests/panel.rs` (see `long_work_reminds_to_take_a_break` and `pet_schedules_gestures_and_priorities`).


## Extending states, modes, outfits and props

- **States / context signals**: add a `Context::XXX` bit and a letter arm in `Context::signal_from_char` (`src/pet/mod.rs`); `state::parse_signals` maps the letter automatically. Add the matching signal mapping in the Home Assistant plugin (`../esp-cat-ha-plugin/custom_components/esp_cat`, see `../esp-cat-ha-plugin/README.md`). Map derived state in `Data::context`. Clips gate with `c.has(Context::XXX)` or a context bool. New mood states still require extending `Mood`/`Mood::parse` and `Data::context` in `src/state/data.rs`.
- **Feelings**: add a field to `Feelings`, update it in `Feelings::update`, and read it through `e.<field>` in `trigger`/`weight`/`play` functions. State persists per boot and evolves with HA minutes.
- **Modes**: `Mode` in `pet/schema.rs` controls how `Engine::choose` picks clips (`Base` resting scene, `Bonus` random extra, `Event` priority event, `Tap` touch, `React` JSON-driven reactions). Adding a mode means adding the variant and the selection call site.
- **Part looks**: add tokens/variants in `src/pet/art.rs` (`CatLook` enums, token lists, parsers), draw each layer in the matching `art/tabby/<layer>.rs` file (hats, glasses, item, palette/fur, body, tail, arms, head, eyes, mouth, neck, props), update `art/tabby/mod.rs` and `build.rs` rerun list for new layer files, then reference the tokens in `cat/states.json` look presets or clip poses. Use `Pose::paint` for one-off accessories. Palette and stamp characters stay centralized in `art/tabby/`.
- **Props**: same as looks via `Prop` + `art/tabby/props.rs`; pose paint callbacks receive the shared `Stamp` callback for custom pixel rows.
- **Reaction states/actions/looks**: edit `cat/states.json` (see README schema) for JSON-only remaps/additions; add `reaction_clips` entries for any new `Mode::React` clip; build validation fails clearly on unknown/missing tokens or bad durations (100..600000 ms).
- **Bubbles**: `Bubble::Text` and `Quote` are baked automatically from the catalogue; `Quote` reserves a pixel-font row for live price and change percent.
- **Safety net**: `build.rs` validates every clip's frame indices/lengths and bubbles before baking, and `tests/panel.rs` repeats the check plus renders every frame through both themes and the DMA cache. Add a trigger/priority test for every new behaviour. Firmware deployment and secret-handling basics are covered in [docs/security.md](../../docs/security.md).

## Whisker clearance

Keep all whisker strokes in art/tabby/whiskers.rs. The sprite baker uses the head origin, a smaller fan for the curled pose and a lifted fan during bites. It clips each stroke at the first occupied pixel with room for a gap. Do not stamp whiskers in the head, body, props or scene artwork. Use Pose.whiskers to control visibility. Keep foreground props in their own layers so the baker sees them. The character_visual suite compares enabled and disabled renders across the catalog in both palettes, checks cheek and tail clearance and verifies the bite motion.
