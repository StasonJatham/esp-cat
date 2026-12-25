use super::*;

fn view(theme: &str, info: &str, active: bool) -> Option<ViewState> {
    let mode = if active { "on" } else { "off" };
    let path = format!(
        "POST /21/{mode}/42/181923122026/below_horizon/34/7/disabled/231210301055/69/n/@{theme}1R{info}Zr/1798095000/0=clock:1819,1=calendar:WXR5_BERLIN,2=room_status:WIFI_RSSI,3=pet:-,4=meeting:- HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    state::parse(&path, "k").map(|(d, _)| {
        let mut view =
            ViewState::dashboard(d, false, if active { Id::Meeting.rest() } else { work() });
        view.widgets.slots[2].value = WidgetText::new(b"3");
        view
    })
}

#[test]
fn idle_widgets_change_only_the_info_panel_and_yield_to_meetings() {
    for theme in ["", "M"] {
        let original = view(theme, "", false).unwrap();
        let base = full_widget_pixels(original);
        let busy = full_widget_pixels(view(theme, "", true).unwrap());
        for wire in [
            ",W0,43_Min.,22.12._11:01-11:44,",
            ",P7,71_!,Fertig_ca._12:48,",
            ",B0,Hausm~ll,28.12.__in_3_Tagen,",
            ",S1,4h_53_Min.,15:55_D@mmerung_16:37,",
            ",N0,14h_00_Min.,08:15,",
            ",E1,9.7,1010_229,",
            ",F0,372,466_12:00,",
            ",R4,98,156_9,",
            ",A2,Anwesend,Mit_KopfhQrer,",
            ",H0,1h_30_Min.,06:18,",
            ",T0,0.21,0123456789988,",
            ",U9,17:36,100_30,",
            ",C0,08:31_Uhr,Zuletzt_am_25.12.,",
        ] {
            let info = view(theme, wire, false).unwrap();
            assert!(info.data.idle.is_some());
            assert_eq!(info.data.signals, original.data.signals);
            let current = full_widget_pixels(info);
            let changes = changed_column_indices(&base, &current);
            assert!(changes.len() > 100);
            let dirty = DirtyColumns::between(original, info);
            assert!(changes.iter().all(|&x| x < 216 && dirty.is_dirty(x)));
            let meeting = view(theme, wire, true).unwrap();
            assert!(meeting.data.idle.is_none());
            assert!(full_widget_pixels(meeting) == busy);
            let mut tick = info;
            tick.data.epoch_ms += 1000;
            let tick_dirty = DirtyColumns::between(info, tick);
            let diff = changed_column_indices(&current, &full_widget_pixels(tick));
            assert!(diff.iter().all(|&x| tick_dirty.is_dirty(x)));
            if wire.starts_with(",P") {
                assert!(diff.iter().any(|&x| (150..198).contains(&x)));
            }
        }
    }
}

#[test]
fn malformed_info_cannot_shift_other_signals() {
    for invalid in [
        ",X0,1,2,",
        ",C0,,x,",
        ",P0,123456789012,x,",
        ",W1,x,12345678901234567890123,",
        ",B1,bad%,x,",
        ",C0,time,broken",
    ] {
        assert!(view("", invalid, false).is_none());
    }
}

#[test]
fn live_watts_only_dirty_the_changed_columns() {
    for theme in ["", "M"] {
        let a = view(theme, ",E1,9.7,1010_229,", false).unwrap();
        let b = view(theme, ",E1,9.7,1010_239,", false).unwrap();
        let diff = changed_column_indices(&full_widget_pixels(a), &full_widget_pixels(b));
        let dirty = DirtyColumns::between(a, b);
        assert!(!diff.is_empty());
        assert!(diff.iter().all(|&x| dirty.is_dirty(x)));
        assert!(dirty.columns() <= 18);
    }
}

#[test]
fn room_wifi_is_beside_ping_even_in_meetings() {
    for active in [false, true] {
        let mut v = view("", ",E1,11.7,1517_0,", active).unwrap();
        let before = full_widget_pixels(v);
        v.widgets.slots[2].value = WidgetText::new(b"0");
        let delta = changed_column_indices(&before, &full_widget_pixels(v));
        assert!(!delta.is_empty());
        assert!(delta.iter().all(|&x| (457..478).contains(&x)));
    }
}

#[test]
fn battery_outline_and_charge_follow_actual_percent() {
    let mut colors = Vec::new();
    for (soc, width) in [(0, 0), (19, 3), (20, 3), (49, 6), (50, 6), (100, 12)] {
        let pixels = full_widget_pixels(view("", &format!(",E0,{soc}.0,1517_0,"), false).unwrap());
        let color = pixels[17 * 320 + 210];
        colors.push(color);
        for span in [168..178, 182..198] {
            assert!(
                span.into_iter()
                    .any(|x| pixels[x * 320 + 199..x * 320 + 223].contains(&color))
            );
        }
        assert_eq!(
            (20..32).filter(|x| pixels[x * 320 + 210] == color).count(),
            width
        );
    }
    colors.dedup();
    assert_eq!(colors.len(), 3);
}

