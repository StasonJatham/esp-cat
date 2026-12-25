use esp_cat::logbuf;
use esp_cat::pet::art::*;
use esp_cat::pet::reaction::{
    ACTION_TOKENS, EMOTION_TOKENS, EXPRESSIONS, LOOK_PRESETS, expression,
};
use esp_cat::pet::{ALL, Context, Emotion, Engine, Feelings, Frame, Id, Mode, Reaction};
use esp_cat::screen;
use esp_cat::state::{self, Data, Mood};

#[path = "../build/duration.rs"]
mod duration;
#[path = "../build/json.rs"]
mod json;

fn data(stamp: &str, mood: &str, active: bool) -> Data {
    let mode = if active { "on" } else { "off" };
    let req = format!(
        "POST /21.77/{mode}/42.61/{stamp}/below_horizon/34.3/7.8/disabled/-/69/{mood} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    state::parse(&req, "k").unwrap().0
}

#[test]
fn every_sprite_matches_the_cached_strip() {
    let d = data("140023122026", "n", false);
    for day in [false, true] {
        for &id in ALL {
            for i in 0..id.spec().frames {
                let frame = Frame { id, index: i };
                let mut keys = [[usize::MAX; 12]; 6];
                let mut strip = [[0u16; 320]; 6];
                for x in 0..480 {
                    let mut expected = [0xffff; 320];
                    screen::column(&d, day, x, &mut expected, &mut [usize::MAX; 12], frame);
                    screen::column(&d, day, x, &mut strip[x % 6], &mut keys[x % 6], frame);
                    assert_eq!(
                        strip[x % 6],
                        expected,
                        "column {x}, clip {id:?}, frame {i}, day {day}"
                    );
                }
            }
        }
    }
}

#[test]
fn sprites_stay_inside_the_cat_area() {
    let d = data("140023122026", "n", false);
    let rest = Frame {
        id: Id::Work,
        index: 0,
    };
    for day in [false, true] {
        for x in [0, 10, 20, 31, 272, 350, 479] {
            let mut outside = [0u16; 320];
            screen::column(&d, day, x, &mut outside, &mut [usize::MAX; 12], rest);
            for &id in ALL {
                for i in 0..id.spec().frames {
                    let frame = Frame { id, index: i };
                    let mut col = [0u16; 320];
                    screen::column(&d, day, x, &mut col, &mut [usize::MAX; 12], frame);
                    if id.is_visitor() && x == 31 {
                        assert_eq!(col[..56], outside[..56]);
                        assert_eq!(col[280..], outside[280..]);
                    } else {
                        assert_eq!(col, outside, "x {x}, clip {id:?}, frame {i}, day {day}");
                    }
                }
            }
        }
    }
}

#[test]
fn active_meeting_uses_the_tinted_panel() {
    let d = data("140023122026", "n", true);
    for day in [false, true] {
        let mut keys = [[usize::MAX; 12]; 6];
        let mut strip = [[0u16; 320]; 6];
        for x in 0..480 {
            let mut expected = [0u16; 320];
            let frame = Frame {
                id: Id::Meeting,
                index: 2,
            };
            screen::column(&d, day, x, &mut expected, &mut [usize::MAX; 12], frame);
            screen::column(&d, day, x, &mut strip[x % 6], &mut keys[x % 6], frame);
            assert_eq!(strip[x % 6], expected);
        }
    }
}

fn ctx(hour: u8) -> Context {
    Context {
        online: true,
        hour,
        minute: 0,
        ..Context::default()
    }
}

#[test]
fn meeting_interrupts_every_guard_pose_and_blocks_other_scenes() {
    let mut room = ctx(12);
    room.guard = true;
    let mut engine = Engine::new(room, 0);
    assert_eq!(engine.frame.id, Id::Guard);
    let mut meeting = room;
    meeting.meeting = true;
    meeting.door = true;
    let mut data = Data {
        online: true,
        active: true,
        holiday_mode: true,
        ..Data::OFF
    };
    data.accessories = [1, 1, 1];
    for &id in ALL {
        let mut panel = screen::ViewState::dashboard(data, true, id.rest());
        assert_eq!(panel.frame.id, Id::Meeting);
        assert!(!panel.watch_door());
    }
    engine.sync(meeting, 1);
    for seed in 0..500 {
        let now = engine.due;
        assert!(!engine.touch(meeting, now));
        engine.advance(meeting, now, seed);
        assert_eq!(engine.frame.id, Id::Meeting);
        assert_eq!(engine.accessories(now), [0; 3]);
    }
    engine.sync(room, engine.due);
    assert_eq!(engine.frame.id, Id::Guard);
}

#[test]
fn pet_schedules_gestures_and_priorities() {
    let now = 1_000;
    let mut engine = Engine::new(ctx(10), now);
    assert_eq!(engine.frame.id, Id::Work);
    assert_eq!(engine.frame.index, 0);

    assert!(engine.touch(ctx(10), now + 10));
    assert_eq!(engine.frame.id, Id::Petting);
    assert!(!engine.touch(ctx(10), now + 20));

    let mut t = now + 10;
    let mut returned = false;
    for _ in 0..20 {
        t = engine.due;
        engine.advance(ctx(10), t, 7);
        if engine.frame.id == Id::Work && engine.frame.index == 0 {
            returned = true;
            break;
        }
    }
    assert!(returned);

    let mut meeting = ctx(10);
    meeting.meeting = true;
    engine.sync(meeting, t);
    assert_eq!(engine.frame.id, Id::Meeting);
    for _ in 0..50 {
        t = engine.due;
        engine.advance(meeting, t, 3);
        assert_eq!(engine.frame.id, Id::Meeting);
        assert!(engine.frame.index < Id::Meeting.spec().frames);
    }

    for (name, id) in [("door", Id::Door), ("guard", Id::Guard), ("cold", Id::Cold)] {
        let mut c = ctx(10);
        match id {
            Id::Door => c.door = true,
            Id::Guard => c.guard = true,
            Id::Cold => c.cold = true,
            _ => unreachable!(),
        }
        engine.sync(c, t);
        assert_eq!(engine.frame.id, id, "{name}");
    }

    let mut morning = ctx(8);
    morning.minute = 30;
    engine.sync(morning, t);
    assert_eq!(engine.frame.id, Id::Morning);

    let mut offline = ctx(10);
    offline.online = false;
    engine.sync(offline, t);
    assert_eq!(engine.frame.id, Id::Disconnected);
}

#[test]
fn data_maps_to_pet_context() {
    let d = data("080123122026", "n", false);
    let c = d.context();
    assert!(c.online);
    assert_eq!((c.hour, c.minute), (8, 1));
    assert!(!c.holiday('A'));
    assert!(!c.has(Context::PRESENT));
    assert!(data("080123122026", "n/i", false).context().at_desk());

    let door = Data {
        mood: Mood::Door,
        ..d
    };
    assert!(door.context().door);
    let gain = data("140023122026", "q3-12732-24", false);
    assert_eq!(
        gain.mood,
        Mood::Quote {
            symbol: 3,
            label: [0; 19],
            price: *b" 127,32",
            change: *b"+2,40%  "
        }
    );
    assert!(gain.context().gain);
    let active = data("140023122026", "n", true);
    assert!(active.context().meeting);
    assert!(!active.context().has(Context::PRESENT));
}

#[test]
fn lunch_runs_only_from_noon_until_half_past() {
    let mut engine = Engine::new(ctx(0), 0);
    for minute in 0..1440_u16 {
        let mut c = ctx((minute / 60) as u8);
        c.minute = (minute % 60) as u8;
        engine.sync(c, u64::from(minute) * 60_000);
        assert_eq!(
            engine.frame.id == Id::Lunch,
            (720..750).contains(&minute),
            "minute {minute}"
        );
    }
}

#[test]
fn feelings_follow_time_and_touch() {
    let mut noon = ctx(12);
    noon.minute = 30;
    assert_eq!(Engine::new(noon, 0).feelings.hungry, 70);
    assert_eq!(Engine::new(ctx(22), 0).feelings.tired, 100);
    assert_eq!(Engine::new(ctx(9), 0).feelings.tired, 0);

    let mut engine = Engine::new(ctx(10), 0);
    assert!(engine.touch(ctx(10), 10));
    assert_eq!(engine.feelings.happy, 35);
}

#[test]
fn feelings_clamp_invalid_minutes() {
    let mut bad = ctx(13);
    bad.minute = 99;
    let engine = Engine::new(bad, 0);
    assert_eq!(engine.feelings.hungry, 0);
    assert_eq!(engine.feelings.tired, 0);
    for hour in [6, 8, 11, 12, 13, 17, 20, 255] {
        for minute in [0, 59, 99, 255] {
            let mut c = ctx(hour);
            c.minute = minute;
            let e = Engine::new(c, 0);
            assert!(e.feelings.hungry <= 100, "hour {hour} minute {minute}");
            assert!(e.feelings.tired <= 100, "hour {hour} minute {minute}");
        }
    }
}

#[test]
fn parcel_event_overrides_work_and_respects_cooldown() {
    let mut c = ctx(10);
    c.signals |= Context::PARCEL;
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.frame.id, Id::Work);
    engine.sync(c, 0);
    assert_eq!(engine.frame.id, Id::Box);
    assert!(Id::Box.spec().priority > Id::Work.spec().priority);

    let mut t = 0;
    for _ in 0..20 {
        t = engine.due;
        engine.advance(c, t, 0);
        if engine.frame.id == Id::Work && engine.frame.index == 0 {
            break;
        }
    }
    assert_eq!(engine.frame.id, Id::Work);
    assert!(t < 900_000);

    engine.sync(c, 899_999);
    assert_eq!(engine.frame.id, Id::Work);
    engine.sync(c, 900_000);
    assert_eq!(engine.frame.id, Id::Box);
}

