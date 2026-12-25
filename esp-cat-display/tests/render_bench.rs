use esp_cat::pet::{ALL, Frame, Id};
use esp_cat::screen::{
    self, CacheStats, DirtyColumns, ViewState, WidgetIcon, WidgetKind, WidgetProfile, WidgetSlot,
};
use esp_cat::state::{self, Data};
use std::hint::black_box;
use std::time::Instant;

fn data(
    stamp: &str,
    temp: &str,
    hum: &str,
    mood: &str,
    active: bool,
    down: &str,
    up: &str,
) -> Data {
    let mode = if active { "on" } else { "off" };
    let req = format!(
        "POST /{temp}/{mode}/{hum}/{stamp}/below_horizon/{down}/{up}/disabled/-/69/{mood} HTTP/1.1\r\nX-Panel-Key: k\r\n"
    );
    state::parse(&req, "k").unwrap().0
}

fn base() -> Data {
    data("140023122026", "21.77", "42.61", "n", false, "34.3", "7.8")
}

fn render_full(state: ViewState) {
    let mut cache = [[usize::MAX; 12]; 6];
    let mut strip = [[0u16; 320]; 6];
    for start in (0..screen::FRAME_COLUMNS).step_by(screen::STRIP_COLUMNS) {
        for (i, col) in strip.iter_mut().enumerate() {
            screen::column(
                &state.data,
                state.day,
                start + i,
                col,
                &mut cache[i],
                state.frame,
            );
        }
        black_box(&strip);
    }
}

fn render_full_widgets(state: ViewState) {
    let mut cache = [[usize::MAX; 12]; 6];
    let mut strip = [[0u16; 320]; 6];
    for start in (0..screen::FRAME_COLUMNS).step_by(screen::STRIP_COLUMNS) {
        for (i, col) in strip.iter_mut().enumerate() {
            screen::column_widgets(
                &state.data,
                state.day,
                start + i,
                col,
                &mut cache[i],
                state.frame,
                &state.widgets,
            );
        }
        black_box(&strip);
    }
}

fn render_dirty(state: ViewState, dirty: DirtyColumns) {
    let mut cache = [[usize::MAX; 12]; 6];
    let mut strip = [[0u16; 320]; 6];
    for range in dirty.strip_ranges() {
        for strip_index in range.start..range.end {
            let start = strip_index * screen::STRIP_COLUMNS;
            for (i, col) in strip.iter_mut().enumerate() {
                screen::column_widgets(
                    &state.data,
                    state.day,
                    start + i,
                    col,
                    &mut cache[i],
                    state.frame,
                    &state.widgets,
                );
            }
            black_box(&strip);
        }
    }
}

fn cache_stats(state: ViewState, dirty: DirtyColumns) -> CacheStats {
    let mut cache = [[usize::MAX; 12]; 6];
    let mut strip = [[0u16; 320]; 6];
    let mut stats = CacheStats::default();
    for range in dirty.strip_ranges() {
        for strip_index in range.start..range.end {
            let start = strip_index * screen::STRIP_COLUMNS;
            for (i, col) in strip.iter_mut().enumerate() {
                let s = screen::column_with_cache_stats(
                    &state.data,
                    state.day,
                    start + i,
                    col,
                    &mut cache[i],
                    state.frame,
                );
                stats.hits += s.hits;
                stats.misses += s.misses;
            }
        }
    }
    stats
}

fn avg_us(iterations: u32, mut f: impl FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..iterations {
        f();
    }
    start.elapsed().as_micros() as f64 / iterations as f64
}

fn report(label: &str, prev: ViewState, next: ViewState) -> DirtyColumns {
    let dirty = DirtyColumns::between(prev, next);
    assert_eq!(dirty.bytes(), dirty.strips() * screen::STRIP_BYTES);
    println!(
        "{label}: changed_columns={} ranges={} strips={} bytes={} full_bytes={} saved_bytes={}",
        dirty.columns(),
        dirty.column_ranges().count(),
        dirty.strips(),
        dirty.bytes(),
        screen::FRAME_BYTES,
        screen::FRAME_BYTES - dirty.bytes()
    );
    dirty
}

