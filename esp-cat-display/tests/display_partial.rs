use esp_cat::pet::{ALL, Frame, Id};
use esp_cat::screen::{
    self, CacheStats, DirtyColumns, SLOT_RECTS, ViewState, WidgetIcon, WidgetKind, WidgetProfile,
    WidgetSlot, WidgetText,
};
use esp_cat::state::{self, Data};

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

fn base_data() -> Data {
    data("140023122026", "21.77", "42.61", "n", false, "34.3", "7.8")
}

fn work() -> Frame {
    Frame {
        id: Id::Work,
        index: 0,
    }
}

fn column_pixels(data: &Data, day: bool, x: usize, frame: Frame) -> [u16; 320] {
    let mut out = [0u16; 320];
    screen::column(data, day, x, &mut out, &mut [usize::MAX; 12], frame);
    out
}

fn full_pixels(state: ViewState) -> Vec<u16> {
    let mut out = vec![0u16; screen::FRAME_COLUMNS * screen::FRAME_HEIGHT];
    for x in 0..screen::FRAME_COLUMNS {
        let col = column_pixels(&state.data, state.day, x, state.frame);
        out[x * screen::FRAME_HEIGHT..(x + 1) * screen::FRAME_HEIGHT].copy_from_slice(&col);
    }
    out
}

fn full_widget_pixels(state: ViewState) -> Vec<u16> {
    let mut out = vec![0u16; screen::FRAME_COLUMNS * screen::FRAME_HEIGHT];
    for x in 0..screen::FRAME_COLUMNS {
        let mut col = [0u16; 320];
        screen::column_widgets(
            &state.data,
            state.day,
            x,
            &mut col,
            &mut [usize::MAX; 12],
            state.frame,
            &state.widgets,
        );
        out[x * screen::FRAME_HEIGHT..(x + 1) * screen::FRAME_HEIGHT].copy_from_slice(&col);
    }
    out
}

fn changed_column_indices(a: &[u16], b: &[u16]) -> Vec<usize> {
    (0..screen::FRAME_COLUMNS)
        .filter(|&x| {
            a[x * screen::FRAME_HEIGHT..(x + 1) * screen::FRAME_HEIGHT]
                != b[x * screen::FRAME_HEIGHT..(x + 1) * screen::FRAME_HEIGHT]
        })
        .collect()
}

fn apply_partial(buf: &mut [u16], prev: ViewState, next: ViewState) -> DirtyColumns {
    let dirty = DirtyColumns::between(prev, next);
    repaint_ranges(buf, &next, dirty.strip_ranges());
    dirty
}

fn repaint_ranges(
    buf: &mut [u16],
    next: &ViewState,
    ranges: impl IntoIterator<Item = screen::DirtyRange>,
) {
    let mut strip = [[0u16; 320]; 6];
    let mut cache = [[usize::MAX; 12]; 6];
    for range in ranges {
        for strip_index in range.start..range.end {
            let start = strip_index * screen::STRIP_COLUMNS;
            for i in 0..screen::STRIP_COLUMNS {
                screen::column_widgets(
                    &next.data,
                    next.day,
                    start + i,
                    &mut strip[i],
                    &mut cache[i],
                    next.frame,
                    &next.widgets,
                );
            }
            for (i, column) in strip.iter().enumerate() {
                let x = start + i;
                buf[x * screen::FRAME_HEIGHT..(x + 1) * screen::FRAME_HEIGHT]
                    .copy_from_slice(column);
            }
        }
    }
}

fn dirty_columns(prev: ViewState, next: ViewState) -> Vec<usize> {
    let dirty = DirtyColumns::between(prev, next);
    (0..screen::FRAME_COLUMNS)
        .filter(|&x| dirty.is_dirty(x))
        .collect()
}

fn check_ranges(dirty: &DirtyColumns) {
    let mut column_total = 0;
    let mut last = 0;
    for range in dirty.column_ranges() {
        assert!(range.start < range.end);
        assert!(range.end <= screen::FRAME_COLUMNS);
        assert!(range.start >= last);
        column_total += range.end - range.start;
        last = range.end;
    }
    assert_eq!(column_total, dirty.columns());
    let mut strip_total = 0;
    let mut last = 0;
    for range in dirty.strip_ranges() {
        assert!(range.start < range.end);
        assert!(range.end <= screen::FRAME_STRIPS);
        assert!(range.start >= last);
        strip_total += range.end - range.start;
        last = range.end;
    }
    assert_eq!(strip_total, dirty.strips());
    assert_eq!(dirty.bytes(), dirty.strips() * screen::STRIP_BYTES);
}

