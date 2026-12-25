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
fn thirty_days_of_interleaved_sensor_ticks_and_late_frames() {
    let mut engine = Engine::new(office(), 0);
    let mut now = 0;
    let mut scenes = 0;
    let mut seed = 17_u32;
    while now < 30 * 86400000_u64 {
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
        now = engine.due + u64::from(seed % 140);
    }
    assert!(scenes > 1000);
    println!("30 simulated days: {scenes} idle scenes");
}

#[test]
fn meeting_preempts_even_when_every_need_is_maxed() {
    for seed in 0..10_000 {
        let c = office();
        let mut engine = Engine::new(c, 0);
        engine.set_needs(Some([100; 5]));
        engine.advance(c, 20000, seed);
        let meeting = Context { meeting: true, ..c };
        engine.advance(meeting, 20001, seed);
        assert_eq!(engine.frame.id, Id::Meeting);
        assert!(!engine.touch(meeting, 20002));
        assert!(engine.display_composition(20002).is_none());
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
