use esp_cat::pet::{
    Context, Engine, Id,
    art::{Item, Prop},
};

fn context(hour: u8) -> Context {
    Context {
        online: true,
        hour,
        ..Context::default()
    }
}

#[test]
fn stories_link_visible_beats_then_recover_before_the_deadline() {
    use Id::*;
    let paths: &[&[Id]] = &[
        &[ReactDrink, Yawn, Latte, ReactSleepy, Work],
        &[ReactDrink, Coffee, Work],
        &[ReactCurious, ReactJump, ReactProud, ReactRelaxed],
        &[ReactCurious, ReactJump, ReactBashful, ReactRelaxed],
        &[ReactSurprised, ReactCurious, ReactBashful, ReactRelaxed],
        &[ReactWave, ReactDance, ReactJump],
        &[ReactRelaxed, Yawn, ReactSleepy, ReactRelaxed],
    ];
    let mut found = vec![false; paths.len()];
    let c = context(15);
    for seed in 0..2048 {
        let mut engine = Engine::new(c, 0);
        engine.set_bonus_seconds(16);
        engine.advance(c, 20000, seed);
        let mut beats = Vec::new();
        let mut sip = false;
        let mut foam = false;
        while let Some(scene) = engine.idle_scene() {
            if beats.last() != Some(&scene.beat) {
                beats.push(scene.beat);
            }
            let pose = scene.pose(engine.frame, false);
            if scene.beat == Latte {
                assert_eq!(pose.look.item, Item::Latte);
                sip |= pose.mouth != 0;
                if pose.milk_foam {
                    assert!(sip);
                    foam = true;
                }
            }
            if scene.beat == Work {
                assert!(!pose.milk_foam);
                assert_eq!(pose.prop, Prop::Laptop);
                if beats.contains(&Latte) {
                    assert!(foam && beats.contains(&ReactSleepy));
                }
            }
            assert!(engine.frame.index < engine.frame.id.spec().frames);
            assert!(engine.due <= 36000);
            let due = engine.due;
            engine.advance(c, due, seed);
            assert!(engine.due > due);
        }
        for (i, path) in paths.iter().enumerate() {
            if !found[i] && beats.starts_with(path) {
                println!("{path:?} seed {seed}");
                found[i] = true;
            }
        }
        if found.iter().all(|v| *v) {
            return;
        }
    }
    panic!("missing branches {found:?}");
}

#[test]
fn evening_drinks_leave_the_laptop_closed() {
    let c = context(19);
    let mut drinks = 0;
    for seed in 0..256 {
        let mut engine = Engine::new(c, 0);
        engine.advance(c, 20000, seed);
        if engine.frame.id != Id::ReactDrink {
            continue;
        }
        drinks += 1;
        while let Some(scene) = engine.idle_scene() {
            assert_ne!(scene.pose(engine.frame, false).prop, Prop::Laptop);
            engine.advance(c, engine.due, seed);
        }
    }
    assert!(drinks > 0);
}

#[test]
fn story_branches_yield_to_live_events_without_replaying() {
    let c = context(15);
    for (event, id) in [
        (Context { meeting: true, ..c }, Id::Meeting),
        (Context { guard: true, ..c }, Id::Guard),
        (
            Context {
                signals: Context::LATTE,
                ..c
            },
            Id::Latte,
        ),
    ] {
        let mut interrupted = 0;
        for seed in 0..128 {
            let mut engine = Engine::new(c, 0);
            engine.advance(c, 20000, seed);
            for _ in 0..9 {
                engine.advance(c, engine.due, seed);
            }
            if !engine
                .idle_scene()
                .is_some_and(|s| s.beat != engine.frame.id)
            {
                continue;
            }
            interrupted += 1;
            let now = engine.due - 1;
            engine.sync(event, now);
            assert!(engine.idle_scene().is_none());
            assert_eq!(engine.frame.id, id);
            engine.sync(c, now + 1);
            assert!(engine.scene_seed().is_none());
            assert_eq!(engine.frame.id, Id::Work);
        }
        assert!(interrupted > 0);
    }
}

#[test]
fn adventures_have_distinct_phases_and_yield_immediately_to_meetings() {
    use esp_cat::pet::{Story, art::Posture};
    let mut poses = [false; 10];
    for (story, hour, signals, phases) in [
        (Story::Programmer, 15, 0, 4),
        (Story::LostMouse, 15, 0, 3),
        (Story::CozyRain, 15, Context::RAIN, 3),
        (Story::WinterBreak, 9, Context::FROST, 3),
        (Story::ClockOut, 18, 0, 3),
        (Story::Nightmare, 20, 0, 3),
        (Story::SlowMorning, 9, 0, 4),
        (Story::Cardboard, 15, 0, 3),
        (Story::Yarn, 15, 0, 3),
        (Story::Spill, 15, 0, 3),
        (Story::Room, 15, 0, 3),
    ] {
        let c = Context {
            signals,
            ..context(hour)
        };
        let (mut e, seed) = (0..4096)
            .find_map(|seed| {
                let mut e = Engine::new(c, 0);
                e.advance(c, 20000, seed);
                e.idle_scene()
                    .is_some_and(|s| s.story == story)
                    .then_some((e, seed))
            })
            .unwrap_or_else(|| panic!("unreachable {story:?} at {hour}"));
        let mut last = 0;
        while let Some(scene) = e.idle_scene() {
            if scene.story != story {
                break;
            }
            let pose = scene.pose(e.frame, false);
            if scene.stage > last {
                assert_eq!(scene.stage, last + 1);
                last = scene.stage;
                assert_eq!(scene.motion_id(), 8 + last);
                assert!(e.due <= 36000);
            }
            poses[pose.posture as usize] = true;
            if last == phases && e.frame.index == 3 {
                break;
            }
            e.advance(c, e.due, seed);
        }
        assert_eq!(last, phases);
        println!(
            "{story:?} seed={seed} hour={hour} signals={signals} elapsed={}ms",
            e.due - 20000
        );
        e.sync(Context { meeting: true, ..c }, e.due - 1);
        assert!(e.idle_scene().is_none());
        assert_eq!(e.frame.id, Id::Meeting);
    }
    assert!(poses[Posture::Back as usize]);
    assert!(poses.into_iter().all(|seen| seen));
}