#[test]
fn bonus_clips_are_weighted_and_gain_cools_down() {
    let mut c = ctx(10);
    c.signals |= Context::RAIN | Context::HOT;
    c.gain = true;
    let mut seen = Vec::new();
    for random in 0..300u32 {
        let mut engine = Engine::new(c, 0);
        engine.advance(c, 20_000, random);
        assert_ne!(engine.frame.id, Id::Work, "random {random}");
        if !seen.contains(&engine.frame.id) {
            seen.push(engine.frame.id);
        }
    }
    for id in [Id::Rain, Id::Heat, Id::Gain, Id::Hearts, Id::Chase] {
        assert!(seen.contains(&id), "missing {id:?} in {seen:?}");
    }

    let random = 27u32;
    let mut engine = Engine::new(c, 0);
    engine.set_bonus_seconds(1);
    engine.advance(c, 20_000, random);
    assert_eq!(engine.frame.id, Id::Gain);

    for _ in 0..20 {
        let due = engine.due;
        engine.advance(c, due, random);
        if engine.frame.id == Id::Work && engine.frame.index == 0 {
            break;
        }
    }
    assert_eq!(engine.frame.id, Id::Work);

    let mut only_gain = ctx(10);
    only_gain.gain = true;
    engine.advance(only_gain, 70_000, random);
    assert_ne!(engine.frame.id, Id::Gain);
    for _ in 0..20 {
        let due = engine.due;
        engine.advance(only_gain, due, random);
        if engine.frame.id == Id::Work && engine.frame.index == 0 {
            break;
        }
    }
    assert_eq!(engine.frame.id, Id::Work);
    engine.advance(only_gain, 102_027, random);
    assert_eq!(engine.frame.id, Id::Gain);
}

