use esp_cat::pet::{
    Context, EffectCredit, Engine, Gesture, Id,
    art::{Dish, Prop},
};

fn afternoon() -> Context {
    Context {
        online: true,
        hour: 15,
        ..Context::default()
    }
}

#[test]
fn food_requires_visible_contact_then_swallow_once() {
    for &dish in Dish::ALL {
        for stop in 0..=4 {
            let c = afternoon();
            let mut engine = Engine::new(c, 0);
            engine.feelings.hungry = 70;
            assert!(engine.respond(c, 200, Gesture::Feed(dish)));
            assert_eq!(engine.feelings.hungry, 70);
            let mut count = 0;
            for n in 0..stop {
                let Prop::Meal(d, phase) = engine.gesture().unwrap().pose(engine.frame.index).prop
                else {
                    panic!()
                };
                for _ in 0..2 {
                    count += u8::from(
                        engine.presented(200, true, Some((d, phase))) == Some(EffectCredit::Meal),
                    );
                }
                if n + 1 < stop {
                    engine.advance(c, engine.due, 0);
                }
            }
            engine.sync(Context { meeting: true, ..c }, engine.due);
            assert_eq!(engine.frame.id, Id::Meeting);
            assert_eq!(engine.presented(300, true, Some((dish, 15))), None);
            assert_eq!(count, u8::from(stop >= 3));
        }
    }
}

#[test]
fn hidden_or_skipped_bites_do_not_credit_a_meal() {
    let mut engine = Engine::new(afternoon(), 0);
    for (phase, visible) in [
        (6, true),
        (9, false),
        (12, true),
        (15, true),
        (9, true),
        (10, false),
        (15, true),
    ] {
        assert_eq!(
            engine.presented(100, visible, Some((Dish::Pizza, phase))),
            None
        );
    }
}

#[test]
fn only_visible_sleep_time_counts_across_tick_wrap() {
    let c = afternoon();
    let mut engine = (0..2048)
        .find_map(|seed| {
            let mut e = Engine::new(c, 0);
            e.advance(c, 20000, seed);
            (e.idle_scene().is_some() && e.frame.id == Id::Sleep).then_some(e)
        })
        .unwrap();
    engine.frame.index = 6;
    let t = u64::from(u32::MAX);
    for (delta, visible) in [
        (0, true),
        (1000, true),
        (1100, false),
        (7000, true),
        (8999, true),
    ] {
        assert_eq!(engine.presented(t + delta, visible, None), None);
    }
    assert_eq!(
        engine.presented(t + 9000, true, None),
        Some(EffectCredit::Nap)
    );
    assert_eq!(engine.presented(t + 12000, true, None), None);
}

#[test]
fn api_recipes_reserve_the_feeding_paw_and_share_the_swallow_marker() {
    use esp_cat::animation::{
        Composition, V2_ACTION_TOKENS, V2_ITEM_TOKENS, V2_TARGET_TOKENS, V2Outcome, V2Reason,
        V2State, token_id,
    };
    use esp_cat::pet::art::sitting;
    for &dish in Dish::ALL {
        let mut engine = Engine::new(afternoon(), 0);
        let mut state = V2State::defaults();
        state.action = token_id(V2_ACTION_TOKENS, "eat");
        state.look[2] = token_id(V2_ITEM_TOKENS, dish.token());
        state.duration_ms = 5000;
        if dish.held() {
            state.track_count = 1;
            state.tracks[0].target = token_id(V2_TARGET_TOKENS, "item_paw_right").unwrap();
            assert_eq!(
                engine.react_v2(state, 100),
                V2Outcome::Rejected(V2Reason::UnsupportedFeature)
            );
            state.track_count = 0;
        }
        assert_eq!(engine.react_v2(state, 100), V2Outcome::Accepted);
        let mut credits = 0;
        for i in 0..21 {
            let time = 100 + i * 190;
            let c: Composition = engine.v2_composition(time).unwrap();
            let mut p = sitting(0);
            c.apply_pose(&mut p);
            let Prop::Meal(d, phase) = p.prop else {
                panic!("{dish:?} at {time}")
            };
            assert_eq!(dish, d);
            credits += usize::from(
                engine.presented(time, true, Some((d, phase))) == Some(EffectCredit::Meal),
            );
        }
        assert_eq!(credits, 1);
    }
}