#[test]
fn office_clock_ticks_every_five_seconds_and_repaints_its_hands() {
    let mut previous = view("", ",H0,1h_30_Min.,06:18,", false).unwrap();
    previous.data.epoch_ms = 0;
    for second in 1..=60 {
        let mut next = previous;
        next.data.epoch_ms = second * 1000;
        let old = full_widget_pixels(previous);
        let new = full_widget_pixels(next);
        let dirty = DirtyColumns::between(previous, next);
        assert_eq!(new[188 * 320 + 188], new[156 * 320 + 188]);
        let mut moved = false;
        for x in 156..189 {
            let range = x * 320 + 171..x * 320 + 207;
            if old[range.clone()] != new[range] {
                assert!(dirty.is_dirty(x));
                moved = true;
            }
        }
        assert_eq!(moved, second % 5 == 0);
        previous = next;
    }
}

#[test]
fn weather_box_centers_visible_cloud_and_text() {
    let mut v = view("", ",S1,3h_44_Min.,15:55_D@mmerung_16:37,", false).unwrap();
    v.data.room.as_mut().unwrap().weather = state::Weather::Cloudy;
    let pixels = full_widget_pixels(v);
    let background = pixels[18 * 320 + 81];
    let mut group = (12..204).filter(|&x| (64..100).any(|y| pixels[x * 320 + y] != background));
    assert_eq!(group.next().unwrap() + group.next_back().unwrap(), 215);
    for span in [40..70, 73..180] {
        let mut ink =
            (64..100).filter(|&y| span.clone().any(|x| pixels[x * 320 + y] != background));
        let top = ink.next().unwrap();
        let bottom = ink.next_back().unwrap();
        assert!((top + bottom).abs_diff(161) <= 1);
    }
}

#[test]
fn setting_sun_descends_without_painting_below_horizon() {
    let mut previous = None;
    for level in (0..=9).rev() {
        let v = view("", &format!(",S{level},5_Min.,15:55,"), false).unwrap();
        let pixels = full_widget_pixels(v);
        let column = &pixels[166 * 320..167 * 320];
        let sky = column[210];
        let visible = column[174..210].iter().filter(|&&c| c != sky).count();
        assert_eq!(visible, (level + 1).min(8) * 3);
        if let Some(last) = previous {
            assert_eq!(last, &column[150..174]);
        }
        previous = Some(column[150..174].to_vec());
    }
}

#[test]
fn cached_room_matches_fresh_frames_across_slides_and_pet_transitions() {
    use esp_cat::pet::Engine;
    let slides = [
        ",E1,9.7,1010_229,",
        ",H0,1h_30_Min.,06:18,",
        ",T0,0.21,0123456789988,",
        ",S1,4h_53_Min.,15:55_D@mmerung_16:37,",
        ",P7,71_!,Fertig_ca._12:48,",
    ];
    let mut previous = view("", slides[0], false).unwrap();
    let mut pet = screen::LivePet::EMPTY;
    let mut cached = vec![0xffff; screen::FRAME_BYTES / 2];
    let mut engine = Engine::new(previous.data.context(), 0);
    engine.set_bonus_seconds(5);
    let mut composed = 0;
    for i in 0..180 {
        let mut next = view("", slides[(i / 11) % slides.len()], false).unwrap();
        next.data.holiday_mode = true;
        next.data.advance_seconds(i as u64);
        next.data.weather_tick = i as u8;
        next.data.room.as_mut().unwrap().warning = ((i / 45) % 4) as u8;
        let mut ctx = next.data.context();
        ctx.hour = 15;
        ctx.signals = 0;
        ctx.guard = i % 55 >= 44;
        ctx.meeting = i % 55 >= 51;
        next.data.active = ctx.meeting;
        let t = 1000 * i as u64;
        engine.advance(ctx, t, (i as u32).wrapping_mul(2654435761));
        next.frame = engine.frame;
        next.data.accessories = engine.accessories(t);
        let composition = engine.display_composition(t);
        composed += usize::from(composition.is_some());
        let mut dirty = if i == 0 {
            DirtyColumns::all()
        } else {
            DirtyColumns::dashboard(&previous, &next, false, false)
        };
        pet.prepare(&next, composition.as_ref(), &mut dirty);
        pet.update_room(&next, dirty, &mut cached, &mut [0; 320], false);
        let mut fresh = screen::LivePet::EMPTY;
        let mut all = DirtyColumns::all();
        fresh.prepare(&next, composition.as_ref(), &mut all);
        let mut expected = full_widget_pixels(next);
        for (x, col) in expected.chunks_exact_mut(320).enumerate() {
            fresh.column(&next, x, col, &mut [usize::MAX; 12]);
        }
        if let Some(idx) = expected.iter().zip(&cached).position(|(a, b)| a != b) {
            panic!(
                "step {i} {:?} -> {:?} x {} y {}",
                previous.frame,
                next.frame,
                idx / 320,
                319 - idx % 320
            );
        }
        previous = next;
    }
    assert!(composed > 0);
}

