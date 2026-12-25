use esp_cat::{
    pet::Id,
    screen::{DirtyColumns, FRAME_COLUMNS, FRAME_HEIGHT, LivePet, ViewState},
    state::{self, Idle, Theme},
};
use std::hint::black_box;
use std::time::Instant;

fn room(theme: Theme) -> ViewState {
    let path = "POST /21/off/42/151923122026/below_horizon/34/7/disabled/231210301055/69/q2-12732-24/@1SZ/1798095000/0=clock:1519,1=calendar:WXR5_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:- HTTP/1.1\r\nX-Panel-Key: k\r\n";
    let mut d = state::parse(path, "k").unwrap().0;
    d.room.as_mut().unwrap().theme = theme;
    let v = ViewState::dashboard(d, false, Id::Work.rest());
    assert_eq!(v.displayed_room().unwrap().theme, theme);
    v
}

fn full(v: &ViewState) -> Vec<u16> {
    let mut pixels = vec![0; FRAME_HEIGHT * FRAME_COLUMNS];
    LivePet::EMPTY.update_room(
        v,
        DirtyColumns::all(),
        &mut pixels,
        &mut [0; FRAME_HEIGHT],
        true,
    );
    pixels
}

fn verify(a: &ViewState, b: &ViewState) {
    let before = full(a);
    let after = full(b);
    for (prev, next, old, target) in [(a, b, &before, &after), (b, a, &after, &before)] {
        let dirty = DirtyColumns::between_refs(prev, next);
        let mut pixels = old.clone();
        let sent =
            LivePet::EMPTY.update_room(next, dirty, &mut pixels, &mut [0; FRAME_HEIGHT], false);
        for (x, (left, right)) in old
            .chunks_exact(FRAME_HEIGHT)
            .zip(target.chunks_exact(FRAME_HEIGHT))
            .enumerate()
        {
            assert_eq!(
                sent.is_dirty(x),
                left != right,
                "{:?} {:?} → {:?} {:?} → {:?} x={x}",
                next.displayed_room(),
                prev.frame,
                next.frame,
                prev.data.idle,
                next.data.idle
            );
        }
        assert!(pixels == *target);
    }
}

#[test]
fn pose_and_footprint_changes_restore_background_in_both_directions() {
    for theme in [
        Theme::City,
        Theme::Mountains,
        Theme::Office,
        Theme::Retreat,
        Theme::Sign,
    ] {
        let base = room(theme);
        for id in [
            Id::Sleep,
            Id::Gain,
            Id::Loss,
            Id::ReactWave,
            Id::Visitor,
            Id::Doorbell,
        ] {
            let mut b = base;
            b.frame = id.rest();
            b.frame.index = id.spec().frames - 1;
            verify(&base, &b);
            let mut c = b;
            c.frame.index = 0;
            verify(&b, &c);
            c.data.advance_seconds(1);
            c.data.climate[0] = *b"  22,8";
            verify(&base, &c);
        }
    }
}

fn reading(v: ViewState, text: &str) -> ViewState {
    let mut next = v;
    next.data.idle = Some(Idle::parse(text).unwrap().0);
    next
}

#[test]
fn widget_value_changes_cover_width_color_and_fill_in_both_directions() {
    for theme in [Theme::City, Theme::Mountains] {
        let base = room(theme);
        for (from, to) in [
            ("E1,9.7,1010_229,", "E1,9.7,1010_239,"),
            ("E1,19.9,99_100,", "E2,20.0,100_99,"),
            ("E4,49.9,1_0,", "E5,50.0,1_0,"),
            ("E9,100.0,12345_10000,", "E0,0.0,0_0,"),
            ("U2,11:59,19_99,", "U3,12:00,20_100,"),
            ("F2,99,10_12:00,", "F2,100,9_12:01,"),
            ("R4,98,156_9,", "R9,100,15_3,"),
            ("R9,900,100_1,", "R9,900,0_0,"),
        ] {
            verify(&reading(base, from), &reading(base, to));
        }
    }
}

#[test]
fn buffered_region_cost() {
    let work = room(Theme::City);
    let watts = reading(work, "E1,9.7,1010_229,");
    for (label, a, b) in [
        (
            "sleep",
            work,
            ViewState {
                frame: Id::Sleep.rest(),
                ..work
            },
        ),
        (
            "gain",
            work,
            ViewState {
                frame: Id::Gain.rest(),
                ..work
            },
        ),
        ("solar", watts, reading(work, "E1,9.7,1010_239,")),
    ] {
        let mut pixels = full(&a);
        let mut samples = [0; 5];
        for sample in &mut samples {
            let start = Instant::now();
            for (prev, next) in [(&a, &b), (&b, &a)] {
                let dirty = DirtyColumns::between_refs(black_box(prev), black_box(next));
                black_box(LivePet::EMPTY.update_room(
                    next,
                    dirty,
                    &mut pixels,
                    &mut [0; FRAME_HEIGHT],
                    true,
                ));
            }
            *sample = start.elapsed().as_micros() / 2;
        }
        assert!(pixels == full(&a));
        samples.sort_unstable();
        println!("{label} median round-trip cost per frame {} us", samples[2]);
    }
}
