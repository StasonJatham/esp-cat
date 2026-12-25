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
