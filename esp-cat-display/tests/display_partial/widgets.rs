use super::*;

fn sensor_in_slot2(alert: bool) -> WidgetProfile {
    let mut profile = WidgetProfile::default();
    profile.set(
        2,
        WidgetSlot::sensor(b"21.8", "C", WidgetIcon::Thermo, b"ROOM", alert),
    );
    profile
}

#[test]
fn live_widget_values_keep_the_original_layout() {
    let profile = "0=clock:1400,1=calendar:-,2=room_status:BUERO,3=pet:-,4=meeting:-,5=sensor:21.77:C:thermo:ROOM_TMP:0,6=sensor:42.61:pct:drop:HUMIDITY:0,7=sensor:34.3:mbit:down:WAN_DOWN:0,8=sensor:7.8:mbit:up:WAN_UP:0";
    let req = format!(
        "POST /15/off/11/010023122026/below_horizon/99/88/disabled/-/69/n//1798095000/{profile} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    let d = state::parse(&req, "k").unwrap().0;
    for day in [false, true] {
        let panel = ViewState::dashboard(d, day, work());
        let mut expected = WidgetProfile::default();
        expected.slots[1].text = screen::WidgetText::new(b"23.12.2026");
        assert_eq!(
            full_widget_pixels(panel),
            full_widget_pixels(ViewState::with_widgets(base_data(), day, work(), expected))
        );
        let alert = state::parse(&req.replace("ROOM_TMP:0", "ROOM_TMP:1"), "k")
            .unwrap()
            .0;
        let changed = DirtyColumns::between(panel, ViewState::dashboard(alert, day, work()));
        assert!((1..=5).contains(&changed.columns()));
    }
}

#[test]
fn default_widget_profile_matches_legacy_pixels() {
    let d = base_data();
    let gain = data(
        "140023122026",
        "21.77",
        "42.61",
        "q3-12732-24",
        false,
        "34.3",
        "7.8",
    );
    let meeting = data("140023122026", "21.77", "42.61", "n", true, "34.3", "7.8");
    let states = [
        ViewState::new(d, true, work()),
        ViewState::new(d, false, work()),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Work,
                index: 2,
            },
        ),
        ViewState::new(
            gain,
            true,
            Frame {
                id: Id::Gain,
                index: 0,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Sleep,
                index: 1,
            },
        ),
        ViewState::new(
            meeting,
            true,
            Frame {
                id: Id::Meeting,
                index: 1,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Espresso,
                index: 1,
            },
        ),
    ];
    for state in states {
        assert_eq!(full_widget_pixels(state), full_pixels(state));
    }
}

