use esp_cat::{
    animation::Composition,
    pet::{Context, Engine, Gesture, Id},
    screen::{DirtyColumns, FRAME_BYTES, LivePet, ViewState},
    state::{self, Weather},
};
use std::{hint::black_box, time::Instant};

fn setup() -> (ViewState, Composition) {
    let path = "POST /21/off/42/151923122026/below_horizon/34/7/disabled/231210301055/69/n/@1SZ/1798095000/0=clock:1519,1=calendar:WXR5_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:- HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let d = state::parse(path, "k").unwrap().0;
    let mut engine = Engine::new(d.context(), 0);
    engine.advance(d.context(), 20000, 8);
    let mut c = engine.display_composition(20000).unwrap();
    let scene = c.idle_scene.as_mut().unwrap();
    scene.beat = Id::ReactCurious;
    scene.stage = 0;
    (ViewState::dashboard(d, false, Id::ReactCurious.rest()), c)
}

#[test]
fn local_pose_invalidation_matches_fresh_sprite() {
    let (mut v, mut c) = setup();
    let mut pet = LivePet::EMPTY;
    let mut expected = vec![0; FRAME_BYTES / 2];
    let mut actual = expected.clone();
    for step in 0..15 {
        match step {
            0 => {}
            1 => v.data.date = *b"23.06.2026",
            2 => v.data.signals |= Context::FROST,
            3 => v.data.room.as_mut().unwrap().weather = Weather::Rain,
            4 => v.frame.index = 2,
            5 => v.day = true,
            6 => {
                c.idle_scene = None;
                c.gesture = Some(Gesture::Head);
            }
            7 => c.gesture = Some(Gesture::Belly),
            8 => v.data.date = *b"19.12.2026",
            9 => v.data.holiday_mode = !v.data.holiday_mode,
            10 => v.data.room.as_mut().unwrap().warning = 2,
            11 => v.data.room.as_mut().unwrap().warning = 0,
            12 => c.gesture = None,
            13 => c.gesture = Some(Gesture::Belly),
            _ => v.data.active = true,
        }
        let mut fresh = LivePet::EMPTY;
        for (p, pixels) in [(&mut pet, &mut actual), (&mut fresh, &mut expected)] {
            let mut dirty = DirtyColumns::all();
            p.prepare(&v, Some(&c), &mut dirty);
            p.update_room(&v, dirty, pixels, &mut [0; 320], true);
        }
        assert!(actual == expected, "step {step}");
        assert_eq!(pet.visible_gear(), fresh.visible_gear());
        let mut dirty = DirtyColumns::EMPTY;
        assert!(!pet.prepare(&v, Some(&c), &mut dirty));
        assert_eq!(dirty.columns(), 0);
    }
}

#[test]
fn repeated_local_pose_cost() {
    let (view, mut c) = setup();
    let mut pet = LivePet::EMPTY;
    assert!(pet.prepare(&view, Some(&c), &mut DirtyColumns::all()));
    for mask in [1, 0] {
        c.channel_mask = mask;
        let mut dirty = DirtyColumns::EMPTY;
        let start = Instant::now();
        for _ in 0..1000 {
            assert!(!pet.prepare(black_box(&view), Some(black_box(&c)), &mut dirty));
        }
        println!(
            "Idle pose channel_mask={mask} ns/prepare {}",
            start.elapsed().as_nanos() / 1000
        );
        assert_eq!(dirty.columns(), 0);
    }
}

#[test]
fn vacuum_moves_without_replacing_work_or_guard_and_clears_on_stop() {
    let (mut v, _) = setup();
    for id in [Id::Work, Id::Guard, Id::Sleep] {
        v.frame = id.rest();
        v.data.signals |= Context::VACUUM;
        let mut pet = LivePet::EMPTY;
        let mut actual = vec![0; FRAME_BYTES / 2];
        let mut expected = actual.clone();
        for tick in [0, 1, 15, 44, 49, 50, 51, 56, 64, 77, 95, 117, 128, 178, 200] {
            if tick == 200 {
                v.data.signals &= !Context::VACUUM;
            }
            let mut dirty = if tick == 0 {
                DirtyColumns::all()
            } else {
                DirtyColumns::EMPTY
            };
            pet.prepare_at(&v, None, &mut dirty, tick * 100);
            if tick == 1 {
                assert!((72..100).contains(&dirty.columns()));
            }
            pet.update_room(&v, dirty, &mut actual, &mut [0; 320], false);
            let mut fresh = LivePet::EMPTY;
            fresh.prepare_at(&v, None, &mut DirtyColumns::all(), tick * 100);
            fresh.update_room(&v, DirtyColumns::all(), &mut expected, &mut [0; 320], false);
            assert!(actual == expected, "{id:?} tick {tick}");
            assert_eq!(v.frame.id, id);
        }
    }
}

#[test]
fn bulletin_replaces_slide_and_restores_room() {
    let (mut v, _) = setup();
    let mut pet = LivePet::EMPTY;
    let mut pixels = vec![0; FRAME_BYTES];
    let mut baseline = Vec::new();
    for (i, wire) in [
        "E0,42,123,",
        "Y1,4261686e0a46c3a46872742077696564657220f09f98ba,",
        "E0,42,123,",
    ]
    .iter()
    .enumerate()
    {
        v.data.idle = Some(state::Idle::parse(wire).unwrap().0);
        let mut dirty = DirtyColumns::all();
        pet.prepare(&v, None, &mut dirty);
        pet.update_room(&v, dirty, &mut pixels, &mut [0; 320], false);
        if i == 0 {
            baseline.clone_from(&pixels);
        } else {
            assert_eq!(baseline == pixels, i == 2);
        }
    }
}
