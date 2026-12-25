use super::*;

#[test]
fn v1_compat_and_simple_happy_dance_semantics_preserved_with_v2() {
    let c = ctx(10);
    let v1 = state::parse_react(
        "POST /react/happy/wave/80/0/none/round/fish/cream/fluffy/short HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "k",
    )
    .unwrap();
    assert_eq!(v1.clip(), Id::ReactWave);
    let mut engine = Engine::new(c, 0);
    let simple_happy = parse_simple_react(&["happy", "50", "0", "100", "-"]).unwrap();
    assert_eq!(engine.react_v2(simple_happy, 0), V2Outcome::Accepted);
    assert_eq!(engine.frame.id, Id::ReactHappy);
    assert_eq!(
        engine.react_v2(
            parse_simple_react(&["dance", "50", "0", "100", "-"]).unwrap(),
            50
        ),
        V2Outcome::Accepted
    );
    assert_eq!(engine.frame.id, Id::ReactDance);
    assert!(engine.react(v1, 5000));
    assert!(engine.v2_active().is_none());
    assert_eq!(engine.frame.id, Id::ReactWave);
    let v1_happy = state::parse_react(
        "POST /react/happy/auto/50/0/none/none/none/orange/normal/classic HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "k",
    )
    .unwrap();
    assert_eq!(v1_happy.clip(), Id::ReactHappy);
    assert_eq!(v1_happy.resolved_duration_ms(), 2500);
}