#[test]
fn swapped_sensor_top_right_clips_alert_and_disabled_slots() {
    let d = base_data();
    let day = true;
    let legacy = full_widget_pixels(ViewState::new(d, day, work()));
    let profile = sensor_in_slot2(false);
    let custom_state = ViewState::with_widgets(d, day, work(), profile);
    let custom = full_widget_pixels(custom_state);
    let cols = changed_column_indices(&legacy, &custom);
    assert!(!cols.is_empty());
    assert!(cols.iter().all(|&x| (400..480).contains(&x)));

    let alert_state = ViewState::with_widgets(d, day, work(), sensor_in_slot2(true));
    let alerted = full_widget_pixels(alert_state);
    let alert_cols = changed_column_indices(&custom, &alerted);
    assert!(!alert_cols.is_empty());
    assert!(alert_cols.iter().all(|&x| (400..480).contains(&x)));

    let mut long_label = WidgetProfile::default();
    long_label.set(
        2,
        WidgetSlot::sensor(b"21.8", "C", WidgetIcon::Thermo, b"ABCDEFGH", false),
    );
    let mut suffix_label = WidgetProfile::default();
    suffix_label.set(
        2,
        WidgetSlot::sensor(b"21.8", "C", WidgetIcon::Thermo, b"ABCDEFGHZZ", false),
    );
    assert_eq!(
        full_widget_pixels(ViewState::with_widgets(d, day, work(), long_label)),
        full_widget_pixels(ViewState::with_widgets(d, day, work(), suffix_label))
    );

    let mut window_icon = WidgetProfile::default();
    window_icon.set(
        2,
        WidgetSlot::sensor(b"21.8", "C", WidgetIcon::Window, b"WIN", true),
    );
    let window_px = full_widget_pixels(ViewState::with_widgets(d, day, work(), window_icon));
    let window_cols = changed_column_indices(&alerted, &window_px);
    assert!(!window_cols.is_empty());
    assert!(window_cols.iter().all(|&x| (400..480).contains(&x)));

    let mut disabled = WidgetProfile::default();
    disabled.slots[1].enabled = false;
    let disabled_px = full_widget_pixels(ViewState::with_widgets(d, day, work(), disabled));
    let disabled_cols = changed_column_indices(&legacy, &disabled_px);
    assert!(disabled_cols.is_empty());

    let mut bottom = WidgetProfile::default();
    bottom.set(
        5,
        WidgetSlot::sensor(b"20.7", "C", WidgetIcon::Thermo, b"TEMP", true),
    );
    let bottom_px = full_widget_pixels(ViewState::with_widgets(d, day, work(), bottom));
    let bottom_cols = changed_column_indices(&legacy, &bottom_px);
    assert!(!bottom_cols.is_empty());
    assert!(bottom_cols.iter().all(|&x| (0..120).contains(&x)));
}

#[test]
fn meeting_wins_over_swapped_main_widgets() {
    let d = data("140023122026", "21.77", "42.61", "n", true, "34.3", "7.8");
    let frame = Frame {
        id: Id::Meeting,
        index: 1,
    };
    let default_state = ViewState::new(d, true, frame);
    let mut profile = WidgetProfile::default();
    profile.slots[3].enabled = false;
    profile.set(
        4,
        WidgetSlot::sensor(b"99.9", "C", WidgetIcon::Thermo, b"ALERT", true),
    );
    let custom_state = ViewState::with_widgets(d, true, frame, profile);
    assert!(full_widget_pixels(custom_state) == full_pixels(default_state));
    assert_eq!(
        DirtyColumns::between(default_state, custom_state),
        DirtyColumns::EMPTY
    );
    let mut profile = sensor_in_slot2(true);
    profile.slots[3].enabled = false;
    profile.set(
        4,
        WidgetSlot::sensor(b"99.9", "C", WidgetIcon::Thermo, b"ALERT", true),
    );
    let custom_state = ViewState::with_widgets(d, true, frame, profile);
    let cols = changed_column_indices(
        &full_pixels(default_state),
        &full_widget_pixels(custom_state),
    );
    assert!(!cols.is_empty());
    assert!(cols.iter().all(|&x| (400..480).contains(&x)));
}

#[test]
fn ticker_widget_states_keep_bounds_and_dirty_columns() {
    let d = base_data();
    let d_gain = data(
        "140023122026",
        "21.77",
        "42.61",
        "q3-12732-24",
        false,
        "34.3",
        "7.8",
    );
    let states = [
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Sleep,
                index: 1,
            },
        ),
        ViewState::new(
            d,
            false,
            Frame {
                id: Id::Sleep,
                index: 1,
            },
        ),
        ViewState::new(
            d_gain,
            true,
            Frame {
                id: Id::Gain,
                index: 0,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Espresso,
                index: 1,
            },
        ),
        ViewState::new(
            d,
            false,
            Frame {
                id: Id::Espresso,
                index: 2,
            },
        ),
    ];
    for state in states {
        let default_px = full_widget_pixels(ViewState::new(state.data, state.day, state.frame));
        let profile = sensor_in_slot2(true);
        let custom = ViewState::with_widgets(state.data, state.day, state.frame, profile);
        let custom_px = full_widget_pixels(custom);
        let cols = changed_column_indices(&default_px, &custom_px);
        assert!(!cols.is_empty());
        assert!(cols.iter().all(|&x| (400..480).contains(&x)));
    }
}

