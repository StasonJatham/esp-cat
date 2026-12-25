use super::*;
use esp_cat::animation::{V2Outcome, parse_simple_react};

fn interlude(hour: u8, id: Id) -> Engine {
    (0..256)
        .find_map(|seed| {
            let c = ctx(hour);
            let mut engine = Engine::new(c, 0);
            engine.set_bonus_seconds(12);
            engine.advance(c, 20_000, seed);
            (engine.frame.id == id).then_some(engine)
        })
        .unwrap()
}

#[test]
fn idle_interludes_use_daypart_meals_and_preserve_the_seasonal_hat_slot() {
    for hour in [7, 15, 19] {
        let c = ctx(hour);
        let mut dishes = Vec::new();
        for seed in 0..256 {
            let mut e = Engine::new(c, 0);
            e.advance(c, 20_000, seed);
            let Some(scene) = e.idle_scene() else {
                continue;
            };
            assert_eq!(scene.pose(e.frame, true).look.hat, Hat::None);
            if e.frame.id == Id::Sleep {
                assert!(e.display_composition(20_000).is_none());
                continue;
            }
            assert_eq!(
                e.display_composition(20_000).unwrap().idle_scene,
                Some(scene)
            );
            if let Some(dish) = scene.dish {
                assert_eq!(e.frame.id, Id::Lunch);
                dishes.push(dish);
                for i in 6..=15 {
                    assert_eq!(scene.pose(e.frame, true).prop, Prop::Meal(dish, i));
                    e.advance(c, e.due, seed);
                }
            }
        }
        let expected = match hour {
            7 => Dish::Eggs,
            15 => Dish::Cake,
            _ => Dish::Fish,
        };
        assert!(dishes.contains(&expected));
        assert!(dishes.iter().any(|d| *d != expected));
    }
}

#[test]
fn timers_and_sensor_events_preempt_idle_without_blocking_manual_actions() {
    let c = ctx(15);
    for id in [Id::Sleep, Id::Lunch, Id::ReactDance] {
        let mut e = interlude(15, id);
        while e.due < 32_000 {
            e.advance(c, e.due, 1);
            assert_eq!(e.frame.id, id);
        }
        assert_eq!(e.due, 32_000);
        e.advance(c, e.due, 1);
        assert!(e.idle_scene().is_none());
        assert_eq!(e.frame.id, Id::Work);
        for (next, expected) in [
            (Context { guard: true, ..c }, Id::Guard),
            (Context { meeting: true, ..c }, Id::Meeting),
            (Context { door: true, ..c }, Id::Door),
            (Context { cold: true, ..c }, Id::Cold),
            (Context { online: false, ..c }, Id::Disconnected),
            (
                Context {
                    signals: Context::PARCEL,
                    ..c
                },
                Id::Box,
            ),
            (
                Context {
                    signals: Context::COFFEE,
                    ..c
                },
                Id::Coffee,
            ),
        ] {
            let mut e = interlude(15, id);
            e.sync(next, 20_001);
            assert_eq!(e.frame.id, expected);
            assert!(e.idle_scene().is_none());
            assert!(e.display_composition(20_001).is_none());
        }
        let mut e = interlude(15, id);
        assert!(e.touch(c, 20_001));
        assert!(e.idle_scene().is_none());
        let mut e = interlude(15, id);
        assert!(e.react(
            react("happy/dance/85/0/none/none/none/orange/normal/classic").unwrap(),
            20_001
        ));
        assert!(e.idle_scene().is_none());
        let mut e = interlude(15, id);
        let mut state = parse_simple_react(&["dance", "50", "0", "100", "-"]).unwrap();
        state.priority = 25;
        assert_eq!(e.react_v2(state, 20_001), V2Outcome::Accepted);
        assert!(e.idle_scene().is_none());
    }
}

