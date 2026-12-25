use esp_cat::pet::{Context, Engine, Id};
use esp_cat::state;

fn office() -> Context {
    Context {
        online: true,
        hour: 15,
        ..Context::default()
    }
}

#[test]
fn legacy_and_quantized_needs_share_the_heartbeat() {
    let parse = |bonus: &str| {
        state::parse(&format!("POST /21/off/43/150023122026/above_horizon/34/8/disabled/-/69/n//12345/{bonus} HTTP/1.1\r\nX-Panel-Key: k\r\n"),"k").map(|(data,_)|(data.bonus_seconds,data.needs))
    };
    assert_eq!(parse("b60"), Some((60, None)));
    assert_eq!(parse("b90~0f87a"), Some((90, Some([0, 100, 53, 47, 67]))));
    for bad in ["b90~", "b90~1234", "b90~12345a", "b0~12345", "b900~!3456"] {
        assert!(parse(bad).is_none());
    }
}

#[test]
fn overdue_guard_frames_catch_up_without_extending_the_clip() {
    let c = Context {
        guard: true,
        ..office()
    };
    let mut slow = Engine::new(c, 0);
    let mut reference = Engine::new(c, 0);
    for now in [800, 1550, 1680] {
        while reference.due <= now {
            reference.advance(c, reference.due, 0);
        }
        slow.advance(c, now, 0);
        assert_eq!((slow.frame, slow.due), (reference.frame, reference.due));
    }
}

#[test]
fn interleaved_sensor_ticks_and_late_frames() {
    let days = if std::env::var_os("PAUL_SOAK").is_some() {
        270
    } else {
        30
    };
    let mut engine = Engine::new(office(), 0);
    let mut now = 0;
    let mut scenes = 0;
    let mut branched = 0;
    let mut previous = None;
    let mut seed = 17_u32;
    while now < days * 86400000_u64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let minute = now / 60000;
        let c = Context {
            hour: ((minute / 60) % 24) as u8,
            minute: (minute % 60) as u8,
            meeting: minute % 97 < 9,
            guard: minute % 47 < 6,
            door: minute % 87 < 4,
            online: minute % 521 != 1,
            signals: if minute % 157 < 19 { Context::RAIN } else { 0 },
            ..office()
        };
        let before = engine.scene_seed();
        engine.advance(c, now, seed);
        if c.meeting {
            assert_eq!(engine.frame.id, Id::Meeting);
            assert!(engine.scene_seed().is_none());
        }
        assert!(engine.frame.index < engine.frame.id.spec().frames);
        assert!(engine.due > now, "{now} {:?}", engine.frame);
        scenes += usize::from(before.is_none() && engine.scene_seed().is_some());
        if let Some(scene) = engine.idle_scene() {
            if scene.beat != engine.frame.id && previous != engine.scene_seed() {
                branched += 1;
                previous = engine.scene_seed();
            }
            let pose = scene.pose(engine.frame, true);
            assert!(pose.paw_l <= 6 && pose.paw_r <= 6);
        }
        now = engine.due + u64::from(seed % 140);
    }
    assert!(scenes > 1000);
    if days > 30 {
        assert!(branched >= 50_000);
    }
    assert!(branched > scenes / 2);
    println!("{days} simulated days: {scenes} idle scenes, {branched} branched");
}

#[test]
fn meeting_preempts_even_when_every_need_is_maxed() {
    let count = if std::env::var_os("PAUL_SOAK").is_some() {
        100_000
    } else {
        10_000
    };
    for seed in 0..count {
        let c = office();
        let mut engine = Engine::new(c, 0);
        engine.set_needs(Some([100; 5]));
        engine.advance(c, 20000, seed);
        let meeting = Context { meeting: true, ..c };
        let mut now = 20000;
        for _ in 0..seed % 18 {
            now = engine.due;
            engine.advance(c, now, seed);
        }
        engine.advance(meeting, now + 1, seed);
        assert!(engine.idle_scene().is_none());
        assert_eq!(engine.frame.id, Id::Meeting);
        assert!(!engine.touch(meeting, now + 2));
        assert!(engine.display_composition(now + 2).is_none());
    }
}