#[test]
fn widget_dirty_updates_are_bounded_to_changed_slots() {
    let d = base_data();
    let day = true;
    let base = ViewState::new(d, day, work());
    let sensor = ViewState::with_widgets(d, day, work(), sensor_in_slot2(false));
    let sensor_dirty = DirtyColumns::between(base, sensor);
    assert!(sensor_dirty.columns() > 0);
    assert!(
        (0..screen::FRAME_COLUMNS)
            .all(|x| { !sensor_dirty.is_dirty(x) || SLOT_RECTS[2].contains(x, 0) })
    );
    assert!(sensor_dirty.bytes() < screen::FRAME_BYTES);

    let alert = ViewState::with_widgets(d, day, work(), sensor_in_slot2(true));
    let alert_dirty = DirtyColumns::between(sensor, alert);
    assert!(alert_dirty.columns() > 0);
    assert!((0..screen::FRAME_COLUMNS).all(|x| {
        !alert_dirty.is_dirty(x) || (SLOT_RECTS[2].x..SLOT_RECTS[2].x_end()).contains(&x)
    }));

    let clock = data("140123122026", "21.77", "42.61", "n", false, "34.3", "7.8");
    let mut swapped = WidgetProfile::default();
    swapped.slots[0].enabled = false;
    swapped.set(2, WidgetSlot::enabled(WidgetKind::Clock));
    let a = ViewState::with_widgets(d, day, work(), swapped);
    let b = ViewState::with_widgets(clock, day, work(), swapped);
    let clock_dirty = DirtyColumns::between(a, b);
    assert!(clock_dirty.columns() > 0);
    assert!((0..screen::FRAME_COLUMNS).all(|x| {
        !clock_dirty.is_dirty(x) || (SLOT_RECTS[2].x..SLOT_RECTS[2].x_end()).contains(&x)
    }));
    let cols = changed_column_indices(&full_widget_pixels(a), &full_widget_pixels(b));
    assert!(
        cols.iter()
            .all(|&x| (SLOT_RECTS[2].x..SLOT_RECTS[2].x_end()).contains(&x))
    );
}

#[test]
fn widget_partial_repaint_matches_full_render() {
    let d = base_data();
    let clock = data("140123122026", "21.77", "42.61", "n", false, "34.3", "7.8");
    let mut disabled = sensor_in_slot2(false);
    disabled.slots[1].enabled = false;
    let mut swapped_clock = WidgetProfile::default();
    swapped_clock.slots[0].enabled = false;
    swapped_clock.set(2, WidgetSlot::enabled(WidgetKind::Clock));
    let mut room_text = WidgetProfile::default();
    room_text.set(
        2,
        WidgetSlot {
            kind: WidgetKind::RoomStatus,
            enabled: true,
            value: WidgetText::EMPTY,
            unit: WidgetText::EMPTY,
            icon: WidgetIcon::Generic,
            label: WidgetText::EMPTY,
            alert: false,
            text: WidgetText::new(b"ROOM_ALPHA_LONG"),
        },
    );
    let mut bottom = WidgetProfile::default();
    bottom.set(
        6,
        WidgetSlot::sensor(b"44.2", "pct", WidgetIcon::Drop, b"RH", true),
    );
    let mut prev = ViewState::new(d, true, work());
    let steps = [
        ViewState::with_widgets(d, true, work(), sensor_in_slot2(false)),
        ViewState::with_widgets(d, true, work(), sensor_in_slot2(true)),
        ViewState::with_widgets(d, true, work(), disabled),
        ViewState::with_widgets(d, true, work(), swapped_clock),
        ViewState::with_widgets(clock, true, work(), swapped_clock),
        ViewState::with_widgets(d, true, work(), room_text),
        ViewState::with_widgets(d, true, work(), bottom),
        ViewState::new(d, false, work()),
        ViewState::new(d, true, work()),
    ];
    let mut buf = full_widget_pixels(prev);
    for next in steps {
        let dirty = apply_partial(&mut buf, prev, next);
        check_ranges(&dirty);
        assert_eq!(buf, full_widget_pixels(next));
        prev = next;
    }
}

