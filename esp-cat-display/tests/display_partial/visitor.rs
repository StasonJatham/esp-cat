use super::*;
use esp_cat::pet::art::Eyes;
use screen::{DOOR_HEIGHT, DOOR_WIDTH, DoorFrame};

static FEED: DoorFrame = [0xff; core::mem::size_of::<DoorFrame>()];

#[test]
fn visitor_looks_right_and_restores_the_original_widgets() {
    for day in [false, true] {
        let normal = ViewState::dashboard(base_data(), day, work());
        let mut live = normal;
        assert!(live.visitor(Some(&FEED)).is_some());
        assert_eq!(live.frame.id, Id::Visitor);
        for i in 0..Id::Visitor.spec().frames {
            let pose = Id::Visitor.pose(i.into());
            assert_eq!(pose.eyes, Eyes::Suspicious);
            assert!(pose.gaze > 0 && pose.head_dx > 0);
        }
        for (prev, next) in [(&normal, &live), (&live, &live), (&live, &normal)] {
            let dirty = DirtyColumns::dashboard(prev, next, false);
            assert!((228..468).all(|x| dirty.is_dirty(x)));
            assert_eq!(
                DirtyColumns::dashboard(prev, next, true),
                DirtyColumns::all()
            );
        }
        let mut restored = normal;
        assert!(restored.visitor(None).is_none());
        assert!(restored == normal);
    }
}

#[test]
fn visitor_never_overrides_meeting_or_offline() {
    let mut active = base_data();
    active.active = true;
    for (data, frame) in [
        (active, work()),
        (base_data(), Id::Meeting.rest()),
        (Data::OFF, work()),
    ] {
        let normal = ViewState::dashboard(data, true, frame);
        let mut live = normal;
        assert!(live.visitor(Some(&FEED)).is_none());
        assert!(!live.watch_door());
        assert!(normal == live);
    }
}

#[test]
fn visitor_pixels_are_native_resolution_upright_and_confined_to_right_card() {
    let mut feed = FEED;
    let plane = DOOR_WIDTH * DOOR_HEIGHT;
    feed[plane..].fill(128);
    feed[40] = 16;
    feed[DOOR_WIDTH + 40] = 126;
    feed[plane - DOOR_WIDTH + 40] = 16;
    feed[plane + 11] = 90;
    feed[plane + plane / 16 + 11] = 240;
    feed[44] = 81;
    let mut cache = [0; 12];
    for x in 0..screen::FRAME_COLUMNS {
        let mut column = [0; 320];
        screen::door_column(&feed, x, &mut column, &mut cache);
        if !(228..468).contains(&x) {
            assert_eq!(column, [0; 320]);
            continue;
        }
        assert_eq!(cache, [usize::MAX; 12]);
        assert_eq!(column[..60], [0; 60]);
        assert_eq!(column[276..], [0; 44]);
        assert_eq!(column[160], u16::MAX);
        if x == 268 {
            assert_eq!(column[275], 0);
            assert_eq!(column[274], 0x8410u16.to_be());
            assert_eq!(column[60], 0);
        }
        if x == 272 {
            assert_eq!(column[275], 0xf800u16.to_be());
        }
    }
}

#[test]
fn property_watch_keeps_the_right_widget() {
    let mut view = ViewState::dashboard(base_data(), true, work());
    let previous = view.widgets.slots[4];
    assert!(view.watch_door());
    assert_eq!(view.frame.id, Id::Visitor);
    assert!(view.widgets.slots[4] == previous);
}

#[test]
fn scaled_video_has_no_out_of_bounds_pixels() {
    use esp_cat::state::visitor::Format;
    for format in [
        Format::Compact,
        Format::Replay,
        Format::DeltaLive,
        Format::DeltaReplay,
    ] {
        let mut frame = FEED;
        let (w, h) = format.dimensions();
        frame[w * h..format.bytes()].fill(128);
        for x in 0..480 {
            let mut column = [0; 320];
            screen::video_column(&frame, format, x, &mut column, &mut [0; 12]);
            assert_eq!(column[160] != 0, (228..468).contains(&x));
            assert_eq!(column[0], 0);
            assert_eq!(column[319], 0);
            if !(228..468).contains(&x) {
                assert_eq!(column, [0; 320]);
            }
            assert_eq!(&column[..60], &[0; 60]);
            assert_eq!(&column[276..], &[0; 44]);
        }
    }
}

#[test]
fn lossless_packets_are_exact_and_bounded() {
    use esp_cat::state::visitor::inflate_block;
    let mut packet = [
        120, 156, 99, 96, 100, 98, 102, 97, 101, 99, 231, 224, 228, 226, 230, 225, 229, 227, 7, 0,
        2, 184, 0, 121,
    ];
    let mut frame = [0; 16];
    assert!(inflate_block(&packet, &mut frame));
    assert_eq!(frame, core::array::from_fn(|i| i as u8));
    assert!(!inflate_block(&packet, &mut [0; 15]));
    assert!(!inflate_block(&packet, &mut [0; 17]));
    assert!(!inflate_block(&packet[1..], &mut frame));
    packet[8] ^= 1;
    assert!(!inflate_block(&packet, &mut frame));
}