#[test]
fn weather_and_time_constrain_adventures_for_the_whole_scene() {
    use esp_cat::pet::Story;
    for (hour, signals) in [
        (9, Context::FROST),
        (9, Context::HOT),
        (15, 0),
        (18, Context::RAIN),
        (20, 0),
    ] {
        let c = Context {
            signals,
            ..context(hour)
        };
        for seed in 0..512 {
            let mut e = Engine::new(c, 0);
            e.advance(c, 20000, seed);
            let Some(scene) = e.idle_scene() else {
                continue;
            };
            match scene.story {
                Story::CozyRain | Story::WinterBreak => {
                    let expected = if scene.story == Story::WinterBreak {
                        Context::FROST
                    } else {
                        Context::RAIN
                    };
                    assert_eq!(signals, expected);
                    e.sync(context(hour), 20001);
                    assert!(e.idle_scene().is_none());
                }
                Story::Nightmare => assert!(hour >= 20),
                Story::ClockOut => assert!(hour >= 17),
                Story::SlowMorning => assert!(hour < 11),
                Story::Programmer | Story::LostMouse => assert!(hour < 18),
                _ => {}
            }
        }
    }
}

#[test]
fn pizza_brings_the_free_paw_up_only_after_the_final_bite() {
    use esp_cat::pet::{Story, art::Dish};
    let c = context(18);
    let mut e = (0..4096)
        .find_map(|seed| {
            let mut engine = Engine::new(c, 0);
            engine.advance(c, 20000, seed);
            engine
                .idle_scene()
                .is_some_and(|s| s.story == Story::Supper)
                .then_some(engine)
        })
        .expect("pizza must remain a reachable evening dish");
    let scene = e.idle_scene().unwrap();
    assert_eq!(scene.dish, Some(Dish::Pizza));
    for frame in 6..16 {
        e.frame.index = frame;
        let pose = scene.pose(e.frame, false);
        assert_eq!(pose.paw_l > 0, frame == 15);
        assert_eq!(pose.prop, Prop::Meal(Dish::Pizza, frame));
    }
}

#[test]
fn drink_returns_once_to_base_without_reusing_the_reserved_slot() {
    for (hour, minute, desk) in [
        (5, 59, false),
        (6, 0, true),
        (17, 59, true),
        (18, 0, false),
        (15, 0, false),
    ] {
        let c = Context {
            minute,
            signals: if desk { Context::PRESENT } else { 0 },
            ..context(hour)
        };
        let start = if desk { 90000 } else { 20000 };
        let mut drinks = 0;
        for seed in 0..512 {
            let mut e = Engine::new(c, 0);
            e.advance(c, start, seed);
            if e.frame.id != Id::ReactDrink {
                continue;
            }
            drinks += 1;
            let terminal = if hour < 18 {
                Id::Work
            } else {
                Id::ReactRelaxed
            };
            let mut arrivals = 0;
            let mut previous = None;
            while let Some(scene) = e.idle_scene() {
                if scene.beat == terminal && previous != Some(terminal) {
                    arrivals += 1;
                }
                previous = Some(scene.beat);
                e.advance(c, e.due, seed);
            }
            assert_eq!(arrivals, 1);
            assert!(e.due < start + 20000);
            while e.due < start + 60000 {
                assert_eq!(e.frame.id, Id::Work);
                e.advance(c, e.due, seed);
            }
        }
        assert_eq!(drinks > 0, hour != 5, "hour {hour}");
    }
}

#[test]
fn toys_have_three_reachable_endings_and_allow_interruption_at_every_stage() {
    use esp_cat::pet::Story;
    let c = context(15);
    for toy in [Story::Cardboard, Story::Yarn] {
        for (needs, end) in [
            ([0; 5], Id::ReactBashful),
            ([0, 100, 0, 0, 0], Id::ReactSleepy),
            ([0, 0, 100, 0, 0], Id::ReactProud),
        ] {
            for interrupt in 0..=4 {
                let mut e = (0..4096)
                    .find_map(|seed| {
                        let mut e = Engine::new(c, 0);
                        e.set_needs(Some(needs));
                        e.advance(c, 20000, seed);
                        e.idle_scene().is_some_and(|s| s.story == toy).then_some(e)
                    })
                    .unwrap();
                let mut last = 0;
                while let Some(scene) = e.idle_scene() {
                    assert_eq!(scene.story, toy);
                    last = scene.stage;
                    if last == 3 {
                        assert_eq!(scene.beat, end);
                    }
                    if last == interrupt {
                        e.sync(Context { meeting: true, ..c }, e.due - 1);
                        break;
                    }
                    e.advance(c, e.due, 0);
                }
                assert_eq!(last, interrupt.min(3));
                assert_eq!(
                    e.frame.id,
                    if interrupt == 4 {
                        Id::Work
                    } else {
                        Id::Meeting
                    }
                );
                assert!(e.idle_scene().is_none() && e.due < 36000);
            }
        }
    }
}