#[test]
fn live_office_refresh_patterns_are_bounded() {
    let day = true;
    let office = ViewState::new(
        data(
            "140023122026",
            "20.73",
            "44.10",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        day,
        work(),
    );
    let same = ViewState::new(
        data(
            "140023122026",
            "20.73",
            "44.10",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        day,
        work(),
    );
    assert_eq!(DirtyColumns::between(office, same), DirtyColumns::EMPTY);

    let clock = ViewState::new(
        data(
            "140123122026",
            "20.73",
            "44.10",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        day,
        work(),
    );
    let clock_dirty = DirtyColumns::between(office, clock);
    assert!(clock_dirty.columns() > 0);
    assert!(
        (0..screen::FRAME_COLUMNS)
            .filter(|&x| clock_dirty.is_dirty(x))
            .all(|x| (12..100).contains(&x))
    );

    let temp = ViewState::new(
        data(
            "140023122026",
            "20.83",
            "44.10",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        day,
        work(),
    );
    let temp_dirty = DirtyColumns::between(office, temp);
    assert!(temp_dirty.columns() > 0);
    assert!(
        (0..screen::FRAME_COLUMNS)
            .filter(|&x| temp_dirty.is_dirty(x))
            .all(|x| x < 120)
    );

    let hum = ViewState::new(
        data(
            "140023122026",
            "20.73",
            "44.20",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        day,
        work(),
    );
    let hum_dirty = DirtyColumns::between(office, hum);
    assert!(hum_dirty.columns() > 0);
    assert!(
        (0..screen::FRAME_COLUMNS)
            .filter(|&x| hum_dirty.is_dirty(x))
            .all(|x| (120..232).contains(&x))
    );

    let wan = ViewState::new(
        data(
            "140023122026",
            "20.73",
            "44.10",
            "n",
            false,
            "281.78",
            "148.38",
        ),
        day,
        work(),
    );
    let wan_dirty = DirtyColumns::between(office, wan);
    assert!(wan_dirty.columns() > 0);
    assert!(wan_dirty.bytes() < screen::FRAME_BYTES);
}

#[test]
fn animation_and_overlay_fast_paths_match_fresh_pixels() {
    let d = base_data();
    for day in [false, true] {
        let mut widgets = sensor_in_slot2(false);
        let mut prev = ViewState::with_widgets(d, day, work(), widgets);
        let mut pixels = full_widget_pixels(prev);
        for &id in ALL {
            let frame = Frame { id, index: 0 };
            let next = ViewState::with_widgets(d, day, frame, widgets);
            let fresh = full_widget_pixels(next);
            let dirty = DirtyColumns::between_refs(&prev, &next);
            let full = DirtyColumns::transfer(&prev, &next, true);
            assert_eq!(
                full.bytes(),
                if pixels == fresh {
                    0
                } else {
                    screen::FRAME_BYTES
                }
            );
            for (x, (old, new)) in pixels
                .chunks_exact(320)
                .zip(fresh.chunks_exact(320))
                .enumerate()
            {
                assert!(dirty.is_dirty(x) || old == new, "missed {id:?} column {x}");
            }
            apply_partial(&mut pixels, prev, next);
            assert_eq!(pixels, fresh, "{id:?}");
            prev = next;
        }
        for slot in [0, 3, 5, 2, 8, 3, 5] {
            widgets.slots[slot].enabled = !widgets.slots[slot].enabled;
            let next = ViewState::with_widgets(d, day, prev.frame, widgets);
            apply_partial(&mut pixels, prev, next);
            assert_eq!(pixels, full_widget_pixels(next), "slot {slot}");
            prev = next;
        }
    }
}

#[test]
fn wifi_strength_is_local_and_redraws_only_the_top_right_icon() {
    let mut data = base_data();
    data.widgets = esp_cat::widgets_v2::parse_segment("2=room_status:WIFI_RSSI").unwrap();
    for day in [false, true] {
        screen::set_wifi_rssi(i8::MIN);
        let mut old = ViewState::dashboard(data, day, work());
        let ordinary = ViewState::dashboard(base_data(), day, work());
        let mut pixels = full_widget_pixels(old);
        for (dbm, bars) in [(-90, 1), (-75, 2), (-67, 3), (-55, 4), (i8::MIN, 0)] {
            assert!(screen::set_wifi_rssi(dbm));
            assert!(!screen::set_wifi_rssi(dbm));
            let next = ViewState::dashboard(data, day, work());
            assert_eq!(next.widgets.slots[2].value.as_bytes(), &[b'0' + bars]);
            let dirty = apply_partial(&mut pixels, old, next);
            assert!(dirty.columns() > 0);
            assert!((0..480).all(|x| !dirty.is_dirty(x) || (440..=460).contains(&x)));
            assert_eq!(pixels, full_widget_pixels(next));
            assert!(ordinary == ViewState::dashboard(base_data(), day, work()));
            old = next;
        }
    }
}

#[test]
fn seven_areas_keep_moved_content_inside_fixed_bounds() {
    let mut d = base_data();
    for day in [false, true] {
        let mut baseline = base_data();
        baseline.widgets=esp_cat::widgets_v2::parse_segment("0=clock:1400,1=calendar:WXR9_BERLIN,2=room_status:DESK,3=pet:-,4=meeting:-,5=calendar:CLIMATE,6=calendar:WIDE,7=calendar:INTERNET,8=calendar:WIDE").unwrap();
        let base = ViewState::dashboard(baseline, day, work());
        let original = full_widget_pixels(base);
        for (slot, left, right) in [
            (0, 0, 206),
            (1, 206, 400),
            (2, 400, 480),
            (3, 32, 272),
            (4, 272, 480),
            (5, 0, 232),
            (7, 232, 480),
        ] {
            d.widgets = baseline.widgets;
            d.widgets.slots[slot] =
                esp_cat::widgets_v2::parse_segment(&format!("{slot}=calendar:TXT_OFFICE"))
                    .unwrap()
                    .slots[slot];
            let next = ViewState::dashboard(d, day, work());
            let pixels = full_widget_pixels(next);
            let changed = changed_column_indices(&original, &pixels);
            assert!(!changed.is_empty());
            assert!(changed.iter().all(|&x| (left..right).contains(&x)));
        }
        d.widgets = esp_cat::widgets_v2::parse_segment("3=meeting:-,4=pet:-").unwrap();
        let a = ViewState::dashboard(d, day, work());
        let b = ViewState::dashboard(
            d,
            day,
            Frame {
                id: Id::Work,
                index: 2,
            },
        );
        let dirty = DirtyColumns::between(a, b);
        let changed = changed_column_indices(&full_widget_pixels(a), &full_widget_pixels(b));
        assert!(!changed.is_empty());
        assert!(changed.iter().all(|&x| x >= 272 && dirty.is_dirty(x)));
    }
}

#[test]
fn offline_banner_follows_only_the_internet_widget() {
    for day in [false, true] {
        for (profile, bounds) in [
            ("-", 232..480),
            ("7=calendar:N_305_137_8,8=calendar:WIDE", 232..480),
            ("1=calendar:WXP9_BERLIN,2=room_status:DESK", 232..480),
            (
                "1=calendar:INTERNET,7=calendar:BLANK,8=calendar:WIDE",
                206..400,
            ),
            (
                "5=calendar:INTERNET,6=calendar:WIDE,7=calendar:CLIMATE,8=calendar:WIDE",
                0..232,
            ),
            ("7=calendar:BLANK,8=calendar:WIDE", 0..0),
        ] {
            let mut d = base_data();
            d.widgets = esp_cat::widgets_v2::parse_segment(profile).unwrap();
            let a = ViewState::dashboard(d, day, work());
            d.internet_down = true;
            let b = ViewState::dashboard(d, day, work());
            let changed = changed_column_indices(&full_widget_pixels(a), &full_widget_pixels(b));
            assert_eq!(changed.is_empty(), bounds.is_empty(), "{profile}");
            let dirty = DirtyColumns::between(a, b);
            for x in changed {
                assert!(bounds.contains(&x) && dirty.is_dirty(x), "{profile} {x}");
            }
            d.online = false;
            d.internet_down = false;
            let c = ViewState::dashboard(d, day, work());
            assert_eq!(c.widgets, b.widgets);
        }
    }
}

#[test]
fn latency_updates_repaint_the_network_widget() {
    for day in [false, true] {
        let view = |ping: &str| {
            let mut d = base_data();
            d.widgets = esp_cat::widgets_v2::parse_segment(&format!(
                "7=calendar:N_305_137_{ping},8=calendar:WIDE"
            ))
            .unwrap();
            ViewState::dashboard(d, day, work())
        };
        let a = view("8");
        for ping in ["--", "50", "100", "9999"] {
            let b = view(ping);
            let changed = changed_column_indices(&full_widget_pixels(a), &full_widget_pixels(b));
            let dirty = DirtyColumns::between(a, b);
            assert!(!changed.is_empty());
            assert!(
                changed
                    .iter()
                    .all(|&x| (375..457).contains(&x) && dirty.is_dirty(x))
            );
        }
    }
}

#[test]
fn berlin_temperature_changes_only_the_desk_sign() {
    let mut d = base_data();
    d.room = Some(state::Room {
        theme: state::Theme::City,
        pollen: 0,
        warning: 0,
        phase: 4,
        weather: state::Weather::Clear,
    });
    d.widgets = esp_cat::widgets_v2::parse_segment(
        "0=clock:1200,1=calendar:WXS5_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:-",
    )
    .unwrap();
    let a = ViewState::dashboard(d, false, work());
    d.widgets = esp_cat::widgets_v2::parse_segment(
        "0=clock:1200,1=calendar:WXS6_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:-",
    )
    .unwrap();
    let b = ViewState::dashboard(d, false, work());
    assert_eq!(a.displayed_room(), d.room);
    let mut pixels = full_widget_pixels(a);
    let next = full_widget_pixels(b);
    assert_ne!(pixels, next);
    for (i, (left, right)) in pixels.iter().zip(&next).enumerate() {
        if left != right {
            assert!((13..203).contains(&(i / 320)) && (63..97).contains(&(i % 320)));
        }
    }
    apply_partial(&mut pixels, a, b);
    assert_eq!(pixels, next);
}

#[test]
fn berlin_moves_climate_and_network_together_without_clipping() {
    let mut d = base_data();
    d.widgets = esp_cat::widgets_v2::parse_segment("0=clock:1200,1=calendar:WXS5_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:-,7=calendar:N_1234_987_123,8=calendar:WIDE").unwrap();
    let classic = full_widget_pixels(ViewState::dashboard(d, false, work()));
    d.room = Some(state::Room {
        theme: state::Theme::City,
        pollen: 0,
        warning: 0,
        phase: 0,
        weather: state::Weather::Clear,
    });
    let berlin = full_widget_pixels(ViewState::dashboard(d, false, work()));
    for center in [31, 139, 252, 332] {
        let marker = (center - 6..=center + 6).flat_map(|x| &classic[x * 320 + 12..x * 320 + 44]);
        let rows: Vec<_> = marker
            .enumerate()
            .filter(|(_, p)| **p != classic[60 * 320 + 12])
            .map(|(i, _)| i % 32)
            .collect();
        assert_eq!(rows.iter().max().unwrap() - rows.iter().min().unwrap(), 14);
    }
    for (x, (a, b)) in classic
        .chunks_exact(320)
        .zip(berlin.chunks_exact(320))
        .enumerate()
    {
        assert!(
            b[..2]
                .iter()
                .chain(&b[30..40])
                .all(|pixel| *pixel == berlin[0])
        );
        if x != 232 {
            for (&source, &target) in a[12..44].iter().zip(&b[2..34]) {
                if source != classic[60 * 320 + 12] && source != classic[0] {
                    assert_eq!(source, target, "column {x}");
                }
            }
        }
    }
}

#[test]
fn room_ticks_and_readings_preserve_every_other_pixel() {
    for theme in [
        state::Theme::City,
        state::Theme::Mountains,
        state::Theme::Retreat,
        state::Theme::Office,
        state::Theme::Sign,
    ] {
        let mut d = base_data();
        d.room = Some(state::Room {
            theme,
            phase: 2,
            weather: state::Weather::Clear,
            warning: 0,
            pollen: 0,
        });
        d.epoch_ms = 59_000;
        d.clock = *b"14:59";
        for active in [false, true] {
            d.active = active;
            let mut timer = state::Timer::default();
            d.elapsed = 3599;
            timer.sync(&mut d, 1_000);
            let mut previous = ViewState::dashboard(d, false, work());
            let mut pixels = full_widget_pixels(previous);
            for tick in 1..=4 {
                d.advance_seconds(1);
                if active {
                    timer.tick(&mut d, 1000 + 1000 * tick);
                }
                if tick == 2 {
                    d.total = *b"02:59";
                    d.climate[0] = *b"  22,8";
                }
                if tick == 3 {
                    d.wan[0] = *b" 123,4";
                }
                let mut frame = if active { Id::Meeting.rest() } else { work() };
                frame.index = (tick % 2) as u8;
                let next = ViewState::dashboard(d, false, frame);
                apply_partial(&mut pixels, previous, next);
                assert!(pixels == full_widget_pixels(next), "{active} tick {tick}");
                previous = next;
            }
        }
        let mut prev = ViewState::dashboard(d, false, work());
        prev.widgets.slots[5] = WidgetSlot::enabled(WidgetKind::Clock);
        let mut next = prev;
        next.data.advance_seconds(1);
        let mut pixels = full_widget_pixels(prev);
        apply_partial(&mut pixels, prev, next);
        assert!(pixels == full_widget_pixels(next));
    }
}

#[test]
fn quote_extremes_redraw_cleanly_across_themes() {
    for theme in [
        state::Theme::City,
        state::Theme::Retreat,
        state::Theme::Office,
    ] {
        let mut previous = ViewState::dashboard(base_data(), false, work());
        let mut pixels = full_widget_pixels(previous);
        for (mood, id) in [
            ("q2-1-15", Id::Gain),
            ("L1-999999-99999~LONG_NAME~ZZZ", Id::Loss),
            ("q3-12732-24", Id::Gain),
            ("n", Id::Work),
        ] {
            let mut d = data("140023122026", "21.77", "42.61", mood, false, "34.3", "7.8");
            d.room = Some(state::Room {
                theme,
                pollen: 0,
                phase: 1,
                weather: state::Weather::Cloudy,
                warning: 0,
            });
            let current = ViewState::dashboard(d, false, id.rest());
            assert!(current.displayed_room().is_some());
            apply_partial(&mut pixels, previous, current);
            assert!(pixels == full_widget_pixels(current), "{mood}");
            previous = current;
        }
    }
}