#[test]
fn unchanged_frame_has_zero_transfer() {
    let d = base_data();
    let state = ViewState::new(d, true, work());
    let empty = DirtyColumns::between(state, state);
    assert_eq!(empty, DirtyColumns::EMPTY);
    assert_eq!(empty.columns(), 0);
    assert_eq!(empty.strips(), 0);
    assert_eq!(empty.bytes(), 0);
    assert_eq!(empty.column_ranges().count(), 0);
    assert_eq!(empty.strip_ranges().count(), 0);
    assert!(!empty.is_dirty(0));
    assert!(!empty.is_dirty(479));

    let all = DirtyColumns::all();
    assert_eq!(all.columns(), 480);
    assert_eq!(all.strips(), 80);
    assert_eq!(all.bytes(), 307200);
    let mut buf = full_pixels(state);
    let updated = apply_partial(&mut buf, state, state);
    assert_eq!(updated, DirtyColumns::EMPTY);
    assert_eq!(buf, full_pixels(state));
}

#[test]
fn dirty_columns_match_changed_regions() {
    let d = base_data();
    let day = true;
    let state = ViewState::new(d, day, work());

    let work1 = ViewState::new(
        d,
        day,
        Frame {
            id: Id::Work,
            index: 1,
        },
    );
    let cat = dirty_columns(state, work1);
    assert!(!cat.is_empty());
    assert!(cat.iter().all(|&x| (32..272).contains(&x)));
    let cat_dirty = DirtyColumns::between(state, work1);
    check_ranges(&cat_dirty);
    assert!(cat_dirty.strips() < screen::FRAME_STRIPS);
    assert!(cat_dirty.bytes() < screen::FRAME_BYTES);

    let clock = ViewState::new(
        data("140123122026", "21.77", "42.61", "n", false, "34.3", "7.8"),
        day,
        work(),
    );
    let clock_cols = dirty_columns(state, clock);
    assert!(!clock_cols.is_empty());
    assert!(clock_cols.iter().all(|&x| (16..76).contains(&x)));
    let clock_dirty = DirtyColumns::between(state, clock);
    check_ranges(&clock_dirty);
    assert!(clock_dirty.bytes() < screen::FRAME_BYTES);

    let temp = ViewState::new(
        data("140023122026", "22.77", "42.61", "n", false, "34.3", "7.8"),
        day,
        work(),
    );
    let temp_cols = dirty_columns(state, temp);
    assert!(!temp_cols.is_empty());
    assert!(temp_cols.iter().all(|&x| x < 120));
    let temp_dirty = DirtyColumns::between(state, temp);
    check_ranges(&temp_dirty);
    assert_eq!(temp_dirty.strips(), 2);

    let hum = ViewState::new(
        data("140023122026", "21.77", "40.61", "n", false, "34.3", "7.8"),
        day,
        work(),
    );
    let hum_cols = dirty_columns(state, hum);
    assert!(!hum_cols.is_empty());
    assert!(hum_cols.iter().all(|&x| (120..232).contains(&x)));

    let wan = ViewState::new(
        data("140023122026", "21.77", "42.61", "n", false, "40.3", "7.8"),
        day,
        work(),
    );
    let wan_cols = dirty_columns(state, wan);
    assert!(!wan_cols.is_empty());
    assert!(wan_cols.iter().all(|&x| (232..480).contains(&x)));

    let meeting = ViewState::new(
        data("140023122026", "21.77", "42.61", "n", true, "34.3", "7.8"),
        day,
        work(),
    );
    let meeting_cols = dirty_columns(state, meeting);
    assert!(meeting_cols.len() > 100);
    assert!(meeting_cols.iter().any(|&x| (312..416).contains(&x)));
    let meeting_dirty = DirtyColumns::between(state, meeting);
    check_ranges(&meeting_dirty);

    let meeting_frame = ViewState::new(
        data("140023122026", "21.77", "42.61", "n", false, "34.3", "7.8"),
        day,
        Frame {
            id: Id::Meeting,
            index: 0,
        },
    );
    let meeting_clip = dirty_columns(state, meeting_frame);
    assert!(!meeting_clip.is_empty());
    assert!(meeting_clip.iter().all(|&x| (32..272).contains(&x)));

    let gain_data = data(
        "140023122026",
        "21.77",
        "42.61",
        "q3-12732-24",
        false,
        "34.3",
        "7.8",
    );
    let gain_a = ViewState::new(
        d,
        day,
        Frame {
            id: Id::Gain,
            index: 0,
        },
    );
    let gain_b = ViewState::new(
        gain_data,
        day,
        Frame {
            id: Id::Gain,
            index: 0,
        },
    );
    let gain_cols = dirty_columns(gain_a, gain_b);
    assert!(!gain_cols.is_empty());
    assert!(gain_cols.iter().all(|&x| (32..272).contains(&x)));
    let gain_dirty = DirtyColumns::between(gain_a, gain_b);
    check_ranges(&gain_dirty);

    let night = ViewState::new(d, false, work());
    let night_dirty = DirtyColumns::between(state, night);
    assert_eq!(night_dirty.columns(), 480);
    assert_eq!(night_dirty.strips(), 80);
    assert_eq!(night_dirty.bytes(), 307200);
    check_ranges(&night_dirty);
}