#[test]
fn curiosity_branches_without_losing_equipment() {
    let c = office();
    let mut endings = [false; 2];
    for seed in 0..512 {
        let mut e = Engine::new(c, 0);
        e.advance(c, 20000, seed);
        if e.frame.id != Id::ReactCurious {
            continue;
        }
        let first = e.idle_scene().unwrap();
        let mut previous = first.beat;
        while let Some(scene) = e.idle_scene() {
            assert_eq!(
                (scene.hat, scene.glasses, scene.scarf),
                (first.hat, first.glasses, first.scarf)
            );
            if previous == Id::ReactJump && scene.beat != previous {
                assert!(matches!(scene.beat, Id::ReactProud | Id::ReactBashful));
                endings[usize::from(scene.beat == Id::ReactProud)] = true;
            }
            previous = scene.beat;
            e.advance(c, e.due, seed);
        }
    }
    assert_eq!(endings, [true, true]);
}

#[test]
fn desk_time_is_presence_gated_and_keeps_interludes() {
    let c = Context {
        signals: Context::PRESENT,
        ..office()
    };
    for (hour, active) in [(5, false), (6, true), (17, true), (18, false)] {
        let context = Context { hour, ..c };
        assert_eq!(context.at_desk(), active);
        if active {
            assert_eq!(Engine::new(context, 0).frame.id, Id::Work);
        }
    }
    let mut e = Engine::new(office(), 0);
    e.advance(office(), 20000, 42);
    assert_ne!(e.frame.id, Id::Work);
    e.sync(c, 21000);
    assert_eq!(e.frame.id, Id::Work);
    let mut now = 21000;
    let mut seed = 12345u32;
    let mut work = 0;
    let mut ids = std::collections::BTreeSet::new();
    let end = now + 3_600_000;
    while now < end {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        e.advance(c, now, seed);
        if e.frame.id == Id::Work {
            work += e.due.min(end) - now;
        } else {
            assert!(now >= 111000);
            ids.insert(e.frame.id as u8);
        }
        now = e.due;
    }
    println!("desk hour: {work} ms laptop, {} other actions", ids.len());
    assert!((2_160_000..2_700_000).contains(&work));
    assert!(ids.len() >= 8);
    for (context, id) in [
        (Context { meeting: true, ..c }, Id::Meeting),
        (Context { guard: true, ..c }, Id::Guard),
        (Context { hour: 12, ..c }, Id::Lunch),
    ] {
        e.sync(context, now);
        assert_eq!(e.frame.id, id);
    }
}

#[test]
fn patrol_uses_eight_distinct_moves_before_repeating() {
    let c = Context {
        guard: true,
        ..office()
    };
    let mut e = Engine::new(c, 0);
    for _ in 1..Id::Guard.spec().enter.len() {
        e.advance(c, e.due, 42);
    }
    let mut remaining: Vec<_> = (0..8)
        .map(|i| (Id::Guard.spec().play)(i, e.feelings))
        .collect();
    let mut patrols = 0_u16;
    while !remaining.is_empty() {
        let start = e.due;
        e.advance(c, start, 42);
        assert!((1..=8).contains(&e.patrol_move));
        patrols |= 1 << e.patrol_move;
        let index = remaining
            .iter()
            .position(|steps| steps[0] == (e.frame.index, (e.due - start) as u16))
            .unwrap();
        for &(frame, delay) in &remaining.remove(index)[1..] {
            let at = e.due;
            e.advance(c, at, 42);
            assert_eq!(e.frame.id, Id::Guard);
            assert_eq!((e.frame.index, e.due - at), (frame, u64::from(delay)));
        }
    }
    assert_eq!(patrols, 0x1fe);
}

#[test]
fn break_requires_continuous_desk_presence() {
    let desk = Context {
        signals: Context::PRESENT,
        ..office()
    };
    for away in [
        office(),
        Context {
            guard: true,
            ..desk
        },
        Context { hour: 18, ..desk },
        Context { hour: 12, ..desk },
    ] {
        let mut engine = Engine::new(away, 0);
        engine.sync(away, 90 * 60_000);
        assert_eq!(engine.feelings.work_minutes, 0);
        engine.sync(desk, 91 * 60_000 - 1);
        assert_eq!(engine.frame.id, Id::Work);
        engine.sync(desk, 181 * 60_000 - 2);
        assert_eq!(engine.feelings.work_minutes, 89);
        engine.sync(desk, 181 * 60_000 - 1);
        assert_eq!(engine.frame.id, Id::Break);
    }
}