#[test]
fn long_work_reminds_to_take_a_break() {
    let mut desk = ctx(10);
    desk.signals |= Context::PRESENT;
    let mut engine = Engine::new(desk, 0);
    engine.sync(desk, 91 * 60_000);
    assert_eq!(engine.frame.id, Id::Break);
    assert_eq!(engine.feelings.work_minutes, 0);
}

#[test]
fn heat_is_supplied_by_ha_independently_of_display_temperature() {
    let req = "POST /27.0/off/42/140023122026/above_horizon/34.3/7.8/disabled/-/69/n/rpk HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let d = state::parse(req, "k").unwrap().0;
    let c = d.context();
    assert!(c.has(Context::RAIN));
    assert!(c.has(Context::PARCEL));
    assert!(!c.has(Context::HOT));
    let hot = state::parse(&req.replace("/rpk ", "/rpkh "), "k")
        .unwrap()
        .0;
    assert!(hot.context().has(Context::HOT));
    assert!(c.has(Context::COFFEE));
}

#[test]
fn gain_quote_bubble_overlays_price_and_percentage() {
    let d = data("140023122026", "q3-12732-24", false);
    assert!(d.context().gain);
    for day in [false, true] {
        for f in 0..Id::Gain.spec().frames {
            let frame = Frame {
                id: Id::Gain,
                index: f,
            };
            let mut keys = [[usize::MAX; 12]; 6];
            let mut strip = [[0u16; 320]; 6];
            for x in 0..480 {
                let mut expected = [0xffff; 320];
                screen::column(&d, day, x, &mut expected, &mut [usize::MAX; 12], frame);
                screen::column(&d, day, x, &mut strip[x % 6], &mut keys[x % 6], frame);
                assert_eq!(strip[x % 6], expected, "x {x}, day {day}, frame {f}");
            }
        }
    }
    let low = data("140023122026", "q0-1000-5", false);
    let mut a = [0u16; 320];
    let mut b = [0u16; 320];
    let frame = Frame {
        id: Id::Gain,
        index: 0,
    };
    screen::column(&d, true, 150, &mut a, &mut [usize::MAX; 12], frame);
    screen::column(&low, true, 150, &mut b, &mut [usize::MAX; 12], frame);
    assert_ne!(a, b);
}