#[test]
fn four_idle_hours_mix_gestures_and_looks_without_consecutive_repeats() {
    let mut c = ctx(13);
    let mut e = Engine::new(c, 0);
    let mut history = Vec::new();
    let mut looks = Vec::new();
    let mut seed = 12345u32;
    while e.due < 4 * 3_600_000 {
        let t = e.due;
        c.hour = 13 + (t / 3_600_000) as u8;
        c.minute = (t / 60_000 % 60) as u8;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let previous = e.frame.id;
        e.advance(c, t, seed);
        if previous == Id::Work && e.frame.id != Id::Work {
            assert_ne!(history.last(), Some(&e.frame.id));
            history.push(e.frame.id);
            let look = (e.frame.id, e.idle_scene());
            if !looks.contains(&look) {
                looks.push(look);
            }
        }
    }
    let kinds = ALL.iter().filter(|id| history.contains(id)).count();
    println!(
        "{} idle scenes, {kinds} actions, {} combinations",
        history.len(),
        looks.len()
    );
    assert!(history.len() >= 90 && kinds >= 10 && looks.len() >= 45);
    assert!(history.contains(&Id::Sleep) && history.contains(&Id::Lunch));
}

fn fingerprint(engine: &Engine, now: u64) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    let mut data = data("150025122026", "n", false);
    data.holiday_mode = true;
    data.accessories = engine.accessories(now);
    let mut pet = screen::LivePet::EMPTY;
    let composition = engine.display_composition(now);
    for index in 0..4 {
        let frame = Frame {
            id: engine.frame.id,
            index,
        };
        let view = screen::ViewState::dashboard(data, false, frame);
        let mut dirty = screen::DirtyColumns::EMPTY;
        pet.prepare(&view, composition.as_ref(), &mut dirty);
        for x in (32..272).step_by(5) {
            let mut column = [0; 320];
            let mut cache = [usize::MAX; 12];
            if composition.is_none() {
                screen::column(&data, false, x, &mut column, &mut cache, frame);
            } else {
                pet.column(&view, x, &mut column, &mut cache);
            }
            column[40..264].hash(&mut hash);
        }
    }
    hash.finish()
}

#[test]
fn at_least_fifty_distinct_rendered_interludes_per_hundred_in_holiday_mode() {
    for weather in [
        0,
        Context::SUN | Context::signal_from_char('A').unwrap(),
        Context::FROST | Context::signal_from_char('A').unwrap(),
        Context::RAIN,
        Context::SNOW,
    ] {
        for mut seed in [42u32, 12345, 0xdeadbeef] {
            let c = Context {
                signals: Context::PRESENT | weather,
                ..ctx(15)
            };
            let mut e = Engine::new(c, 0);
            let mut looks = std::collections::BTreeSet::new();
            let mut n = 0;
            let mut reports = 0;
            for _ in 0..100_000 {
                let t = e.due;
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let old = e.frame.id;
                e.advance(c, t, seed);
                if old != Id::Work || e.frame.id == Id::Work || e.frame.id == Id::Break {
                    continue;
                }
                if matches!(
                    e.frame.id,
                    Id::Sun | Id::Rain | Id::Snow | Id::Christmas | Id::Frost
                ) {
                    reports += 1;
                }
                n += 1;
                looks.insert(fingerprint(&e, t));
                if n == 100 {
                    break;
                }
            }
            println!(
                "weather {weather}: {reports} contextual, {n} scenes and {} distinct renderings",
                looks.len()
            );
            assert_eq!(n, 100);
            assert_eq!(weather != 0, reports != 0);
            assert!(looks.len() >= 50);
        }
    }
}

#[test]
fn idle_wardrobe_respects_the_weather() {
    for signals in [
        0,
        Context::WARM,
        Context::HOT,
        Context::SUN,
        Context::RAIN,
        Context::SNOW,
    ] {
        let c = Context { signals, ..ctx(15) };
        for seed in 0..500 {
            let mut e = Engine::new(c, 0);
            e.advance(c, 20_000, seed);
            if let Some(scene) = e.idle_scene() {
                if c.has(Context::WARM | Context::HOT | Context::SUN) {
                    assert_ne!(scene.hat, Hat::Beanie);
                    assert!(!scene.scarf);
                }
                if !c.has(Context::SUN) {
                    assert_ne!(scene.glasses, Glasses::Shades);
                }
            }
        }
    }
}