#[test]
fn signatures_match_pixel_equality() {
    let d = base_data();
    let states = [
        ViewState::new(d, true, work()),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Work,
                index: 1,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Coffee,
                index: 0,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::ReactHappy,
                index: 1,
            },
        ),
        ViewState::new(d, false, work()),
    ];
    for pair in states.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let dirty = DirtyColumns::between(a, b);
        for x in 0..screen::FRAME_COLUMNS {
            let same_sig = screen::column_signature(&a.data, a.day, x, a.frame)
                == screen::column_signature(&b.data, b.day, x, b.frame);
            let same_px = column_pixels(&a.data, a.day, x, a.frame)
                == column_pixels(&b.data, b.day, x, b.frame);
            assert_eq!(same_sig, same_px, "column {x}");
            assert_eq!(dirty.is_dirty(x), !same_px, "dirty column {x}");
        }
    }
    for &id in ALL {
        if id.spec().frames < 2 {
            continue;
        }
        let a = Frame { id, index: 0 };
        let b = Frame { id, index: 1 };
        for x in 0..screen::FRAME_COLUMNS {
            let same_sig = screen::column_signature(&d, true, x, a)
                == screen::column_signature(&d, true, x, b);
            let same_px = column_pixels(&d, true, x, a) == column_pixels(&d, true, x, b);
            assert_eq!(same_sig, same_px, "clip {id:?} column {x}");
        }
    }
}

#[test]
fn partial_repaint_matches_full_render() {
    let d = base_data();
    let mut buf = full_pixels(ViewState::new(d, true, work()));
    let mut prev = ViewState::new(d, true, work());
    let sequence = [
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Work,
                index: 1,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Work,
                index: 2,
            },
        ),
        ViewState::new(
            data("140123122026", "21.77", "42.61", "n", false, "34.3", "7.8"),
            true,
            Frame {
                id: Id::Work,
                index: 2,
            },
        ),
        ViewState::new(
            data("140123122026", "22.77", "40.61", "n", false, "40.3", "8.8"),
            true,
            Frame {
                id: Id::Work,
                index: 2,
            },
        ),
        ViewState::new(
            data("140123122026", "22.77", "40.61", "n", true, "40.3", "8.8"),
            true,
            Frame {
                id: Id::Meeting,
                index: 0,
            },
        ),
        ViewState::new(
            data("140123122026", "22.77", "40.61", "n", true, "40.3", "8.8"),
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
                id: Id::Coffee,
                index: 0,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::ReactHappy,
                index: 1,
            },
        ),
        ViewState::new(
            data(
                "140023122026",
                "21.77",
                "42.61",
                "q3-12732-24",
                false,
                "34.3",
                "7.8",
            ),
            true,
            Frame {
                id: Id::Gain,
                index: 0,
            },
        ),
        ViewState::new(
            d,
            false,
            Frame {
                id: Id::Work,
                index: 0,
            },
        ),
        ViewState::new(
            d,
            true,
            Frame {
                id: Id::Work,
                index: 0,
            },
        ),
    ];
    for next in sequence {
        let dirty = apply_partial(&mut buf, prev, next);
        check_ranges(&dirty);
        assert_eq!(buf, full_pixels(next));
        prev = next;
    }
    for &id in ALL {
        let next = ViewState::new(d, true, Frame { id, index: 0 });
        let dirty = apply_partial(&mut buf, prev, next);
        check_ranges(&dirty);
        assert_eq!(buf, full_pixels(next), "clip {id:?}");
        prev = next;
    }
}

