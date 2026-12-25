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
        assert_eq!(
            DirtyColumns::dashboard(&live, &live, false, false).bytes(),
            0
        );
        assert_eq!(
            DirtyColumns::dashboard(&live, &live, false, true).bytes(),
            240 * 320 * 2
        );
        for i in 0..Id::Visitor.spec().frames {
            let pose = Id::Visitor.pose(i.into());
            assert_eq!(pose.eyes, Eyes::Suspicious);
            assert!(pose.gaze > 0 && pose.head_dx > 0);
        }
        for (prev, next) in [(&normal, &live), (&live, &live), (&live, &normal)] {
            let dirty = DirtyColumns::dashboard(prev, next, false, true);
            assert!((228..468).all(|x| dirty.is_dirty(x)));
            assert_eq!(
                DirtyColumns::dashboard(prev, next, true, true),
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

#[test]
fn yuv_blocks_match_scalar_conversion_for_every_pixel() {
    use esp_cat::state::visitor::Format;
    let feed: Vec<u8> = (0..FEED.len()).map(|i| (i * 37 + i / 13) as u8).collect();
    for format in [
        Format::Original,
        Format::Compact,
        Format::Replay,
        Format::DeltaLive,
        Format::DeltaReplay,
    ] {
        let (w, h) = format.dimensions();
        let height = 240 * h / w;
        let inset = (216 - height) / 2;
        for x in 0..240 {
            let mut column = [0x1234; 320];
            screen::video_column(
                &feed[..format.bytes()],
                format,
                x + 228,
                &mut column,
                &mut [0; 12],
            );
            let cut = match x.min(239 - x) {
                0 => 10,
                1 => 8,
                2 => 6,
                3..=4 => 4,
                5..=9 => 2,
                _ => 0,
            };
            for y in 0..216 {
                let expected = if y < cut || y >= 216 - cut {
                    0x1234
                } else if y < inset || y >= 216 - inset {
                    0
                } else {
                    let sx = x * w / 240;
                    let sy = (y - inset) * h / height;
                    let addr = w * h + sy / 4 * (w / 4) + sx / 4;
                    let c = 298 * (i32::from(feed[sy * w + sx]) - 16);
                    let u = i32::from(feed[addr]) - 128;
                    let v = i32::from(feed[addr + w * h / 16]) - 128;
                    let channel = |n: i32| ((n + 128) >> 8).clamp(0, 255) as u16;
                    ((channel(c + 409 * v) >> 3) << 11
                        | (channel(c - 100 * u - 208 * v) >> 2) << 5
                        | channel(c + 516 * u) >> 3)
                        .to_be()
                };
                assert_eq!(column[275 - y], expected, "{format:?} {x} {y}");
            }
        }
    }
}

#[test]
fn doorbell_survives_video_but_not_meetings() {
    for day in [true, false] {
        let mut view = ViewState::dashboard(base_data(), day, Id::Doorbell.rest());
        for index in 0..Id::Doorbell.spec().frames {
            view.frame.index = index;
            assert!(view.visitor(Some(&FEED)).is_some());
            assert_eq!(view.frame.id, Id::Doorbell);
            assert_eq!(view.frame.index, index);
        }
        let mut meeting = base_data();
        meeting.active = true;
        let mut panel = ViewState::dashboard(meeting, day, view.frame);
        assert!(panel.visitor(Some(&FEED)).is_none());
        assert_eq!(panel.frame.id, Id::Meeting);
    }
}

#[test]
fn silent_ring_changes_only_the_meeting_clock_margin() {
    for day in [true, false] {
        let mut data = base_data();
        data.active = true;
        let normal = ViewState::dashboard(data, day, work());
        let mut ringing = normal;
        ringing.quiet_bell = screen::Bell::Still;
        for (a, b) in [(&normal, &ringing), (&ringing, &normal)] {
            let dirty = DirtyColumns::dashboard(a, b, false, false);
            assert_eq!(dirty.bytes(), 12 * 320 * 2);
            assert_eq!(b.frame.id, Id::Meeting);
        }
        let mut count = 0;
        for x in 0..480 {
            let mut col = [0; 320];
            ringing.quiet_bell.column(day, x, &mut col, &mut [0; 12]);
            for (y, p) in col.into_iter().enumerate() {
                if p != 0 {
                    assert!(x < 12 && (14..27).contains(&(319 - y)));
                    count += 1;
                }
            }
        }
        assert!(count > 60);
    }
}

#[test]
fn silent_bell_swings_rests_and_expires() {
    use screen::Bell;
    assert_eq!(Bell::at(30_000), (Bell::Left, 90));
    assert_eq!(Bell::at(29_910), (Bell::Still, 90));
    assert_eq!(Bell::at(29_820), (Bell::Right, 90));
    assert_eq!(Bell::at(29_280), (Bell::Still, 1680));
    assert_eq!(Bell::at(27_600), (Bell::Left, 90));
    assert_eq!(Bell::at(1), (Bell::Still, 1));
    assert_eq!(Bell::at(0).0, Bell::Off);
}

#[test]
fn room_video_preserves_orientation_and_restores_panel() {
    use state::visitor::Format;
    for mountains in [false, true] {
        let mut d = base_data();
        d.room = Some(state::Room {
            theme: if mountains {
                state::Theme::Mountains
            } else {
                state::Theme::City
            },
            phase: 4,
            weather: state::Weather::Cloudy,
            warning: 3,
            pollen: 3,
        });
        let normal = ViewState::dashboard(d, false, work());
        let mut previous = normal;
        let mut pixels = full_widget_pixels(previous);
        for id in [Id::Door, Id::Visitor, Id::Doorbell, Id::Visitor, Id::Work] {
            for index in 0..id.spec().frames {
                let mut next = ViewState::dashboard(d, false, Frame { id, index });
                if id.is_visitor() {
                    assert!(next.visitor(Some(&FEED)).is_some());
                    assert!(next.video_layout() == screen::VideoLayout::Room);
                    assert_eq!(
                        DirtyColumns::dashboard(&next, &next, false, true).bytes(),
                        216 * 320 * 2
                    );
                }
                let dirty = DirtyColumns::dashboard(&previous, &next, false, true);
                let mut expected = full_widget_pixels(next);
                if id.is_visitor() {
                    let format = [
                        Format::Original,
                        Format::DeltaLive,
                        Format::Replay,
                        Format::DeltaReplay,
                    ][index as usize % 4];
                    let (w, h) = format.dimensions();
                    let mut frame = vec![128; format.bytes()];
                    for (i, p) in frame[..w * h].iter_mut().enumerate() {
                        *p = if i % w < w / 2 { 16 } else { 235 };
                    }
                    if id == Id::Visitor && index == 0 {
                        let classic = full_widget_pixels(ViewState::dashboard(
                            base_data(),
                            false,
                            next.frame,
                        ));
                        let eye = |x: usize| expected[x * 320 + 319 - 163];
                        assert_ne!(eye(317), eye(325));
                        for x in 312..376 {
                            let mirror = (47 - (x - 248) / 4) * 5 - 4;
                            assert_eq!(eye(x), classic[mirror * 320 + 319 - 125]);
                        }
                    }
                    let base = expected.clone();
                    for (x, col) in expected.chunks_exact_mut(320).enumerate() {
                        next.video_layout()
                            .column(&frame, format, x, col, &mut [0; 12]);
                    }
                    assert_eq!(expected[20 * 320 + 210], 0);
                    assert_eq!(expected[190 * 320 + 210], u16::MAX);
                    assert_eq!(expected[216 * 320..], base[216 * 320..]);
                }
                for (x, col) in pixels.chunks_exact_mut(320).enumerate() {
                    if dirty.is_dirty(x) {
                        col.copy_from_slice(&expected[x * 320..(x + 1) * 320]);
                    }
                }
                assert!(pixels == expected, "{id:?} {index}");
                previous = next;
            }
        }
        let mut meeting = d;
        meeting.active = true;
        let mut locked = ViewState::dashboard(meeting, false, Id::Doorbell.rest());
        assert!(locked.visitor(Some(&FEED)).is_none());
        assert_eq!(locked.frame.id, Id::Meeting);
    }
}

#[test]
fn new_layouts_keep_weather_and_video_in_their_own_bounds() {
    for (theme, span) in [
        (state::Theme::Retreat, 0..180),
        (state::Theme::Office, 258..474),
        (state::Theme::Sign, 0..216),
    ] {
        let mut d = base_data();
        d.widgets = esp_cat::widgets_v2::parse_segment(
            "0=clock:1400,1=calendar:WXR5_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:-",
        )
        .unwrap();
        let mut unique = std::collections::BTreeSet::new();
        for phase in 0..5 {
            for weather in [
                state::Weather::Rain,
                state::Weather::Snow,
                state::Weather::Clear,
            ] {
                d.room = Some(state::Room {
                    theme,
                    phase,
                    weather,
                    warning: 0,
                    pollen: 0,
                });
                let view = ViewState::dashboard(d, false, work());
                let mut pixels = full_widget_pixels(view);
                if theme != state::Theme::Sign {
                    assert!(
                        unique.insert(pixels.clone()),
                        "{theme:?} {phase} {weather:?}"
                    );
                }
                let mut tick = view;
                tick.data.weather_tick = 7;
                apply_partial(&mut pixels, view, tick);
                assert!(pixels == full_widget_pixels(tick));
            }
        }
        let view = ViewState::dashboard(d, false, Id::Doorbell.rest());
        let dirty = DirtyColumns::dashboard(&view, &view, false, true);
        assert_eq!(dirty.columns(), span.len());
        assert!(span.into_iter().all(|x| dirty.is_dirty(x)));
    }
}