#[test]
fn v2_named_combinations_compose_independently_and_apply_to_pose() {
    let c = ctx(10);
    let mut engine = Engine::new(c, 0);
    let crown = parse_simple_react(&["crown_happy_dance", "85", "0", "100", "-"]).unwrap();
    assert_eq!(engine.react_v2(crown, 0), V2Outcome::Accepted);
    assert_eq!(engine.frame.id, Id::ReactDance);
    let comp = engine.v2_composition(250).unwrap();
    assert_eq!(comp.emotion_token(), "happy");
    assert_eq!(comp.action_token(), "dance");
    assert_eq!(comp.look_hat(), "crown");
    assert_eq!(comp.face_eyes(), "happy");
    let mut pose = Pose {
        eyes: Eyes::Happy,
        look: CatLook {
            mouth: Mouth::Smile,
            arms: Arms::Wave,
            ears: Ears::Tufted,
            head: HeadShape::Fluffy,
            ..CatLook::DEFAULT
        },
        ..bob(0)
    };
    comp.apply_pose(&mut pose);
    assert_eq!(pose.eyes, Eyes::Happy);
    assert_eq!(pose.look.mouth, Mouth::Smile);
    assert_eq!(pose.look.arms, Arms::Wave);
    assert_eq!(pose.look.ears, Ears::Tufted);
    assert_eq!(pose.look.head, HeadShape::Fluffy);
    assert_eq!(pose.look.hat, Hat::Crown);

    let mut engine = Engine::new(c, 0);
    let sleepy = parse_simple_react(&["sleepy_espresso", "70", "0", "100", "-"]).unwrap();
    assert_eq!(engine.react_v2(sleepy, 0), V2Outcome::Accepted);
    assert_eq!(engine.frame.id, Id::Espresso);
    let comp = engine.v2_composition(300).unwrap();
    assert_eq!(comp.emotion_token(), "sleepy");
    assert_eq!(comp.look_item(), "espresso");
    let sleepy_pose = Pose {
        eyes: Eyes::Closed,
        look: CatLook {
            mouth: Mouth::Neutral,
            ears: Ears::Folded,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    };
    let mut pose = sleepy_pose;
    comp.apply_pose(&mut pose);
    assert_eq!(pose.look.item, Item::Espresso);
    assert_eq!(pose.look.ears, Ears::Folded);

    let mut engine = Engine::new(c, 0);
    assert_eq!(
        engine.react_v2(
            parse_simple_react(&["laptop", "70", "0", "100", "-"]).unwrap(),
            0
        ),
        V2Outcome::Accepted
    );
    assert_eq!(engine.frame.id, Id::Work);
    let comp = engine.v2_composition(500).unwrap();
    assert_ne!(comp.props & (1 << 1), 0);
    let mut pose = Pose {
        prop: Prop::None,
        ..sitting(0)
    };
    comp.apply_pose(&mut pose);
    assert_eq!(pose.prop, Prop::Laptop);

    let mut engine = Engine::new(c, 0);
    assert_eq!(
        engine.react_v2(
            parse_simple_react(&["sleeping", "60", "0", "100", "-"]).unwrap(),
            0
        ),
        V2Outcome::Accepted
    );
    assert_eq!(engine.frame.id, Id::Sleep);
    let comp = engine.v2_composition(950).unwrap();
    assert_eq!(
        comp.bubble.kind,
        esp_cat::animation::token_id(esp_cat::animation::V2_BUBBLE_TYPE_TOKENS, "thought").unwrap()
    );
    assert_eq!(
        comp.bubble.icon,
        esp_cat::animation::token_id(esp_cat::animation::V2_BUBBLE_ICON_TOKENS, "zzz").unwrap()
    );
    assert_eq!(comp.bubble_text(), "Zzz");
    assert!(
        comp.channel_present(14),
        "tail twitch should be active near 950ms"
    );
    assert!(comp.channel_present(3) || comp.channel_present(7));

    let mut engine = Engine::new(c, 0);
    assert_eq!(
        engine.react_v2(
            parse_simple_react(&["stock", "80", "0", "100", "-"]).unwrap(),
            0
        ),
        V2Outcome::Accepted
    );
    assert_eq!(engine.frame.id, Id::Gain);
    let comp = engine.v2_composition(1000).unwrap();
    assert_eq!(comp.bubble_text(), "STOCK");
    assert_eq!(comp.bubble.value.as_str(), "+4.82%");
    assert_eq!(comp.bubble.secondary.as_str(), "NVDA");
    assert_eq!(comp.effect_kind(0), Some("stock_up"));
}

#[test]
fn v2_rich_pipe_state_tracks_parallel_sequence_delay_repeat_speed_intensity_transition() {
    let c = ctx(10);
    let parts = pipe_parts();
    let body = pipe_body(&parts);
    let st = state::parse_v2_state_body(&body).unwrap();
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted);
    let comp0 = engine.v2_composition(0).unwrap();
    let comp100 = engine.v2_composition(100).unwrap();
    let comp500 = engine.v2_composition(500).unwrap();
    let _comp1500 = engine.v2_composition(1500).unwrap();
    assert_eq!(comp0.emotion_token(), "happy");
    assert_eq!(comp0.action_token(), "dance");
    assert_eq!(comp0.look_hat(), "crown");
    assert_eq!(comp0.look_glasses(), "shades");
    assert_eq!(comp0.bubble_text(), "NVDA");
    assert_eq!(comp0.bubble.value.as_str(), "187.42");
    assert_eq!(comp0.bubble.secondary.as_str(), "+4.82%");
    assert_eq!(comp0.effect_kind(0), Some("coin_rain"));
    assert_eq!(comp0.expression_strength, 85);
    assert_eq!(comp0.transition_progress, 0);
    assert!(
        (0..comp0.values.len()).all(|i| animation::channel_is_token(i as u8)
            || !comp0.channel_present(i as u8)
            || comp0.values[i] == animation::channel_rest(i as u8))
    );
    assert!(comp100.transition_progress > 0);
    assert_ne!(comp100.values, comp0.values);
    assert_ne!(comp100.values, comp500.values);
    assert!(comp0.face_eyes() == "happy");
    let mut pose = Pose { ..bob(0) };
    comp500.apply_pose(&mut pose);
    assert_eq!(pose.look.hat, Hat::Crown);
    assert_eq!(pose.look.glasses, Glasses::Shades);

    let seq = "v2|neutral|idle|50|0|100|-|-|tracks:head:nod:1:100:50:300:300;eyes:blink:2:100:50:0:200|bubble:speech,pixel,none,Hello,1.0,ok|effects:hearts:50:1000|-|85|0";
    let st = state::parse_v2_state_body(seq).unwrap();
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted);
    assert!(!engine.v2_composition(200).unwrap().channel_present(7));
    assert!(engine.v2_composition(350).unwrap().channel_present(7));
    assert!(
        engine.v2_composition(950).unwrap().channel_present(7)
            || engine.v2_composition(350).unwrap().channel_present(7)
    );

    let low = parse_pipe_state(
        "v2|neutral|dance|10|0|100|-|-|tracks:body:bounce:3:100:100:0:800|-|-|-|85|0",
    )
    .unwrap();
    let high = parse_pipe_state(
        "v2|neutral|dance|95|0|100|-|-|tracks:body:bounce:3:100:100:0:800|-|-|-|85|0",
    )
    .unwrap();
    let mut el = Engine::new(c, 0);
    let mut eh = Engine::new(c, 0);
    assert_eq!(el.react_v2(low, 0), V2Outcome::Accepted);
    assert_eq!(eh.react_v2(high, 0), V2Outcome::Accepted);
    let cl = el.v2_composition(250).unwrap();
    let ch = eh.v2_composition(250).unwrap();
    assert_eq!(cl.expression_strength, 10);
    assert_eq!(ch.expression_strength, 95);
    assert!(cl.intensity != ch.intensity);
    let mut differs = false;
    for t in [100u64, 180, 260, 340, 420] {
        let a = el.v2_composition(t).unwrap();
        let b = eh.v2_composition(t).unwrap();
        if a.values != b.values || a.channel_mask != b.channel_mask {
            differs = true;
        }
    }
    assert!(differs, "intensity must change track amplitude or timing");

    let sp = parse_pipe_state("v2|neutral|idle|50|0|200|-|-|tracks:tail:wag:2:100:50:0:400|-|-|transition:pop_in,settle,true|85|0").unwrap();
    let mut es = Engine::new(c, 0);
    assert_eq!(es.react_v2(sp, 0), V2Outcome::Accepted);
    let end_comp = es.v2_composition(2900).unwrap();
    assert!(end_comp.transition_progress > 0 || end_comp.channel_present(14));
}