#[test]
fn clip_catalogue_steps_stay_in_bounds() {
    for &id in ALL {
        let spec = id.spec();
        assert!(!id.name().is_empty());
        assert!(spec.frames > 0);
        let valid = |&(frame, ms): &(u8, u16)| frame < spec.frames && ms > 0;
        assert!(
            spec.enter.iter().all(valid),
            "{id:?} entry {:?}",
            spec.enter
        );
        for feelings in [
            Feelings::default(),
            Feelings {
                hungry: 100,
                ..Feelings::default()
            },
            Feelings {
                curious: 100,
                ..Feelings::default()
            },
        ] {
            for seed in (0..600).chain([u32::MAX]) {
                let steps = (spec.play)(seed, feelings);
                assert!(
                    !steps.is_empty() && steps.iter().all(valid),
                    "{id:?} seed={seed} {feelings:?} steps={steps:?}"
                );
            }
        }
    }
    assert_eq!(Context::signal_from_char('r'), Some(Context::RAIN));
    assert_eq!(Context::signal_from_char('p'), Some(Context::PARCEL));
    assert_eq!(Context::signal_from_char('h'), Some(Context::HOT));
    assert_eq!(Context::signal_from_char('k'), Some(Context::COFFEE));
    assert_eq!(Context::signal_from_char('x'), None);
}