#[test]
fn break_plays_after_its_counter_resets() {
    let desk = Context {
        signals: Context::PRESENT,
        ..office()
    };
    let mut engine = Engine::new(desk, 0);
    engine.sync(desk, 90 * 60_000);
    engine.advance(desk, engine.due, 0);
    assert_eq!((engine.frame.id, engine.frame.index), (Id::Break, 1));
    engine.sync(office(), engine.due);
    assert_eq!(engine.frame.id, Id::Work);
}

#[test]
fn short_bonus_expires_even_mid_step() {
    let c = Context {
        gain: true,
        signals: Context::RAIN | Context::HOT,
        hour: 10,
        ..office()
    };
    let mut engine = Engine::new(c, 0);
    engine.set_bonus_seconds(1);
    engine.advance(c, 20_000, 27);
    assert_eq!(engine.frame.id, Id::Gain);
    while engine.due < 21_000 {
        engine.advance(c, engine.due, 27);
    }
    assert_eq!(engine.due, 21_000);
    engine.advance(c, 21_000, 27);
    assert_eq!(engine.frame.id, Id::Work);
}

#[test]
fn late_gust_matches_an_on_time_door_sequence() {
    let c = Context {
        door: true,
        ..office()
    };
    let mut slow = Engine::new(c, 0);
    let mut reference = Engine::new(c, 0);
    slow.advance(c, slow.due, 2);
    let now = slow.due + 900;
    while reference.due <= now {
        reference.advance(c, reference.due, 2);
    }
    slow.advance(c, now, 2);
    assert_eq!((slow.frame, slow.due), (reference.frame, reference.due));
}

#[test]
fn reaction_cannot_hide_guard_priority_from_a_second_request() {
    use esp_cat::animation::{V2Outcome, V2Reason, parse_simple_react};
    let c = Context {
        guard: true,
        ..office()
    };
    let mut engine = Engine::new(c, 0);
    assert!(engine.react(esp_cat::pet::Reaction::default(), 10));
    let mut state = parse_simple_react(&["dance", "50", "0", "100", "-"]).unwrap();
    state.priority = 25;
    assert_eq!(
        engine.react_v2(state, 20),
        V2Outcome::Rejected(V2Reason::Priority)
    );
    assert!(engine.reaction.is_some());
}

#[test]
fn fatigue_adds_spaced_naps_under_the_same_daily_inputs() {
    for initial in [12345u32, 42, 0xdeadbeef] {
        let run = |fatigue| {
            let mut seed = initial;
            let mut e = Engine::new(office(), 0);
            e.set_needs(Some([0, fatigue, 0, 0, 0]));
            let mut naps = 0;
            let mut total = 0;
            while e.due < 86_400_000 {
                let t = e.due;
                let c = Context {
                    hour: (t / 3600000) as u8,
                    minute: (t / 60000 % 60) as u8,
                    ..office()
                };
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let before = e.idle_scene().is_some();
                e.advance(c, t, seed);
                if !before && e.idle_scene().is_some() {
                    total += 1;
                    naps += u32::from(e.frame.id == Id::Sleep);
                }
            }
            (naps, total)
        };
        let (low, a) = run(0);
        let (high, b) = run(100);
        println!("seed {initial}: naps {low}/{a} -> {high}/{b}");
        assert!(high * a > low * b && high > b / 10 && high * 5 <= b);
    }
}