#[test]
fn cached_partial_columns_match_fresh_decode() {
    let d = base_data();
    let frame = Frame {
        id: Id::Work,
        index: 1,
    };
    let mut cache = [[usize::MAX; 12]; 6];
    let mut strip = [[0u16; 320]; 6];
    let mut stats = CacheStats::default();
    for x in 0..screen::FRAME_COLUMNS {
        let slot = x % 6;
        let s =
            screen::column_with_cache_stats(&d, true, x, &mut strip[slot], &mut cache[slot], frame);
        stats.hits += s.hits;
        stats.misses += s.misses;
        assert_eq!(strip[slot], column_pixels(&d, true, x, frame), "column {x}");
    }
    assert!(stats.misses > 0);
    assert!(stats.hits + stats.misses > 0);
    let one =
        screen::column_with_cache_stats(&d, true, 0, &mut strip[0], &mut [usize::MAX; 12], frame);
    assert!(one.misses > 0);
    assert_eq!(one.hits, 0);
}

#[test]
fn window_and_range_bounds() {
    assert_eq!(screen::window_bytes(0, 319), [0, 0, 1, 63]);
    assert_eq!(screen::window_bytes(0, 479), [0, 0, 1, 223]);
    assert_eq!(screen::window_bytes(12, 17), [0, 12, 0, 17]);
    assert_eq!(screen::window_bytes(0, 0), [0, 0, 0, 0]);
    assert_eq!(screen::window_bytes(479, 479), [1, 223, 1, 223]);
    let all = DirtyColumns::all();
    assert!(!all.is_dirty(screen::FRAME_COLUMNS));
    assert!(!all.is_dirty(usize::MAX));
    assert_eq!(
        all.strip_ranges().collect::<Vec<_>>(),
        vec![screen::DirtyRange { start: 0, end: 80 }]
    );
    assert_eq!(
        all.column_ranges().collect::<Vec<_>>(),
        vec![screen::DirtyRange { start: 0, end: 480 }]
    );
}

#[path = "display_partial/widgets.rs"]
mod widgets;

fn single_window(dirty: DirtyColumns) -> Option<screen::DirtyRange> {
    let mut ranges = dirty.strip_ranges();
    let first = ranges.next()?;
    let end = ranges.last().unwrap_or(first).end;
    Some(screen::DirtyRange {
        start: first.start / 2 * 2,
        end: end.next_multiple_of(2),
    })
}

#[test]
fn single_window_replays_every_animation_frame() {
    assert_eq!(single_window(DirtyColumns::EMPTY), None);
    assert_eq!(
        single_window(DirtyColumns::all()),
        Some(screen::DirtyRange {
            start: 0,
            end: screen::FRAME_STRIPS
        })
    );
    let d = base_data();
    let mut prev = ViewState::new(d, true, work());
    let mut pixels = full_widget_pixels(prev);
    for day in [true, false] {
        for &id in ALL {
            for index in 0..id.spec().frames {
                let next = ViewState::new(d, day, Frame { id, index });
                let dirty = DirtyColumns::between_refs(&prev, &next);
                let window = single_window(dirty);
                if let Some(range) = window {
                    assert!(range.start < range.end && range.end <= screen::FRAME_STRIPS);
                    let bytes = (range.end - range.start) * screen::STRIP_BYTES;
                    assert!(bytes >= dirty.bytes());
                    if id == Id::Work && index == 1 {
                        println!("Work 0 to 1: {bytes} bytes in a single window");
                        assert!(bytes <= screen::FRAME_BYTES / 5);
                    }
                }
                repaint_ranges(&mut pixels, &next, window);
                assert!(
                    pixels == full_widget_pixels(next),
                    "mismatch at {id:?} frame {index} day={day}"
                );
                prev = next;
            }
        }
    }
}

#[path = "display_partial/visitor.rs"]
mod visitor;