#[test]
fn fixed_scenes_survive_random_bonus_deadlines() {
    let c = Context {
        signals: Context::RAIN,
        ..ctx(12)
    };
    for (state, expected) in [
        (Context { guard: true, ..c }, Id::Guard),
        (
            Context {
                meeting: true,
                guard: true,
                ..c
            },
            Id::Meeting,
        ),
        (Context { cold: true, ..c }, Id::Cold),
        (Context { door: true, ..c }, Id::Door),
        (Context { hour: 23, ..c }, Id::Sleep),
        (c, Id::Lunch),
    ] {
        let mut engine = Engine::new(state, 0);
        let mut frames = 0u16;
        let mut seed = 7u32;
        let mut wrong = 0;
        for _ in 0..10_000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            engine.advance(state, engine.due, seed.rotate_right(16));
            if engine.frame.id != expected || engine.idle_scene().is_some() {
                wrong += 1;
            } else if expected == Id::Guard {
                frames |= 1 << engine.frame.index;
            }
        }
        assert_eq!(wrong, 0, "{expected:?}");
        if expected == Id::Guard {
            assert_eq!(frames.count_ones(), u32::from(expected.spec().frames));
        }
    }
}

#[test]
fn weather_change_retires_incompatible_idle_clothing() {
    let sunny = Context {
        signals: Context::SUN,
        ..ctx(15)
    };
    let mut found = false;
    for seed in 0..1024 {
        let mut engine = Engine::new(sunny, 0);
        engine.advance(sunny, 20_000, seed);
        if engine
            .idle_scene()
            .is_some_and(|s| s.glasses == Glasses::Shades)
        {
            found = true;
            engine.sync(
                Context {
                    signals: Context::RAIN,
                    ..sunny
                },
                20_001,
            );
            assert!(engine.idle_scene().is_none());
        }
    }
    assert!(found);
}

#[test]
fn conflicting_weather_blocks_summer_outfits() {
    for cold in [
        Context::RAIN,
        Context::SNOW,
        Context::FROST,
        Context::OVERCAST,
    ] {
        let c = Context {
            signals: cold | Context::SUN | Context::HOT | Context::WARM,
            ..ctx(15)
        };
        for seed in 0..512 {
            let mut e = Engine::new(c, 0);
            e.advance(c, 20_000, seed);
            assert!(!matches!(e.frame.id, Id::Sun | Id::Warm));
            if c.has(Context::SNOW | Context::FROST) {
                assert_ne!(e.frame.id, Id::Heat);
            }
            assert!(e.idle_scene().is_none_or(|s| s.glasses != Glasses::Shades));
        }
    }
}

#[test]
fn idle_gestures_vary_within_a_scene_without_changing_clothes() {
    let c = ctx(15);
    let mut e = Engine::new(c, 0);
    let mut seed = 42u32;
    let mut starts = std::collections::BTreeSet::new();
    let mut both = 0;
    let mut scenes = 0;
    let mut first = None;
    let mut varied = false;
    for _ in 0..100_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        e.advance(c, e.due, seed);
        let id = e.frame.id;
        let Some(scene) = e.idle_scene() else {
            if first.take().is_some() {
                assert!(varied);
                if scenes == 100 {
                    break;
                }
            }
            continue;
        };
        if matches!(id, Id::Sleep | Id::Lunch | Id::ReactDrink) {
            continue;
        }
        let movement = [0, 1, 2, 3].map(|index| {
            let p = scene.pose(Frame { id, index }, true);
            (
                p.head_origin(),
                p.paw_l,
                p.paw_r,
                p.stretch,
                p.tail,
                p.ear_l,
                p.ear_r,
                p.gaze,
            )
        });
        let outfit = (id, scene.hat, scene.glasses, scene.scarf);
        if let Some((original, start)) = first {
            assert_eq!(original, outfit);
            varied |= start != movement;
        } else {
            first = Some((outfit, movement));
            varied = false;
            scenes += 1;
            starts.insert(movement);
            both += usize::from(movement.iter().any(|m| m.3 > 0 || (m.1 > 0 && m.2 > 0)));
        }
    }
    assert_eq!(scenes, 100);
    assert!(starts.len() >= 50);
    assert!(both <= 10);
}