#[test]
fn buffered_room_skips_repeated_pixels_and_replays_changed_windows() {
    for full in [false, true] {
        let mut v = view("M", "", false).unwrap();
        v.data.room.as_mut().unwrap().weather = state::Weather::Clear;
        let pet = screen::LivePet::EMPTY;
        let mut cached = vec![0; screen::FRAME_BYTES / 2];
        let mut scratch = [0; 320];
        let all = DirtyColumns::all();
        assert_eq!(
            pet.update_room(&v, all, &mut cached, &mut scratch, full),
            all
        );
        let mut lcd = full_widget_pixels(v);
        assert!(lcd == cached);
        for i in 0..3 {
            let prev = v;
            match i {
                0 => v.frame.index = 1,
                1 => v.data.date[1] = b'4',
                _ => v.data.needs = Some([70; 5]),
            }
            let dirty = DirtyColumns::between_refs(&prev, &v);
            let sent = pet.update_room(&v, dirty, &mut cached, &mut scratch, full);
            if i == 2 {
                assert_eq!(dirty, DirtyColumns::EMPTY);
            } else {
                let window = sent.single_window().unwrap();
                assert_eq!(sent == all, full);
                let stride = screen::STRIP_BYTES / 2;
                let range = window.start * stride..window.end * stride;
                lcd[range.clone()].copy_from_slice(&cached[range]);
                assert!(lcd == full_widget_pixels(v));
            }
            assert_eq!(
                pet.update_room(&v, dirty, &mut cached, &mut scratch, full),
                DirtyColumns::EMPTY
            );
        }
        assert_eq!(
            pet.update_room(&v, all, &mut cached, &mut scratch, full),
            all
        );
    }
}

#[test]
fn room_gaze_only_repaints_scaled_sprite_columns() {
    use esp_cat::animation::{Composition, V2_FACE_GAZE_TOKENS, token_id};
    let mut v = view("", "", false).unwrap();
    let mut cached = vec![0; screen::FRAME_BYTES / 2];
    let mut expected = cached.clone();
    for theme in [state::Theme::City, state::Theme::Office] {
        v.data.room.as_mut().unwrap().theme = theme;
        let mut pet = screen::LivePet::EMPTY;
        let mut c = Composition::base();
        let mut dirty = DirtyColumns::all();
        for gaze in ["left", "right"] {
            c.face.gaze = token_id(V2_FACE_GAZE_TOKENS, gaze).unwrap();
            assert!(pet.prepare(&v, Some(&c), &mut dirty));
            if gaze == "right" {
                assert!((1..100).contains(&dirty.columns()));
            }
            pet.update_room(&v, dirty, &mut cached, &mut [0; 320], false);
            pet.update_room(&v, DirtyColumns::all(), &mut expected, &mut [0; 320], true);
            assert!(cached == expected);
            dirty = DirtyColumns::EMPTY;
        }
    }
}

#[test]
fn sunrise_has_a_centered_arrow_and_an_unbroken_sun_above_the_horizon() {
    for theme in ["", "M"] {
        let pixels = full_widget_pixels(view(theme, ",N0,16h_12_Min.,08:15,", false).unwrap());
        let pixel = |x: usize, y: usize| pixels[(150 + x * 3) * 320 + 200 - y * 3];
        let sky = pixel(0, 0);
        for y in 0..15 {
            for x in 0..8 {
                assert_eq!(pixel(x, y), pixel(15 - x, y));
            }
        }
        for (y, width) in [
            (0, 2),
            (1, 4),
            (2, 6),
            (3, 2),
            (4, 2),
            (6, 4),
            (7, 8),
            (8, 10),
            (9, 10),
            (11, 10),
            (12, 16),
        ] {
            assert_eq!((0..16).filter(|&x| pixel(x, y) != sky).count(), width);
        }
        assert_ne!(pixel(7, 9), pixel(7, 12));
    }
}

#[test]
fn door_draft_moves_lights_and_plants_without_stale_pixels() {
    for theme in ["", "M", "O", "P"] {
        let mut v = view(theme, "", false).unwrap();
        v.frame = Id::Door.rest();
        let initial = full_widget_pixels(v);
        let mut prev = v;
        let mut pixels = initial.clone();
        for index in [8, 12, 17, 20, 21, 28, 31, 0] {
            v.frame.index = index;
            let dirty = DirtyColumns::dashboard(&prev, &v, false, false);
            let fresh = full_widget_pixels(v);
            for (x, col) in pixels.chunks_exact_mut(320).enumerate() {
                let expected = &fresh[x * 320..(x + 1) * 320];
                if dirty.is_dirty(x) {
                    col.copy_from_slice(expected);
                }
                assert_eq!(col, expected, "draft {index} column {x}");
            }
            if index == 12 {
                let (columns, rows) = match theme {
                    "O" => (225..262, 99..121),
                    "P" => (32..69, 147..169),
                    _ => (228..480, 276..320),
                };
                assert!(
                    columns
                        .into_iter()
                        .any(|x| pixels[x * 320 + rows.start..x * 320 + rows.end]
                            != initial[x * 320 + rows.start..x * 320 + rows.end])
                );
            }
            prev = v;
        }
        assert!(pixels == initial);
    }
}