#[test]
fn debug_feature_flag_matches_build_configuration() {
    assert_eq!(
        esp_cat::debug_endpoint_enabled(),
        cfg!(feature = "debug-api")
    );
}

#[test]
fn wardrobe_state_selects_the_baked_action_and_independent_accessories() {
    for name in [
        "proud",
        "relaxed",
        "bashful",
        "patisserie",
        "magic",
        "artist",
        "sweetheart",
        "pilot",
    ] {
        let state =
            parse_pipe_state(&format!("v2|neutral|{name}|75|0|100|-|-|-|-|-|-|85|0")).unwrap();
        assert_eq!(animation::animation_name(state.animation), name);
    }
    let mut parts = pipe_parts();
    parts[6] = "look:beret,monocle,croissant,orange,normal,classic";
    let state = parse_pipe_state(&pipe_body(&parts)).unwrap();
    let mut engine = Engine::new(
        Context {
            online: true,
            ..Context::default()
        },
        0,
    );
    assert_eq!(engine.react_v2(state, 0), V2Outcome::Accepted);
    assert_eq!(engine.frame.id, Id::ReactDance);
    assert_eq!(
        engine.accessories(1),
        [
            Hat::Beret as u8,
            Glasses::Monocle as u8,
            Item::Croissant as u8
        ]
    );
}

#[test]
fn queued_reactions_expire_before_mutating_the_engine() {
    let mut engine = Engine::new(ctx(10), 0);
    let st = parse_simple_react(&["dance", "50", "5000", "100", "-"]).unwrap();
    for now in [700, 701] {
        assert_eq!(
            animation::V2Request::new(1, st, 700).dispatch(&mut engine, now),
            V2Outcome::Rejected(V2Reason::Timeout)
        );
        assert!(engine.v2_active().is_none());
    }
    assert_eq!(
        animation::V2Request::new(2, st, 1400).dispatch(&mut engine, 1399),
        V2Outcome::Accepted
    );
}

#[test]
fn both_protocols_advance_dance_until_the_same_deadline() {
    let c = ctx(10);
    let mut legacy = Engine::new(c, 0);
    let mut modern = Engine::new(c, 0);
    let v1=state::parse_react("POST /react/happy/dance/50/5000/none/none/none/orange/normal/classic HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n","k").unwrap();
    assert!(legacy.react(v1, 0));
    assert_eq!(
        modern.react_v2(
            parse_simple_react(&["dance", "50", "5000", "100", "-"]).unwrap(),
            0
        ),
        V2Outcome::Accepted
    );
    for now in (0..=5000).step_by(25) {
        legacy.advance(c, now, 42);
        modern.advance(c, now, 42);
        assert_eq!(
            (legacy.frame.id, legacy.frame.index, legacy.due),
            (modern.frame.id, modern.frame.index, modern.due)
        );
        assert_eq!(legacy.frame.id == Id::ReactDance, now < 5000);
    }
}

#[test]
fn menu_items_drive_the_eating_sequence() {
    for &dish in Dish::ALL {
        let wire = format!(
            "v2|-|eat|75|6500|100|look:none,none,{},orange,normal,classic|-|-|-|-|-|85|0",
            dish.token()
        );
        let mut engine = Engine::new(ctx(10), 0);
        let state = parse_pipe_state(&wire).unwrap();
        assert_eq!(engine.react_v2(state, 0), V2Outcome::Accepted);
        for step in 0..22 {
            let mut pose = engine.frame.id.pose(0);
            engine
                .v2_composition(190 * step)
                .unwrap()
                .apply_pose(&mut pose);
            assert_eq!(pose.prop, Prop::Meal(dish, ((step % 11 + 6) % 16) as u8));
        }
    }
}

#[test]
fn simple_drinks_obey_registry_deadline() {
    for name in ["espresso", "latte"] {
        let mut engine = Engine::new(ctx(10), 0);
        let state = parse_simple_react(&[name, "50", "1000", "100", "-"]).unwrap();
        assert_eq!(engine.react_v2(state, 0), V2Outcome::Accepted);
        assert_eq!(
            engine.react_v2(state, 999),
            V2Outcome::Rejected(V2Reason::Cooldown)
        );
        assert_eq!(engine.react_v2(state, 1000), V2Outcome::Accepted);
    }
}

#[test]
fn only_live_compositions_can_be_restored() {
    for now in [999, 1000, 1001] {
        let mut engine = Engine::new(ctx(10), 0);
        for (name, t) in [("dance", 0), ("espresso", now)] {
            let state = parse_simple_react(&[name, "50", "1000", "100", "-"]).unwrap();
            assert_eq!(engine.react_v2(state, t), V2Outcome::Accepted);
        }
        assert_eq!(engine.v2_active().unwrap().previous_set, now < 1000);
    }
}