#[test]
fn night_arrival_wakes_once_then_types_until_departure() {
    use esp_cat::pet::art::{Eyes, Prop};
    for hour in [21, 23, 0, 5] {
        let empty = Context { hour, ..office() };
        let here = Context {
            signals: Context::PRESENT,
            ..empty
        };
        let mut e = Engine::new(empty, 0);
        assert_eq!(e.frame.id, Id::Sleep);
        e.sync(here, 5000);
        assert_eq!(e.frame.id, Id::NightWork);
        assert!(
            Id::NightWork
                .pose(usize::from(e.frame.index))
                .curl
                .is_some()
        );
        let mut typing = [false; 2];
        let mut yawned = false;
        while e.due < 125_000 {
            let now = e.due;
            e.advance(here, now, 3);
            assert_eq!(e.frame.id, Id::NightWork);
            let p = e.frame.id.pose(usize::from(e.frame.index));
            yawned |= p.mouth > 0;
            if now > 9000 {
                assert_eq!(p.prop, Prop::Laptop);
                if p.typing != 0 {
                    assert_eq!(p.eyes, Eyes::Half);
                    typing[usize::from(p.typing > 0)] = true;
                }
            }
            assert!(e.due > now);
        }
        assert!(yawned && typing == [true, true]);
        e.sync(empty, 126_000);
        assert_eq!(e.frame.id, Id::Sleep);
        e.sync(here, 127_000);
        e.sync(
            Context {
                meeting: true,
                ..here
            },
            127_001,
        );
        assert_eq!(e.frame.id, Id::Meeting);
        e.sync(here, 128_000);
        assert_eq!(e.frame, Id::NightWork.rest());
        e.sync(
            Context {
                guard: true,
                ..here
            },
            129_000,
        );
        assert_eq!(e.frame.id, Id::Guard);
        e.sync(Context { hour: 6, ..here }, 130_000);
        assert_eq!(e.frame.id, Id::Work);
    }
}

fn night_guard() -> Context {
    Context {
        guard: true,
        hour: 21,
        ..office()
    }
}

#[test]
fn patrol_ratio_is_measured_in_visible_time_across_thirty_nights() {
    let mut random = 17_u32;
    let mut durations = std::collections::BTreeSet::new();
    let mut naps = 0;
    let mut total = 0;
    let mut wake_frames = std::collections::BTreeSet::new();
    for _ in 0..30 {
        let mut engine = Engine::new(night_guard(), 0);
        let mut nap_ms = 0;
        let mut last_wake = 0;
        let mut start = None;
        let mut now = 0;
        let end = 9 * 3_600_000;
        while now < end {
            let c = Context {
                hour: ((21 + now / 3_600_000) % 24) as u8,
                ..night_guard()
            };
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            engine.advance(c, now, random);
            assert_eq!(engine.frame.id, Id::Guard);
            let next = (engine.due + u64::from(random % 35)).min(end);
            assert!(next > now);
            if engine.patrol_move == esp_cat::pet::GUARD_NAP {
                if start.is_none() {
                    assert!((300_000..=670_000).contains(&(now - last_wake)));
                }
                nap_ms += next - now;
                start.get_or_insert(now);
            } else if let Some(at) = start.take() {
                let elapsed = now - at;
                assert!((75_000..=168_000).contains(&elapsed));
                last_wake = now;
                wake_frames.insert(engine.frame.index);
                durations.insert(elapsed / 1000);
                naps += 1;
            }
            now = next;
        }
        assert!((195..=201).contains(&(nap_ms * 1000 / end)), "{nap_ms} ms");
        total += nap_ms;
    }
    assert_eq!(wake_frames.into_iter().collect::<Vec<_>>(), [10, 14]);
    assert!(durations.len() >= 85);
    assert!((198..=201).contains(&(total * 1000 / (30 * 9 * 3_600_000))));
    println!(
        "30 nights, {naps} naps, {total} ms asleep of {} ms",
        30 * 9 * 3_600_000
    );
}

#[test]
fn guard_naps_are_interruptible_and_never_run_by_day() {
    let c = night_guard();
    let mut e = Engine::new(c, 0);
    while e.frame.index != 12 {
        assert!(e.due < 315_000);
        e.advance(c, e.due, 0);
    }
    let now = e.due - 1;
    e.alert_guard(now);
    assert_eq!(e.frame.index, 14);
    for hour in [6, 12, 20] {
        let day = Context { hour, ..c };
        for _ in 0..1000 {
            e.advance(day, e.due, 1);
            assert!(e.frame.index < 10 || e.frame.index == 15);
        }
    }
    for (interrupt, expected) in [
        (Context { meeting: true, ..c }, Id::Meeting),
        (Context { online: false, ..c }, Id::Disconnected),
        (
            Context {
                guard: false,
                signals: Context::PRESENT,
                ..c
            },
            Id::NightWork,
        ),
    ] {
        let mut e = Engine::new(c, 0);
        while e.frame.index != 12 {
            assert!(e.due < 315_000);
            e.advance(c, e.due, 0);
        }
        e.sync(interrupt, e.due - 1);
        assert_eq!(e.frame.id, expected);
    }
}