#[test]
fn logging_ring_formats_otlp_json() {
    logbuf::clear();
    logbuf::set_test_now(1_000);
    logbuf::set_wall_ms(Some(1_700_000_000_000));
    esp_cat::info!("hello \"world\"");
    logbuf::set_test_now(1_500);
    esp_cat::debug!("debug line");
    esp_cat::warn!("warn line");
    assert_eq!(logbuf::count(), 3);
    let entry = logbuf::entry_at(0).unwrap();
    assert_eq!(entry.level, logbuf::Level::Info);
    assert_eq!(entry.message(), "hello \"world\"");
    assert_eq!(entry.wall_ms, 1_700_000_000_000);
    assert_eq!(logbuf::entry_at(2).unwrap().wall_ms, 1_700_000_000_500);
    let mut out = String::new();
    logbuf::write_record(&entry, &mut out).unwrap();
    assert!(out.contains("\"severityText\":\"INFO\""));
    assert!(out.contains("\"severityNumber\":9"));
    assert!(out.contains("hello \\\"world\\\""));
    assert!(out.contains("\"uptime_ms\""));
    assert!(!logbuf::passes(logbuf::Level::Debug, logbuf::Level::Info));
    assert!(logbuf::passes(logbuf::Level::Debug, logbuf::Level::Debug));
    assert!(logbuf::passes(logbuf::Level::Info, logbuf::Level::Info));
    assert!(!logbuf::passes(logbuf::Level::Info, logbuf::Level::Warn));
    for i in 0..40 {
        esp_cat::debug!("fill {i}");
    }
    assert_eq!(logbuf::count(), logbuf::CAPACITY);
    assert_eq!(logbuf::entry_at(0).unwrap().message(), "fill 8");
}

#[test]
fn wall_clock_parses_ha_minute() {
    let d = data("140023122026", "n", false);
    let ms = d.wall_ms().unwrap();
    let next = data("140123122026", "n", false).wall_ms().unwrap();
    assert_eq!(next - ms, 60_000);
    assert_eq!(Data::OFF.wall_ms(), None);
}

#[test]
fn coffee_signal_selects_mug_clip() {
    let mut c = ctx(7);
    c.signals |= Context::COFFEE;
    assert_eq!(Engine::new(c, 0).frame.id, Id::Coffee);
    let no_coffee = ctx(7);
    let mut engine = Engine::new(c, 0);
    engine.sync(no_coffee, 100);
    assert_eq!(engine.frame.id, Id::Work);
    assert_eq!(engine.feelings.tired, 0);
    engine.sync(ctx(9), 200);
    assert_eq!(engine.frame.id, Id::Work);
    engine.sync(ctx(7), 300);
    assert_eq!(engine.frame.id, Id::Morning);
    assert_eq!(engine.frame.index, 0);
}

#[test]
fn ha_plugin_payload_contract() {
    let active = "POST /21.8/on/42.5/122024062026/above_horizon/34.3/7.8/disabled/s125/13/n/rpkh/1798095000 HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let (d, keep) = state::parse(active, "k").unwrap();
    assert!(!keep);
    assert!(d.active);
    assert_eq!(d.status, 4);
    assert_eq!(&d.range[..8], b"00:02:05");
    assert_eq!(&d.total, b"00:13");
    assert_eq!(
        d.signals,
        Context::RAIN | Context::PARCEL | Context::COFFEE | Context::HOT
    );
    assert_eq!(d.epoch_ms, 1_798_095_000_000);
    assert_eq!(&d.date, b"24.06.2026");
    assert_eq!(&d.clock, b"12:20");
    assert!(d.context().has(Context::COFFEE));

    let inactive = "POST /21.8/off/42.5/122024062026/above_horizon/34.3/7.8/disabled/241208590951/13/n HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let (d, _) = state::parse(inactive, "k").unwrap();
    assert!(!d.active);
    assert_eq!(d.status, 4);
    assert_eq!(&d.range, b"08:59/09:51");
    assert_eq!(&d.last_date, b"24.12.");
    assert_eq!(&d.total, b"00:13");
    assert_eq!(d.signals, 0);
    assert_eq!(d.epoch_ms, 0);

    let empty_optional = inactive.replace("/13/n HTTP", "/13/n/ HTTP");
    assert!(state::parse(&empty_optional, "k").is_some());
}

fn react(tokens: &str) -> Option<Reaction> {
    let req = format!("POST /react/{tokens} HTTP/1.1\r\nX-Panel-Key: k\r\n");
    state::parse_react(&req, "k")
}

const DEFAULT_LOOK: &str = "none/none/none/orange/normal/classic";

fn sprite_pixels(d: &Data, id: Id, index: u8) -> Vec<u16> {
    let frame = Frame { id, index };
    let mut out = Vec::new();
    for x in 32..272 {
        let mut col = [0u16; 320];
        screen::column(d, false, x, &mut col, &mut [usize::MAX; 12], frame);
        out.extend_from_slice(&col[56..280]);
    }
    out
}