#[test]
fn render_bench() {
    assert_eq!(screen::FRAME_COLUMNS, 480);
    assert_eq!(screen::FRAME_HEIGHT, 320);
    assert_eq!(screen::STRIP_COLUMNS, 6);
    assert_eq!(screen::FRAME_STRIPS, 80);
    assert_eq!(screen::STRIP_BYTES, 3840);
    assert_eq!(screen::FRAME_BYTES, 307200);

    let d = base();
    let work = Frame {
        id: Id::Work,
        index: 0,
    };
    let day = true;
    let state = ViewState::new(d, day, work);
    let work1 = ViewState::new(
        d,
        day,
        Frame {
            id: Id::Work,
            index: 1,
        },
    );
    let clock = ViewState::new(
        data("140123122026", "21.77", "42.61", "n", false, "34.3", "7.8"),
        day,
        work,
    );
    let temp = ViewState::new(
        data("140023122026", "22.77", "42.61", "n", false, "34.3", "7.8"),
        day,
        work,
    );
    let hum = ViewState::new(
        data("140023122026", "21.77", "40.61", "n", false, "34.3", "7.8"),
        day,
        work,
    );
    let wan = ViewState::new(
        data("140023122026", "21.77", "42.61", "n", false, "40.3", "7.8"),
        day,
        work,
    );
    let meeting = ViewState::new(
        data("140023122026", "21.77", "42.61", "n", true, "34.3", "7.8"),
        day,
        Frame {
            id: Id::Meeting,
            index: 0,
        },
    );
    let meeting_toggle = ViewState::new(
        data("140023122026", "21.77", "42.61", "n", true, "34.3", "7.8"),
        day,
        work,
    );
    let coffee = ViewState::new(
        d,
        day,
        Frame {
            id: Id::Coffee,
            index: 0,
        },
    );
    let react = ViewState::new(
        d,
        day,
        Frame {
            id: Id::ReactHappy,
            index: 1,
        },
    );
    let gain = ViewState::new(
        data(
            "140023122026",
            "21.77",
            "42.61",
            "q3-12732-24",
            false,
            "34.3",
            "7.8",
        ),
        day,
        Frame {
            id: Id::Gain,
            index: 0,
        },
    );
    let night = ViewState::new(d, false, work);

    let unchanged = report("unchanged", state, state);
    assert_eq!(unchanged, DirtyColumns::EMPTY);
    let cat = report("work_frame0_to_1", state, work1);
    assert!(cat.bytes() > 0 && cat.bytes() < screen::FRAME_BYTES);
    let clock_dirty = report("clock_minute", state, clock);
    assert!(clock_dirty.bytes() > 0 && clock_dirty.bytes() < screen::FRAME_BYTES);
    let temp_dirty = report("temp_widget", state, temp);
    assert!(temp_dirty.bytes() > 0 && temp_dirty.bytes() < screen::FRAME_BYTES);
    let hum_dirty = report("humidity_widget", state, hum);
    assert!(hum_dirty.bytes() > 0 && hum_dirty.bytes() < screen::FRAME_BYTES);
    let wan_dirty = report("wan_widget", state, wan);
    assert!(wan_dirty.bytes() > 0 && wan_dirty.bytes() < screen::FRAME_BYTES);
    let meeting_clip = report("work_to_meeting", state, meeting);
    assert!(meeting_clip.bytes() > 0 && meeting_clip.bytes() < screen::FRAME_BYTES);
    let toggle = report("meeting_toggle", state, meeting_toggle);
    assert!(toggle.bytes() > 0 && toggle.bytes() < screen::FRAME_BYTES);
    let coffee_dirty = report("work_to_coffee", state, coffee);
    assert!(coffee_dirty.bytes() > 0 && coffee_dirty.bytes() < screen::FRAME_BYTES);
    let react_dirty = report("work_to_react_happy", state, react);
    assert!(react_dirty.bytes() > 0 && react_dirty.bytes() < screen::FRAME_BYTES);
    let gain_dirty = report("mood_gain_overlay", coffee, gain);
    assert!(gain_dirty.bytes() > 0 && gain_dirty.bytes() < screen::FRAME_BYTES);
    let night_dirty = report("day_night", state, night);
    assert_eq!(night_dirty.bytes(), screen::FRAME_BYTES);
    assert_eq!(night_dirty.strips(), screen::FRAME_STRIPS);

    let mut all_clip_columns = 0usize;
    let mut all_clip_pairs = 0usize;
    let mut max_pair = 0usize;
    let mut max_bytes = 0usize;
    for &id in ALL {
        for i in 0..id.spec().frames.saturating_sub(1) {
            let a = ViewState::new(d, day, Frame { id, index: i });
            let b = ViewState::new(d, day, Frame { id, index: i + 1 });
            let dirty = DirtyColumns::between(a, b);
            all_clip_columns += dirty.columns();
            all_clip_pairs += 1;
            max_pair = max_pair.max(dirty.columns());
            max_bytes = max_bytes.max(dirty.bytes());
        }
    }
    println!(
        "all_clip_consecutive_frames: pairs={} avg_changed_columns={:.1} max_changed_columns={} max_partial_bytes={}",
        all_clip_pairs,
        all_clip_columns as f64 / all_clip_pairs as f64,
        max_pair,
        max_bytes
    );
    assert!(all_clip_pairs > 0);
    assert!(max_bytes < screen::FRAME_BYTES);

    let all_stats = cache_stats(state, DirtyColumns::all());
    let cat_stats = cache_stats(state, cat);
    println!(
        "cache_full: hits={} misses={} total={} hit_ratio={:.3}",
        all_stats.hits,
        all_stats.misses,
        all_stats.hits + all_stats.misses,
        all_stats.hits as f64 / (all_stats.hits + all_stats.misses) as f64
    );
    println!(
        "cache_work_frame0_to_1: hits={} misses={} total={} hit_ratio={:.3}",
        cat_stats.hits,
        cat_stats.misses,
        cat_stats.hits + cat_stats.misses,
        cat_stats.hits as f64 / (cat_stats.hits + cat_stats.misses) as f64
    );

    let iterations: u32 = if cfg!(debug_assertions) { 40 } else { 1000 };
    for _ in 0..5 {
        render_full(state);
        render_dirty(work1, cat);
    }
    let full_us = avg_us(iterations, || render_full(state));
    let plan_us = avg_us(iterations, || {
        black_box(DirtyColumns::between(state, work1));
    });
    let dirty_render_us = avg_us(iterations, || render_dirty(work1, cat));
    let partial_total_us = avg_us(iterations, || {
        let dirty = DirtyColumns::between(state, work1);
        render_dirty(work1, dirty);
    });
    let unchanged_us = avg_us(iterations, || {
        black_box(DirtyColumns::between(state, state));
    });
    let clock_plan_us = avg_us(iterations, || {
        black_box(DirtyColumns::between(state, clock));
    });
    let clock_render_us = avg_us(iterations, || render_dirty(clock, clock_dirty));
    println!(
        "host_timing_release={} iterations={} full_frame_us={:.2} plan_us={:.2} dirty_render_us={:.2} plan_plus_dirty_us={:.2} unchanged_plan_us={:.3} clock_plan_us={:.2} clock_render_us={:.2}",
        !cfg!(debug_assertions),
        iterations,
        full_us,
        plan_us,
        dirty_render_us,
        partial_total_us,
        unchanged_us,
        clock_plan_us,
        clock_render_us
    );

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
        true,
        work,
    );
    let office_same = ViewState::new(
        data(
            "140023122026",
            "20.73",
            "44.10",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        true,
        work,
    );
    let office_clock = ViewState::new(
        data(
            "140123122026",
            "20.73",
            "44.10",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        true,
        work,
    );
    let office_temp = ViewState::new(
        data(
            "140023122026",
            "20.83",
            "44.10",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        true,
        work,
    );
    let office_hum = ViewState::new(
        data(
            "140023122026",
            "20.73",
            "44.20",
            "n",
            false,
            "281.68",
            "148.27",
        ),
        true,
        work,
    );
    let office_wan = ViewState::new(
        data(
            "140023122026",
            "20.73",
            "44.10",
            "n",
            false,
            "281.78",
            "148.38",
        ),
        true,
        work,
    );
    assert_eq!(
        DirtyColumns::between(office, office_same),
        DirtyColumns::EMPTY
    );
    let office_clock_dirty = report("office_clock_tick", office, office_clock);
    let office_temp_dirty = report("office_temp_tick", office, office_temp);
    let office_hum_dirty = report("office_humidity_tick", office, office_hum);
    let office_wan_dirty = report("office_wan_tick", office, office_wan);
    assert!(office_clock_dirty.bytes() < screen::FRAME_BYTES);
    assert!(office_temp_dirty.bytes() < screen::FRAME_BYTES);
    assert!(office_hum_dirty.bytes() < screen::FRAME_BYTES);
    assert!(office_wan_dirty.bytes() < screen::FRAME_BYTES);

    let mut sensor_profile = WidgetProfile::default();
    sensor_profile.set(
        2,
        WidgetSlot::sensor(b"20.7", "C", WidgetIcon::Thermo, b"ROOM", false),
    );
    let sensor_state = ViewState::with_widgets(office.data, true, work, sensor_profile);
    let sensor_dirty = report("widget_slot2_sensor_vs_default", office, sensor_state);
    assert!(sensor_dirty.columns() > 0);
    assert!(sensor_dirty.bytes() < screen::FRAME_BYTES);
    assert!(
        (0..screen::FRAME_COLUMNS)
            .filter(|&x| sensor_dirty.is_dirty(x))
            .all(|x| (400..480).contains(&x))
    );

    let mut alert_profile = sensor_profile;
    alert_profile.slots[2].alert = true;
    let alert_state = ViewState::with_widgets(office.data, true, work, alert_profile);
    let alert_dirty = report("widget_slot2_alert_toggle", sensor_state, alert_state);
    assert!(alert_dirty.columns() > 0);
    assert!(alert_dirty.bytes() < screen::FRAME_BYTES);

    let mut disabled_profile = WidgetProfile::default();
    disabled_profile.slots[1].enabled = false;
    let disabled_state = ViewState::with_widgets(office.data, true, work, disabled_profile);
    let weather = esp_cat::widgets_v2::parse_segment("1=calendar:WXR-3_BERLIN")
        .unwrap()
        .screen_profile();
    let weather_state = ViewState::with_widgets(office.data, true, work, weather);
    let disabled_dirty = report("widget_slot1_disabled", weather_state, disabled_state);
    assert!(
        (0..screen::FRAME_COLUMNS)
            .filter(|&x| disabled_dirty.is_dirty(x))
            .all(|x| (206..400).contains(&x))
    );
    assert!(disabled_dirty.columns() > 0);
    assert!(disabled_dirty.bytes() < screen::FRAME_BYTES);

    let mut clock_profile = WidgetProfile::default();
    clock_profile.slots[0].enabled = false;
    clock_profile.set(2, WidgetSlot::enabled(WidgetKind::Clock));
    let clock_a = ViewState::with_widgets(office.data, true, work, clock_profile);
    let clock_b = ViewState::with_widgets(office_clock.data, true, work, clock_profile);
    let clock_widget_dirty = report("widget_clock_swapped_slot2_tick", clock_a, clock_b);
    assert!(clock_widget_dirty.columns() > 0);
    assert!(clock_widget_dirty.bytes() < screen::FRAME_BYTES);
    assert!(
        (0..screen::FRAME_COLUMNS)
            .filter(|&x| clock_widget_dirty.is_dirty(x))
            .all(|x| (400..480).contains(&x))
    );

    let custom_iterations: u32 = if cfg!(debug_assertions) { 10 } else { 100 };
    let custom_full_us = avg_us(custom_iterations, || render_full_widgets(sensor_state));
    let custom_plan_us = avg_us(custom_iterations, || {
        black_box(DirtyColumns::between(office, sensor_state));
    });
    let custom_partial_us = avg_us(custom_iterations, || {
        let dirty = DirtyColumns::between(office, sensor_state);
        render_dirty(sensor_state, dirty);
    });
    println!(
        "host_widget_timing_release={} iterations={} full_widget_us={:.2} plan_us={:.2} plan_plus_dirty_us={:.2}",
        !cfg!(debug_assertions),
        custom_iterations,
        custom_full_us,
        custom_plan_us,
        custom_partial_us
    );
}

#[test]
fn perf_sample() {
    use esp_cat::state::visitor::Format;
    let mut before = ViewState::new(base(), true, Id::Work.rest());
    before.data.epoch_ms = 1_000;
    before.data.holiday_mode = true;
    let mut after = before;
    after.data.advance_seconds(1);
    let iterations = if cfg!(debug_assertions) { 2 } else { 1000 };
    let tick = avg_us(iterations, || {
        black_box(DirtyColumns::between_refs(
            black_box(&before),
            black_box(&after),
        ));
    });
    let pixels = std::array::from_fn::<_, { Format::DeltaReplay.bytes() }, _>(|i| (i * 37) as u8);
    let mut out = [0; 320];
    let mut cache = [0; 12];
    let video = avg_us(iterations, || {
        for x in 228..468 {
            screen::video_column(
                black_box(&pixels),
                Format::DeltaReplay,
                x,
                &mut out,
                &mut cache,
            );
            black_box(&out);
        }
    });
    println!("perf_sample tick={tick:.3} video={video:.3}");
}

#[test]
fn room_updates() {
    let mut d = base();
    d.room = Some(state::Room {
        theme: state::Theme::Mountains,
        phase: 1,
        weather: state::Weather::Clear,
        warning: 0,
        pollen: 0,
    });
    d.epoch_ms = 1_000;
    d.active = true;
    let mut timer = state::Timer::default();
    timer.sync(&mut d, 1_000);
    let meeting = ViewState::dashboard(d, false, Id::Meeting.rest());
    timer.tick(&mut d, 2_000);
    d.advance_seconds(1);
    let second = ViewState::dashboard(d, false, Id::Meeting.rest());
    d.active = false;
    let work = ViewState::dashboard(d, false, Id::Work.rest());
    let mut blink = work;
    blink.data.advance_seconds(1);
    blink.frame.index = 1;
    let mut climate = work;
    climate.data.climate[0] = *b"  22,8";
    for (name, from, to) in [
        ("meeting", meeting, second),
        ("blink_clock", work, blink),
        ("climate", work, climate),
    ] {
        let iterations = if cfg!(debug_assertions) { 2 } else { 300 };
        let plan = || DirtyColumns::between_refs(black_box(&from), black_box(&to));
        let planning = avg_us(iterations, || {
            black_box(plan());
        });
        let window = plan().single_window().unwrap();
        let bytes = (window.end - window.start) * screen::STRIP_BYTES;
        let render = avg_us(iterations, || {
            let mut strip = [[0u16; 320]; 6];
            let mut cache = [[usize::MAX; 12]; 6];
            let span = plan().single_window().unwrap();
            for index in span.start..span.end {
                for (i, col) in strip.iter_mut().enumerate() {
                    screen::column_widgets(
                        &to.data,
                        to.day,
                        index * 6 + i,
                        col,
                        &mut cache[i],
                        to.frame,
                        &to.widgets,
                    );
                }
                black_box(&strip);
            }
        });
        println!("room={name} plan_us={planning:.3} plan_render_us={render:.3} bytes={bytes}");
    }
}

#[test]
fn buffered_room_updates() {
    let mut d = base();
    d.room = Some(state::Room {
        theme: state::Theme::Mountains,
        phase: 1,
        weather: state::Weather::Clear,
        warning: 0,
        pollen: 0,
    });
    let mut view = ViewState::dashboard(d, false, Id::Work.rest());
    let mut pet = screen::LivePet::EMPTY;
    let mut pixels = vec![0; screen::FRAME_BYTES / 2];
    let composition = esp_cat::animation::Composition::base();
    let mut requested = 0;
    let mut bytes = 0;
    let mut frames = 0;
    let start = Instant::now();
    for i in 0..100 {
        let prev = view;
        view.frame.index = i % 2;
        let mut dirty = if i == 0 {
            DirtyColumns::all()
        } else {
            DirtyColumns::between_refs(&prev, &view)
        };
        pet.prepare(&view, Some(&composition), &mut dirty);
        requested += dirty.columns();
        let sent = pet.update_room(&view, dirty, &mut pixels, &mut [0; 320], false);
        if let Some(span) = sent.single_window() {
            bytes += (span.end - span.start) * screen::STRIP_BYTES;
            frames += 1;
        }
    }
    assert_eq!(frames, 1);
    println!(
        "buffered_room columns={requested} full_bytes={} partial_bytes={bytes} us={}",
        frames * screen::FRAME_BYTES,
        start.elapsed().as_micros()
    );
}
