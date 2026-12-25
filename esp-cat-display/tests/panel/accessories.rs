use super::*;

fn overlay_of(r: Reaction) -> LookOverlay {
    LookOverlay::new(r.hat, r.glasses, r.item, r.fur, r.build, r.tail)
}

#[test]
fn reaction_look_tokens_compose_without_replacing_action_or_emotion() {
    let default = react(&format!("neutral/auto/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(default.clip(), Id::ReactIdle);
    assert!(overlay_of(default).is_default());
    let dance = Pose {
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
    let reaction = react("happy/dance/85/0/crown/shades/none/orange/fluffy/classic").unwrap();
    assert_eq!(reaction.emotion.as_str(), "happy");
    assert_eq!(reaction.action.as_str(), "dance");
    assert_eq!(reaction.intensity, 85);
    let composed = overlay_of(reaction).with(dance);
    assert_eq!(composed.eyes, Eyes::Happy);
    assert_eq!(composed.look.mouth, Mouth::Smile);
    assert_eq!(composed.look.arms, Arms::Wave);
    assert_eq!(composed.look.ears, Ears::Tufted);
    assert_eq!(composed.look.head, HeadShape::Fluffy);
    assert_eq!(composed.look.hat, Hat::Crown);
    assert_eq!(composed.look.glasses, Glasses::Shades);
    assert_eq!(composed.look.build, Build::Fluffy);
    let sleepy = Pose {
        eyes: Eyes::Closed,
        look: CatLook {
            mouth: Mouth::Neutral,
            ears: Ears::Folded,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    };
    let espresso = react("sleepy/auto/50/0/none/none/espresso/orange/normal/classic").unwrap();
    assert_eq!(espresso.emotion.as_str(), "sleepy");
    assert_eq!(espresso.action.as_str(), "auto");
    let composed = overlay_of(espresso).with(sleepy);
    assert_eq!(composed.eyes, Eyes::Closed);
    assert_eq!(composed.look.ears, Ears::Folded);
    assert_eq!(composed.look.mouth, Mouth::Neutral);
    assert_eq!(composed.look.item, Item::Espresso);
    for &hat in HAT_TOKENS.iter().filter(|&&t| t != "none") {
        let r = react(&format!(
            "neutral/auto/50/0/{hat}/none/none/orange/normal/classic"
        ))
        .unwrap();
        assert!(ALL.contains(&r.clip()));
        assert_eq!(r.hat.as_str(), hat);
        assert_eq!(r.emotion.as_str(), "neutral");
        assert_eq!(r.action.as_str(), "auto");
        let p = overlay_of(r).with(dance);
        assert_eq!(p.look.hat.as_str(), hat);
        assert_eq!(p.look.arms, Arms::Wave);
        assert_eq!(p.eyes, Eyes::Happy);
    }
    for &glasses in GLASSES_TOKENS.iter().filter(|&&t| t != "none") {
        let r = react(&format!(
            "neutral/auto/50/0/none/{glasses}/none/orange/normal/classic"
        ))
        .unwrap();
        assert_eq!(r.glasses.as_str(), glasses);
        assert!(ALL.contains(&r.clip()));
        let p = overlay_of(r).with(dance);
        assert_eq!(p.look.glasses.as_str(), glasses);
        assert_eq!(p.look.mouth, Mouth::Smile);
    }
    for &item in ITEM_TOKENS.iter().filter(|&&t| t != "none") {
        let r = react(&format!(
            "neutral/auto/50/0/none/none/{item}/orange/normal/classic"
        ))
        .unwrap();
        assert_eq!(r.item.as_str(), item);
        assert!(ALL.contains(&r.clip()));
        let p = overlay_of(r).with(dance);
        assert_eq!(p.look.item.as_str(), item);
        assert_eq!(p.look.arms, Arms::Wave);
    }
    for &fur in FUR_TOKENS.iter().filter(|&&t| t != "orange") {
        let r = react(&format!(
            "neutral/auto/50/0/none/none/none/{fur}/normal/classic"
        ))
        .unwrap();
        assert_eq!(r.fur.as_str(), fur);
        assert!(ALL.contains(&r.clip()));
        let p = overlay_of(r).with(dance);
        assert_eq!(p.look.fur.as_str(), fur);
        assert_eq!(p.look.mouth, Mouth::Smile);
    }
    for &build in BUILD_TOKENS.iter().filter(|&&t| t != "normal") {
        let r = react(&format!(
            "neutral/auto/50/0/none/none/none/orange/{build}/classic"
        ))
        .unwrap();
        assert_eq!(r.build.as_str(), build);
        assert!(ALL.contains(&r.clip()));
        let p = overlay_of(r).with(dance);
        assert_eq!(p.look.build.as_str(), build);
        assert_eq!(p.eyes, Eyes::Happy);
    }
    for &tail in TAIL_TOKENS.iter().filter(|&&t| t != "classic") {
        let r = react(&format!(
            "neutral/auto/50/0/none/none/none/orange/normal/{tail}"
        ))
        .unwrap();
        assert_eq!(r.tail.as_str(), tail);
        assert!(ALL.contains(&r.clip()));
        let p = overlay_of(r).with(dance);
        assert_eq!(p.look.tail.as_str(), tail);
        assert_eq!(p.look.arms, Arms::Wave);
    }
    for &(id, _) in LOOK_PRESETS {
        assert!(ALL.contains(&id));
    }
}

#[test]
fn reaction_duration_defaults_overrides_clamps_and_expiry() {
    let c = ctx(10);
    let happy = react(&format!("happy/auto/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(happy.duration_ms, 0);
    assert_eq!(happy.resolved_duration_ms(), 2500);
    let mut engine = Engine::new(c, 0);
    assert!(engine.react(happy, 0));
    assert_eq!(engine.frame.id, Id::ReactHappy);
    assert_eq!(engine.reaction.unwrap().until, 2500);
    let mut t = 0;
    for _ in 0..200 {
        t = engine.due;
        engine.advance(c, t, 7);
        if engine.reaction.is_none() {
            break;
        }
    }
    assert_eq!(t, 2500);
    assert!(engine.reaction.is_none());
    assert_eq!(engine.frame.id, Id::Work);
    assert_eq!(engine.frame.index, 0);

    let neutral = react(&format!("neutral/auto/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(neutral.resolved_duration_ms(), 3000);
    let dash = react(&format!("happy/auto/50/-/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(dash.duration_ms, 0);
    assert_eq!(dash.resolved_duration_ms(), 2500);

    let xmas = react(&format!("christmas/auto/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(xmas.resolved_duration_ms(), 60_000);
    let mut engine = Engine::new(c, 0);
    assert!(engine.react(xmas, 0));
    assert_eq!(engine.frame.id, Id::ReactChristmas);
    assert_eq!(engine.reaction.unwrap().until, 60_000);

    let xmas_short = react(&format!("christmas/auto/50/5000/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(xmas_short.resolved_duration_ms(), 5000);
    let mut engine = Engine::new(c, 0);
    assert!(engine.react(xmas_short, 0));
    assert_eq!(engine.reaction.unwrap().until, 5000);

    let coffee = react(&format!("espresso/auto/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(coffee.clip(), Id::Espresso);
    assert_eq!(coffee.resolved_duration_ms(), 600_000);
    let coffee_action = react(&format!("neutral/espresso/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(coffee_action.clip(), Id::Espresso);
    assert_eq!(coffee_action.resolved_duration_ms(), 600_000);
    let mug_action = react(&format!("neutral/drink/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(mug_action.clip(), Id::ReactDrink);
    let mug_emotion = react(&format!("coffee/auto/50/0/{DEFAULT_LOOK}")).unwrap();
    assert_eq!(mug_emotion.clip(), Id::Coffee);
    assert_eq!(mug_emotion.resolved_duration_ms(), 600_000);
    let sleepy_espresso =
        react("sleepy/auto/50/0/none/none/espresso/orange/normal/classic").unwrap();
    assert_eq!(sleepy_espresso.emotion.as_str(), "sleepy");
    assert_eq!(sleepy_espresso.item, Item::Espresso);
    let sleepy = Pose {
        eyes: Eyes::Closed,
        look: CatLook {
            mouth: Mouth::Neutral,
            ears: Ears::Folded,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    };
    let overlay = LookOverlay::new(
        sleepy_espresso.hat,
        sleepy_espresso.glasses,
        sleepy_espresso.item,
        sleepy_espresso.fur,
        sleepy_espresso.build,
        sleepy_espresso.tail,
    );
    let composed = overlay.with(sleepy);
    assert_eq!(composed.eyes, Eyes::Closed);
    assert_eq!(composed.look.ears, Ears::Folded);
    assert_eq!(composed.look.item, Item::Espresso);

    assert_eq!(
        react(&format!("happy/auto/50/50/{DEFAULT_LOOK}"))
            .unwrap()
            .duration_ms,
        100
    );
    assert_eq!(
        react(&format!("happy/auto/50/700000/{DEFAULT_LOOK}"))
            .unwrap()
            .duration_ms,
        600_000
    );
    let mut manual = Reaction {
        duration_ms: 5,
        ..Reaction::default()
    };
    assert_eq!(manual.clamped().duration_ms, 100);
    manual.duration_ms = 700_000;
    assert_eq!(manual.clamped().duration_ms, 600_000);
    manual.duration_ms = 0;
    assert_eq!(manual.clamped().duration_ms, 0);
}

#[test]
fn reaction_respects_priority_meeting_offline_cooldown_and_touch() {
    let c = ctx(10);
    let r = react(&format!("happy/auto/50/2000/{DEFAULT_LOOK}")).unwrap();
    let mut meeting = c;
    meeting.meeting = true;
    let mut engine = Engine::new(meeting, 0);
    assert_eq!(engine.frame.id, Id::Meeting);
    assert!(!engine.react(r, 10));

    let mut offline = c;
    offline.online = false;
    let mut engine = Engine::new(offline, 0);
    assert_eq!(engine.frame.id, Id::Disconnected);
    assert!(!engine.react(r, 10));

    let mut door = c;
    door.door = true;
    let mut engine = Engine::new(door, 0);
    assert_eq!(engine.frame.id, Id::Door);
    assert!(engine.react(r, 10));
    engine.sync(door, 2010);
    assert_eq!(engine.frame.id, Id::Door);

    let mut guard = c;
    guard.guard = true;
    let mut engine = Engine::new(guard, 0);
    assert_eq!(engine.frame.id, Id::Guard);
    assert!(engine.react(r, 10));
    engine.sync(guard, 2009);
    assert_eq!(engine.frame.id, Id::ReactHappy);
    engine.sync(guard, 2010);
    assert_eq!(engine.frame.id, Id::Guard);
    assert!(engine.touch(guard, 2100));

    let mut cold = c;
    cold.cold = true;
    let mut engine = Engine::new(cold, 0);
    assert_eq!(engine.frame.id, Id::Cold);
    assert!(engine.react(r, 10));
    assert_eq!(engine.frame.id, Id::ReactHappy);
    let mut t;
    for _ in 0..200 {
        t = engine.due;
        engine.advance(cold, t, 3);
        if engine.reaction.is_none() {
            break;
        }
    }
    assert_eq!(engine.frame.id, Id::Cold);

    let mut engine = Engine::new(c, 0);
    assert!(engine.react(r, 0));
    engine.sync(meeting, 100);
    assert!(engine.reaction.is_none());
    assert_eq!(engine.frame.id, Id::Meeting);

    let mut engine = Engine::new(c, 0);
    assert!(engine.react(r, 0));
    engine.sync(offline, 100);
    assert!(engine.reaction.is_none());
    assert_eq!(engine.frame.id, Id::Disconnected);

    let mut engine = Engine::new(c, 0);
    assert!(engine.react(r, 0));
    engine.sync(guard, 50);
    engine.sync(door, 100);
    assert!(engine.reaction.is_some());
    engine.sync(door, 2000);
    assert!(engine.reaction.is_none());
    assert_eq!(engine.frame.id, Id::Door);

    let mut engine = Engine::new(c, 0);
    assert!(engine.react(r, 0));
    assert!(engine.touch(c, 100));
    assert_eq!(engine.frame.id, Id::Petting);
    assert!(engine.reaction.is_none());

    let mut engine = Engine::new(c, 0);
    let long = react(&format!("happy/auto/50/3000/{DEFAULT_LOOK}")).unwrap();
    assert!(engine.react(long, 0));
    assert!(!engine.react(long, 50));
    let other = react(&format!("curious/auto/50/1000/{DEFAULT_LOOK}")).unwrap();
    assert!(engine.react(other, 50));
    assert_eq!(engine.frame.id, Id::ReactCurious);
}

#[test]
fn coffee_signal_variants_select_their_clips() {
    let req = |sig: &str| {
        format!(
            "POST /27.0/off/42/140023122026/above_horizon/34.3/7.8/disabled/-/69/n/{sig} HTTP/1.1\r\nX-Panel-Key: k\r\n"
        )
    };
    for (letter, bit) in [
        ("k", Context::COFFEE),
        ("e", Context::ESPRESSO),
        ("l", Context::LATTE),
    ] {
        let d = state::parse(&req(letter), "k").unwrap().0;
        assert_eq!(d.signals, bit, "{letter}");
        assert_eq!(d.context().signals & bit, bit);
        assert_eq!(
            Context::signal_from_char(letter.chars().next().unwrap()),
            Some(bit)
        );
    }
    assert_eq!(Context::signal_from_char('x'), None);
    assert!(state::parse(&req("x"), "k").is_none());
    assert!(state::parse(&req("ke"), "k").is_some());
    assert!(state::parse(&req("rpl"), "k").is_some());

    for (bit, id) in [
        (Context::COFFEE, Id::Coffee),
        (Context::ESPRESSO, Id::Espresso),
        (Context::LATTE, Id::Latte),
    ] {
        let mut c = ctx(7);
        c.signals |= bit;
        assert_eq!(Engine::new(c, 0).frame.id, id);
        let mut meeting = c;
        meeting.meeting = true;
        assert_eq!(Engine::new(meeting, 0).frame.id, Id::Meeting);
        let mut offline = c;
        offline.online = false;
        assert_eq!(Engine::new(offline, 0).frame.id, Id::Disconnected);
    }
    let d = data("140023122026", "n", false);
    let coffee = sprite_pixels(&d, Id::Coffee, 2);
    let espresso = sprite_pixels(&d, Id::Espresso, 2);
    let latte = sprite_pixels(&d, Id::Latte, 2);
    assert!(nonempty(&coffee) && nonempty(&espresso) && nonempty(&latte));
    assert_ne!(coffee, espresso);
    assert_ne!(espresso, latte);
}

#[test]
fn json_cat_tables_and_durations_validate() {
    assert!(EMOTION_TOKENS.contains(&"christmas"));
    assert!(EMOTION_TOKENS.contains(&"coffee"));
    assert!(EMOTION_TOKENS.contains(&"espresso"));
    assert!(EMOTION_TOKENS.contains(&"latte"));
    assert!(ACTION_TOKENS.contains(&"espresso"));
    assert!(ACTION_TOKENS.contains(&"latte"));
    assert!(EXPRESSIONS.iter().any(|(n, _)| *n == "cheer"));
    assert!(expression("cheer").is_some());
    for &(id, _) in LOOK_PRESETS {
        assert!(ALL.contains(&id));
    }
    for dimension in 0..6 {
        for token in match dimension {
            0 => HAT_TOKENS,
            1 => GLASSES_TOKENS,
            2 => ITEM_TOKENS,
            3 => FUR_TOKENS,
            4 => BUILD_TOKENS,
            _ => TAIL_TOKENS,
        } {
            let mut parsed = false;
            for &(_, look) in LOOK_PRESETS {
                let fields = [
                    look.hat.as_str(),
                    look.glasses.as_str(),
                    look.item.as_str(),
                    look.fur.as_str(),
                    look.build.as_str(),
                    look.tail.as_str(),
                ];
                if fields[dimension] == *token {
                    parsed = true;
                }
            }
            assert!(parsed, "look token {token} missing from presets");
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/cat/states.json");
    let src = std::fs::read_to_string(path).unwrap();
    let root = json::parse(&src).unwrap();
    let mut durations = Vec::new();
    fn walk(v: &json::Json, out: &mut Vec<u64>) {
        match v {
            json::Json::Obj(o) => {
                for (k, val) in o {
                    if k == "duration_ms"
                        && let json::Json::Num(n) = val
                    {
                        out.push(*n as u64);
                    }
                    walk(val, out);
                }
            }
            json::Json::Arr(a) => {
                for item in a {
                    walk(item, out);
                }
            }
            _ => {}
        }
    }
    walk(&root, &mut durations);
    assert!(durations.contains(&60_000));
    assert!(durations.contains(&600_000));
    for d in durations {
        assert!(
            duration::validate_duration(d).is_ok(),
            "bad json duration {d}"
        );
    }
    assert!(duration::validate_duration(99).is_err());
    assert!(duration::validate_duration(100).is_ok());
    assert!(duration::validate_duration(600_000).is_ok());
    assert!(duration::validate_duration(600_001).is_err());
    assert_eq!(Reaction::MIN_DURATION_MS, duration::MIN_DURATION_MS);
    assert_eq!(Reaction::MAX_DURATION_MS, duration::MAX_DURATION_MS);
}

#[test]
fn morning_yawn_is_a_rare_cooled_bonus() {
    assert_eq!(Id::Yawn.spec().mode, Mode::Bonus);
    assert!(Id::Yawn.spec().cooldown >= 45_000);
    let sleepy = Feelings {
        tired: 100,
        ..Feelings::default()
    };
    let morning = (Id::Morning.spec().play)(0, sleepy);
    assert!(morning.iter().all(|&(frame, _)| frame <= 5));
    let c = ctx(7);
    let mut can_yawn = false;
    for random in 0..300u32 {
        let mut engine = Engine::new(c, 0);
        engine.advance(c, 20_000, random);
        if engine.frame.id == Id::Yawn {
            can_yawn = true;
            break;
        }
    }
    assert!(can_yawn);
}

#[test]
fn accessories_reach_lcd_columns_without_replacing_the_action() {
    let mut d = data("140023122026", "n", false);
    let mut engine = Engine::new(ctx(10), 0);
    let reaction = react("proud/auto/50/3600/chef/aviator/donut/orange/normal/classic").unwrap();
    assert!(engine.react(reaction, 0));
    let frame = engine.frame;
    assert_eq!(frame.id, Id::ReactProud);
    let parts = engine.accessories(1);
    assert_eq!(
        parts,
        [Hat::Chef as u8, Glasses::Aviator as u8, Item::Donut as u8]
    );
    for (layer, &part) in parts.iter().enumerate() {
        let mut found = false;
        let mut cached = [0; 320];
        let mut keys = [usize::MAX; 12];
        for x in 32..272 {
            d.accessories = [0; 3];
            let mut plain = [0; 320];
            screen::column(&d, false, x, &mut plain, &mut [usize::MAX; 12], frame);
            d.accessories[layer] = part;
            screen::column(&d, false, x, &mut cached, &mut keys, frame);
            found |= plain != cached;
            d.accessories = [0; 3];
            screen::column(&d, false, x, &mut cached, &mut keys, frame);
            assert_eq!(plain, cached);
        }
        assert!(found, "invisible layer {layer}");
    }
    assert_eq!(engine.accessories(3600), [0; 3]);
    engine.sync(
        Context {
            meeting: true,
            ..ctx(10)
        },
        100,
    );
    assert_eq!(engine.accessories(100), [0; 3]);
    assert_eq!(engine.frame.id, Id::Meeting);
}

#[test]
fn door_alert_shivers_in_front_of_the_door_until_meeting_preempts() {
    let c = Context {
        door: true,
        cold: false,
        ..ctx(10)
    };
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.frame.id, Id::Door);
    assert!(!Id::Door.compact());
    for f in 0..4 {
        let p = Id::Door.pose(f);
        assert!(p.prop == Prop::Door && p.look.neck == Neck::Scarf);
        assert_eq!(p.mouth, 0);
    }
    assert!(Id::Door.pose(1).eyes == Eyes::Cold);
    assert_ne!(
        Id::Door.pose(1).head_origin(),
        Id::Door.pose(2).head_origin()
    );
    engine.sync(Context { meeting: true, ..c }, 100);
    assert_eq!(engine.frame.id, Id::Meeting);
}

#[test]
fn weather_and_holidays_are_contextual_infrequent_and_interruptible() {
    for (letter, id) in [
        ('h', Id::Heat),
        ('r', Id::Rain),
        ('s', Id::Snow),
        ('u', Id::Sun),
        ('o', Id::Overcast),
        ('w', Id::Warm),
        ('f', Id::Frost),
        ('A', Id::Christmas),
        ('B', Id::Bloom),
        ('C', Id::Crescent),
        ('D', Id::Candle),
        ('E', Id::Lotus),
        ('F', Id::Lantern),
        ('G', Id::Diya),
        ('H', Id::Harvest),
        ('I', Id::Quiet),
        ('J', Id::Confetti),
        ('K', Id::Starry),
        ('L', Id::Evergreen),
    ] {
        let c = Context {
            signals: Context::signal_from_char(letter).unwrap(),
            ..ctx(10)
        };
        if ('B'..='L').contains(&letter) {
            for frame in 0..id.spec().frames as usize {
                (id.pose(frame).paint)(
                    &mut |x, y, side, rows| {
                        assert!(y >= 22 && y + rows.len() as i32 <= 32, "{id:?}");
                        for row in rows {
                            let end = x + side * (row.len() as i32 - 1);
                            assert!((6..=34).contains(&x) && (6..=34).contains(&end), "{id:?}");
                        }
                    },
                    frame,
                );
            }
        }
        let spec = id.spec();
        assert_eq!(spec.mode, Mode::Bonus);
        assert!(spec.cooldown >= 600_000);
        assert!(!(spec.trigger)(ctx(10), Feelings::default()));
        let mut selected = false;
        let mut skipped = false;
        for seed in 0..256 {
            let mut engine = Engine::new(c, 0);
            assert_eq!(engine.frame.id, Id::Work);
            engine.advance(c, 20_000, seed);
            if engine.frame.id == id {
                if !selected {
                    let mut frames = 0;
                    while engine.due < 80_000 {
                        engine.advance(c, engine.due, seed);
                        assert_eq!(engine.frame.id, id);
                        frames += 1;
                    }
                    assert!(frames > 5);
                    let mut custom = Engine::new(c, 0);
                    custom.set_bonus_seconds(12);
                    custom.advance(c, 20_000, seed);
                    while custom.due < 32_000 {
                        custom.advance(c, custom.due, seed);
                        assert_eq!(custom.frame.id, id);
                    }
                    while custom.frame.id == id && custom.due < 45_000 {
                        custom.advance(c, custom.due, seed);
                    }
                    assert_eq!(custom.frame.id, Id::Work);
                    let mut interrupted = Engine::new(c, 0);
                    interrupted.advance(c, 20_000, seed);
                    interrupted.sync(Context { door: true, ..c }, 21_000);
                    assert_eq!(interrupted.frame.id, Id::Door);
                }
                selected = true;
                engine.sync(Context { meeting: true, ..c }, 80_001);
                assert_eq!(engine.frame.id, Id::Meeting);
            } else {
                skipped = true;
            }
        }
        assert!(selected && skipped, "{id:?}");
    }
}

#[test]
fn cold_and_door_take_long_breaks_between_small_shivers() {
    for id in [Id::Door, Id::Cold] {
        let play = id.spec().play;
        for seed in 0..4 {
            let steps = play(seed, Feelings::default());
            assert_eq!(steps.last().unwrap().0, 0);
            let quiet = steps
                .iter()
                .rev()
                .take_while(|&&(i, _)| i != 1 && !(4..40).contains(&i))
                .map(|s| u32::from(s.1))
                .sum::<u32>();
            assert!(quiet >= 6000);
            if steps.iter().any(|&(i, _)| i == 1) {
                assert!(quiet >= 18000);
            }
        }
        assert_eq!(
            id.pose(1)
                .head_origin()
                .0
                .abs_diff(id.pose(2).head_origin().0),
            1
        );
    }
}

#[test]
fn milk_foam_follows_a_sip_and_only_on_milk_drinks() {
    let d = data("140023122026", "n", false);
    for id in [Id::Latte, Id::Espresso, Id::Coffee] {
        for seed in [0, 1] {
            let mut sipped = false;
            let mut seen = false;
            for &(index, _) in (id.spec().play)(seed, Feelings::default()) {
                let pose = id.pose(usize::from(index));
                let lowered = pose.mouth == 0;
                let foam = id == Id::Latte && sipped && lowered;
                assert_eq!(pose.milk_foam, foam);
                if lowered {
                    let mut column = [0; 320];
                    screen::column(
                        &d,
                        false,
                        32 + 19 * 5,
                        &mut column,
                        &mut [usize::MAX; 12],
                        Frame { id, index },
                    );
                    let y = 52 + (pose.head_origin().1 as usize + 15) * 5;
                    assert_eq!(
                        column[319 - y] == 0xf7be_u16.to_be(),
                        foam,
                        "{id:?} {index}"
                    );
                }
                sipped |= !lowered;
                seen |= foam;
            }
            assert_eq!(seen, id == Id::Latte);
        }
    }
}