fn nonempty(pixels: &[u16]) -> bool {
    let mut unique = std::collections::BTreeSet::new();
    for &p in pixels {
        unique.insert(p);
    }
    unique.len() > 3
}

#[test]
fn reaction_look_and_coffee_sprites_are_nonempty_and_distinct() {
    let d = data("140023122026", "n", false);
    let looks = [
        Id::LookCap,
        Id::LookBeanie,
        Id::LookCrown,
        Id::LookParty,
        Id::LookHeadset,
        Id::LookFish,
        Id::LookStraw,
        Id::ReactChristmas,
        Id::Coffee,
        Id::Espresso,
        Id::Latte,
    ];
    let mut seen: Vec<Vec<u16>> = Vec::new();
    for id in looks {
        for frame in 0..id.spec().frames {
            let pixels = sprite_pixels(&d, id, frame);
            assert!(nonempty(&pixels), "{id:?} frame {frame} empty");
        }
        let first = sprite_pixels(&d, id, 0);
        assert!(
            !seen.contains(&first),
            "{id:?} duplicates another look sprite"
        );
        seen.push(first);
    }
    assert_ne!(
        sprite_pixels(&d, Id::Coffee, 0),
        sprite_pixels(&d, Id::Espresso, 0)
    );
    assert_ne!(
        sprite_pixels(&d, Id::Espresso, 0),
        sprite_pixels(&d, Id::Latte, 0)
    );
}

#[test]
fn reaction_parse_canonical_tokens_and_invalid_tokens() {
    let emotions = [
        "neutral",
        "happy",
        "excited",
        "curious",
        "loved",
        "surprised",
        "sad",
        "sleepy",
        "hungry",
        "cold",
        "angry",
        "scared",
    ];
    let actions = [
        "auto", "idle", "wave", "dance", "eat", "drink", "jump", "sleep", "look", "purr", "shiver",
    ];
    for e in emotions {
        assert!(EMOTION_TOKENS.contains(&e), "missing emotion {e}");
        let r = react(&format!("{e}/auto/50/0/{DEFAULT_LOOK}")).unwrap();
        assert_eq!(r.emotion.as_str(), e);
        let id = r.clip();
        assert!(ALL.contains(&id), "{e} maps to unknown clip");
        assert_eq!(id.spec().mode, Mode::React);
        assert_eq!(Emotion::parse(e).unwrap(), r.emotion);
    }
    for a in actions {
        assert!(ACTION_TOKENS.contains(&a), "missing action {a}");
        let r = react(&format!("neutral/{a}/50/0/{DEFAULT_LOOK}")).unwrap();
        assert_eq!(r.action.as_str(), a);
        let id = r.clip();
        assert!(ALL.contains(&id), "{a} maps to unknown clip");
        assert_eq!(id.spec().mode, Mode::React);
    }
    let r = react("happy/wave/80/0/none/none/none/orange/normal/classic").unwrap();
    assert_eq!(r.emotion.as_str(), "happy");
    assert_eq!(r.action.as_str(), "wave");
    assert_eq!(r.intensity, 80);
    assert_eq!(r.duration_ms, 0);
    assert_eq!(r.clip(), Id::ReactWave);

    for p in [
        "nope/auto/50/0/none/none/none/orange/normal/classic",
        "happy/fly/50/0/none/none/none/orange/normal/classic",
        "happy/auto/abc/0/none/none/none/orange/normal/classic",
        "happy/auto/50/abc/none/none/none/orange/normal/classic",
        "happy/auto/50/-1/none/none/none/orange/normal/classic",
        "happy/auto/50/0/fedora/none/none/orange/normal/classic",
        "happy/auto/50/0/none/unknown_frame/none/orange/normal/classic",
        "happy/auto/50/0/none/none/pizza/orange/normal/classic",
        "happy/auto/50/0/none/none/none/pink/normal/classic",
        "happy/auto/50/0/none/none/none/orange/huge/classic",
        "happy/auto/50/0/none/none/none/orange/normal/stub",
        "happy/auto/50/0/none/none/none/orange/normal",
        "happy/auto/50/0/none/none/none/orange/normal/classic/extra",
        "happy/auto/50/0/None/none/none/orange/normal/classic",
    ] {
        assert!(react(p).is_none(), "accepted invalid {p}");
    }
    let req = "POST /react/happy/auto/50/0/none/none/none/orange/normal/classic HTTP/1.1\r\nX-Panel-Key: bad\r\n";
    assert!(state::parse_react(req, "k").is_none());
    let get = "GET /react/happy/auto/50/0/none/none/none/orange/normal/classic HTTP/1.1\r\nX-Panel-Key: k\r\n";
    assert!(state::parse_react(get, "k").is_none());

    assert_eq!(
        react(&format!("happy/auto/150/50/{DEFAULT_LOOK}"))
            .unwrap()
            .intensity,
        100
    );
    assert_eq!(
        react(&format!("happy/auto/999/50/{DEFAULT_LOOK}"))
            .unwrap()
            .intensity,
        100
    );
    assert_eq!(
        react(&format!("happy/auto/0/50/{DEFAULT_LOOK}"))
            .unwrap()
            .intensity,
        0
    );
    assert_eq!(
        react(&format!("happy/auto/50/0/{DEFAULT_LOOK}"))
            .unwrap()
            .duration_ms,
        0
    );
    assert_eq!(
        react(&format!("happy/auto/50/-/{DEFAULT_LOOK}"))
            .unwrap()
            .duration_ms,
        0
    );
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
}

#[path = "panel/accessories.rs"]
mod accessories;

#[test]
fn network_loss_animates_until_recovery_and_never_displaces_meetings() {
    let req = "POST /21/off/42/140024122026/above_horizon/34/7/disabled/-/69/n/!Zr/1798121063 HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let mut d = state::parse(req, "k").unwrap().0;
    assert!(d.online && d.internet_down && d.holiday_mode);
    let mut engine = Engine::new(ctx(10), 0);
    for mut lost in [d, Data::OFF] {
        let start = engine.due;
        engine.sync(lost.context(), start);
        let mut moved = false;
        for seed in 0..50 {
            engine.advance(lost.context(), engine.due, seed);
            assert_eq!(engine.frame.id, Id::Disconnected);
            moved |= engine.frame.index != 0;
        }
        assert!(moved);
        lost.active = true;
        engine.sync(lost.context(), engine.due);
        assert_eq!(engine.frame.id, Id::Meeting);
        d.internet_down = false;
        engine.sync(d.context(), engine.due);
        assert_eq!(engine.frame.id, Id::Work);
    }
}

#[test]
fn loss_is_a_sad_bonus_that_stops_on_recovery_and_never_interrupts_meetings() {
    let loss = data("140023122026", "l3-12732-24", false);
    assert!(matches!(loss.mood,Mood::Quote{symbol:3,change,..} if change==*b"-2,40%  "));
    let c = loss.context();
    assert!(c.loss && !c.gain);
    for invalid in ["l3-12732", "l3-12732-0", "l9-10-25", "l3-10--2"] {
        assert_eq!(data("140023122026", invalid, false).mood, Mood::Normal);
    }
    let mut picked = false;
    for seed in 0..300 {
        let mut engine = Engine::new(c, 0);
        engine.advance(c, 20000, seed);
        assert_ne!(engine.frame.id, Id::Gain);
        if engine.frame.id == Id::Loss {
            picked = true;
            engine.sync(ctx(14), 20001);
            assert_ne!(engine.frame.id, Id::Loss);
            break;
        }
    }
    assert!(picked);
    let meeting = Context { meeting: true, ..c };
    let mut engine = Engine::new(meeting, 0);
    engine.advance(meeting, 20000, 27);
    assert_eq!(engine.frame.id, Id::Meeting);
}

#[path = "panel/idle.rs"]
mod idle;

#[path = "panel/quotes.rs"]
mod quotes;
