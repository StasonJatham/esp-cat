use super::*;
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};

static WIFI_BARS: AtomicU8 = AtomicU8::new(0);

pub fn set_wifi_rssi(dbm: i8) -> bool {
    let bars = match dbm {
        i8::MIN | 0.. => 0,
        -55.. => 4,
        -67.. => 3,
        -75.. => 2,
        _ => 1,
    };
    WIFI_BARS.swap(bars, Relaxed) != bars
}

const MASK_WORDS: usize = FRAME_COLUMNS.div_ceil(64);
const FULL_LAST: u64 = if FRAME_COLUMNS.is_multiple_of(64) {
    u64::MAX
} else {
    (1u64 << (FRAME_COLUMNS % 64)) - 1
};
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ViewState {
    pub data: Data,
    pub day: bool,
    pub frame: Frame,
    pub widgets: WidgetProfile,
    pub quiet_bell: Bell,
}
impl ViewState {
    pub fn dashboard(mut data: Data, day: bool, frame: Frame) -> Self {
        let frame = if data.active && frame.id != Id::Meeting {
            Id::Meeting.rest()
        } else {
            frame
        };
        let mut widgets = data.widgets.screen_profile();
        let clock = &mut widgets.slots[0];
        if clock.enabled && clock.kind == WidgetKind::Clock {
            if let [a, b, c, d] = *clock.text.as_bytes() {
                data.clock = [a, b, b':', c, d];
            }
            *clock = DEFAULT_WIDGET_PROFILE.slots[0];
        }
        let calendar = &mut widgets.slots[1];
        if data.widgets.active
            && calendar.enabled
            && calendar.kind == WidgetKind::Calendar
            && calendar.text.is_empty()
        {
            calendar.text = WidgetText::new(&data.date);
        }
        for (i, slot) in widgets.slots.iter_mut().enumerate() {
            if slot.enabled && slot.kind == WidgetKind::RoomStatus {
                if i == 2 && slot.text.as_bytes().eq_ignore_ascii_case(b"BUERO") {
                    *slot = DEFAULT_WIDGET_PROFILE.slots[2];
                } else if slot.text.as_bytes() == WIFI_RSSI {
                    slot.value = WidgetText::new(&[b'0' + WIFI_BARS.load(Relaxed)]);
                }
            }
        }
        for (i, (icon, unit, limit)) in [
            (WidgetIcon::Thermo, "C", 99.9),
            (WidgetIcon::Drop, "pct", 100.0),
            (WidgetIcon::Down, "mbit", 9999.9),
            (WidgetIcon::Up, "mbit", 9999.9),
        ]
        .into_iter()
        .enumerate()
        {
            let single = wide(&widgets, 5 + i);
            let slot = &mut widgets.slots[5 + i];
            if slot.enabled
                && slot.kind == WidgetKind::Sensor
                && (slot.label.is_empty()
                    || slot.label.as_bytes()
                        == [b"ROOM_TMP".as_slice(), b"HUMIDITY", b"WAN_DOWN", b"WAN_UP"][i])
                && !single
                && slot.icon == icon
                && slot.unit.as_bytes() == unit.as_bytes()
            {
                let raw = data.widgets.slots[5 + i].sensor.value_text.as_str();
                let digits = crate::state::value(raw, limit);
                if i < 2 {
                    data.climate[i] = digits;
                } else {
                    data.wan[i - 2] = digits;
                }
                let alert = slot.alert;
                *slot = DEFAULT_WIDGET_PROFILE.slots[5 + i];
                slot.alert = alert;
            }
        }
        if (!data.online || data.internet_down)
            && !(7..9).any(|i| slot_custom(&data, i, &widgets.slots[i]))
        {
            for (slot, text) in widgets.slots[7..]
                .iter_mut()
                .zip([b"INTERNET".as_slice(), b"WIDE"])
            {
                *slot = WidgetSlot::enabled(WidgetKind::Calendar);
                slot.text = WidgetText::new(text);
            }
        }
        Self::with_widgets(data, day, frame, widgets)
    }
    pub const fn new(data: Data, day: bool, frame: Frame) -> Self {
        Self {
            data,
            day,
            frame,
            quiet_bell: Bell::Off,
            widgets: WidgetProfile::new(),
        }
    }
    pub const fn with_widgets(data: Data, day: bool, frame: Frame, widgets: WidgetProfile) -> Self {
        Self {
            data,
            day,
            frame,
            quiet_bell: Bell::Off,
            widgets,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirtyColumns {
    bits: [u64; MASK_WORDS],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirtyRange {
    pub start: usize,
    pub end: usize,
}
pub struct DirtyRanges {
    mask: DirtyColumns,
    next: usize,
    strip: bool,
}
impl Iterator for DirtyRanges {
    type Item = DirtyRange;
    fn next(&mut self) -> Option<DirtyRange> {
        let limit = if self.strip {
            FRAME_STRIPS
        } else {
            FRAME_COLUMNS
        };
        let mask = self.mask;
        let strip = self.strip;
        let dirty = |i: usize| {
            if strip {
                mask.strip_dirty(i)
            } else {
                mask.is_dirty(i)
            }
        };
        loop {
            let start = self.next;
            if start >= limit {
                return None;
            }
            if !dirty(start) {
                self.next = start + 1;
                continue;
            }
            let mut end = start + 1;
            while end < limit && dirty(end) {
                end += 1;
            }
            self.next = end;
            return Some(DirtyRange { start, end });
        }
    }
}
impl DirtyColumns {
    pub const EMPTY: Self = Self {
        bits: [0; MASK_WORDS],
    };
    pub const fn all() -> Self {
        let mut bits = [u64::MAX; MASK_WORDS];
        bits[MASK_WORDS - 1] = FULL_LAST;
        Self { bits }
    }
    pub fn between(prev: ViewState, next: ViewState) -> Self {
        Self::between_refs(&prev, &next)
    }

    pub fn between_refs(prev: &ViewState, next: &ViewState) -> Self {
        Self::transfer(prev, next, false)
    }

    pub fn transfer(prev: &ViewState, next: &ViewState, full: bool) -> Self {
        if let Some(changes) = room::dirty(prev, next, full) {
            return changes;
        }
        let same_content = prev.day == next.day && prev.data == next.data;
        let same_dashboard = same_content && prev.widgets == next.widgets;
        if same_content && prev.frame == next.frame {
            if same_dashboard {
                return Self::EMPTY;
            }
            let mut dirty = Self::EMPTY;
            for (i, rect) in SLOT_RECTS.iter().enumerate() {
                if prev.widgets.slots[i] != next.widgets.slots[i] {
                    let area = if i >= 5 && (wide(&prev.widgets, i) || wide(&next.widgets, i)) {
                        footer_rect(i)
                    } else {
                        *rect
                    };
                    for x in area.x..area.x_end() {
                        if !dirty.is_dirty(x) && !same_pixels(prev, next, x, true) {
                            if full {
                                return Self::all();
                            }
                            dirty.set(x);
                        }
                    }
                }
            }
            return dirty;
        }
        if prev.day == next.day
            && prev.frame == next.frame
            && prev.widgets == next.widgets
            && !slot_custom(&next.data, 0, &next.widgets.slots[0])
            && !next.widgets.slots[1..]
                .iter()
                .any(|w| w.enabled && w.kind == WidgetKind::Clock)
            && (Data {
                clock: next.data.clock,
                epoch_ms: next.data.epoch_ms,
                ..prev.data
            }) == next.data
        {
            return Self::clock_delta(&prev.data, &next.data, next.day, full);
        }
        let visitor = prev.frame.id.is_visitor() || next.frame.id.is_visitor();
        let moved_pet = same_dashboard
            && prev
                .widgets
                .slots
                .iter()
                .enumerate()
                .any(|(i, w)| i != 3 && w.enabled && w.kind == WidgetKind::Pet);
        if same_dashboard
            && !moved_pet
            && !visitor
            && !prev.frame.id.compact()
            && !next.frame.id.compact()
            && !slot_custom(&prev.data, 3, &prev.widgets.slots[3])
            && accessories(&prev.data, prev.frame) == [0; 3]
            && accessories(&next.data, next.frame) == [0; 3]
        {
            return Self::sprite_delta(prev.day, prev.frame, next.frame, full);
        }
        let mut dirty = Self::EMPTY;
        let both_default =
            prev.widgets == DEFAULT_WIDGET_PROFILE && next.widgets == DEFAULT_WIDGET_PROFILE;
        let range = if same_dashboard && !moved_pet {
            (if visitor { 21 } else { 32 })..272
        } else {
            0..FRAME_COLUMNS
        };
        for x in range {
            let overlay = !both_default
                && (custom_covers(&prev.data, &prev.widgets, x)
                    || custom_covers(&next.data, &next.widgets, x));
            let changed = if overlay {
                !same_pixels(prev, next, x, false)
            } else {
                column_signature(&prev.data, prev.day, x, prev.frame)
                    != column_signature(&next.data, next.day, x, next.frame)
            };
            if changed {
                if full {
                    return Self::all();
                }
                dirty.set(x);
            }
        }
        dirty
    }

    fn clock_delta(prev: &Data, next: &Data, day: bool, full: bool) -> Self {
        let mut dirty = Self::EMPTY;
        let a = clock_text(prev);
        let b = clock_text(next);
        for i in 0..a.len() {
            if a[i] == b[i] {
                continue;
            }
            for x in i * CLOCK.w..(i + 1) * CLOCK.w {
                if CLOCK.text(day, &a, x, false).id != CLOCK.text(day, &b, x, false).id {
                    if full {
                        return Self::all();
                    }
                    dirty.set(12 + x);
                }
            }
        }
        dirty
    }

    fn sprite_delta(day: bool, prev: Frame, next: Frame, full: bool) -> Self {
        let mut dirty = Self::EMPTY;
        let a = prev.sprite();
        let b = next.sprite();
        for part in SPRITE_PARTS {
            let left = part.band(day, a);
            let right = part.band(day, b);
            if core::ptr::eq(left, right) {
                continue;
            }
            if full {
                return Self::all();
            }
            for col in 0..48 {
                if left[col] != right[col] {
                    let start = 32 + col * 5;
                    for x in start..start + 5 {
                        dirty.set(x);
                    }
                }
            }
        }
        dirty
    }
    pub(super) fn set(&mut self, x: usize) {
        self.bits[x / 64] |= 1u64 << (x % 64);
    }
    pub fn is_dirty(&self, x: usize) -> bool {
        x < FRAME_COLUMNS && (self.bits[x / 64] >> (x % 64)) & 1 != 0
    }
    fn strip_dirty(&self, strip: usize) -> bool {
        if strip >= FRAME_STRIPS {
            return false;
        }
        let start = strip * STRIP_COLUMNS;
        (start..start + STRIP_COLUMNS).any(|x| self.is_dirty(x))
    }
    pub fn columns(&self) -> usize {
        self.bits.iter().map(|w| w.count_ones() as usize).sum()
    }
    pub fn strips(&self) -> usize {
        (0..FRAME_STRIPS).filter(|&s| self.strip_dirty(s)).count()
    }
    pub fn bytes(&self) -> usize {
        self.strips() * STRIP_BYTES
    }
    pub fn single_window(self) -> Option<DirtyRange> {
        let mut ranges = self.strip_ranges();
        let first = ranges.next()?;
        let end = ranges.last().unwrap_or(first).end;
        Some(DirtyRange {
            start: first.start / 2 * 2,
            end: end.next_multiple_of(2),
        })
    }

    pub fn column_ranges(&self) -> DirtyRanges {
        DirtyRanges {
            mask: *self,
            next: 0,
            strip: false,
        }
    }
    pub fn strip_ranges(&self) -> DirtyRanges {
        DirtyRanges {
            mask: *self,
            next: 0,
            strip: true,
        }
    }
}
pub fn window_bytes(start: usize, end: usize) -> [u8; 4] {
    let start = start as u16;
    let end = end as u16;
    [(start >> 8) as u8, start as u8, (end >> 8) as u8, end as u8]
}
pub(crate) fn seasonal_hat(d: &Data) -> u8 {
    if !d.holiday_mode || !d.online {
        return 0;
    }
    match d.date[..5] {
        [b'0', b'7'..=b'9', b'.', b'1', b'2'] | [b'1' | b'2', b'0'..=b'9', b'.', b'1', b'2'] => {
            SANTA_HAT
        }
        [b'3', b'0' | b'1', b'.', b'1', b'2'] | [b'0', b'1' | b'2', b'.', b'0', b'1'] => {
            crate::pet::art::Hat::Party as u8
        }
        _ => 0,
    }
}
fn weather_frame(d: &Data, mut frame: Frame) -> Frame {
    if matches!(frame.id, Id::Rain | Id::Snow | Id::Frost) && seasonal_hat(d) != 0 {
        frame.index |= 4;
    }
    frame
}
pub(super) fn accessories(d: &Data, frame: Frame) -> [u8; 3] {
    if d.active
        || frame.id == Id::Meeting
        || (!d.holiday_mode
            && d.accessories == [0; 3]
            && frame.id.spec().mode != crate::pet::Mode::React)
    {
        return [0; 3];
    }
    let defaults = ANCHORS[weather_frame(d, frame).sprite()].2;
    let reaction = frame.id.spec().mode == crate::pet::Mode::React;
    let mut ids = d.accessories;
    for (id, default) in ids.iter_mut().zip(defaults) {
        if reaction && *id == 0 {
            *id = default;
        } else if !reaction && *id == default {
            *id = 0;
        }
    }
    if ids[0] == 0 && defaults[0] == 0 && frame.id != Id::Christmas {
        ids[0] = seasonal_hat(d);
    }
    ids
}

pub fn column_signature(d: &Data, day: bool, x: usize, frame: Frame) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    if (32..272).contains(&x) && accessories(d, frame) != [0; 3] {
        return column_pixels_signature(d, day, x, frame, &DEFAULT_WIDGET_PROFILE);
    }
    compose(d, day, x, frame, |c| {
        for value in [c.id as u64, c.height as u64] {
            hash ^= value;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    });
    hash
}
pub fn column_signature_widgets(
    d: &Data,
    day: bool,
    x: usize,
    frame: Frame,
    widgets: &WidgetProfile,
) -> u64 {
    if room::selected(d, frame, widgets).is_some() || custom_covers(d, widgets, x) {
        column_pixels_signature(d, day, x, frame, widgets)
    } else {
        column_signature(d, day, x, frame)
    }
}
pub(super) const SPRITE_PARTS: [SpritePart; 6] = [FEET, TAIL, PAWS, FACE, EARS, TUFT];

fn same_pixels(a: &ViewState, b: &ViewState, x: usize, same_base: bool) -> bool {
    let render = |v: &ViewState, out: &mut [u16; FRAME_HEIGHT]| {
        column(&v.data, v.day, x, out, &mut [usize::MAX; 12], v.frame);
    };
    let mut left = [0; FRAME_HEIGHT];
    let mut right = [0; FRAME_HEIGHT];
    render(a, &mut left);
    if same_base {
        right.copy_from_slice(&left);
    } else {
        render(b, &mut right);
    }
    apply_widget_overlays(&a.data, a.day, x, &mut left, a.frame, &a.widgets);
    apply_widget_overlays(&b.data, b.day, x, &mut right, b.frame, &b.widgets);
    left == right
}

fn column_pixels_signature(
    d: &Data,
    day: bool,
    x: usize,
    frame: Frame,
    widgets: &WidgetProfile,
) -> u64 {
    let mut output = [0u16; FRAME_HEIGHT];
    let mut cache = [usize::MAX; 12];
    column_widgets(d, day, x, &mut output, &mut cache, frame, widgets);
    let mut hash = 0xcbf29ce484222325u64;
    for value in output {
        hash ^= value as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub hits: usize,
    pub misses: usize,
}
pub fn column(
    d: &Data,
    day: bool,
    x: usize,
    output: &mut [u16],
    cache: &mut [usize; 12],
    frame: Frame,
) {
    column_impl(d, day, x, output, cache, frame, |_| {});
}
pub fn column_widgets(
    d: &Data,
    day: bool,
    x: usize,
    output: &mut [u16],
    cache: &mut [usize; 12],
    frame: Frame,
    widgets: &WidgetProfile,
) {
    if let Some(scene) = room::selected(d, frame, widgets) {
        footer(d, false, x).decode(&mut output[12..44]);
        output[..2].fill(NIGHT_BG);
        widgets::footer_overlays(d, x, output, frame, widgets);
        room::render(scene, d, frame, widgets, x, output);
        cache.fill(usize::MAX);
        return;
    }
    column(d, day, x, output, cache, frame);
    if custom_covers(d, widgets, x) {
        apply_widget_overlays(d, day, x, output, frame, widgets);
        cache.fill(usize::MAX);
    }
}
pub fn column_with_cache_stats(
    d: &Data,
    day: bool,
    x: usize,
    output: &mut [u16],
    cache: &mut [usize; 12],
    frame: Frame,
) -> CacheStats {
    let mut stats = CacheStats::default();
    column_impl(d, day, x, output, cache, frame, |miss| {
        if miss {
            stats.misses += 1;
        } else {
            stats.hits += 1;
        }
    });
    stats
}
fn column_impl(
    d: &Data,
    day: bool,
    x: usize,
    output: &mut [u16],
    cache: &mut [usize; 12],
    frame: Frame,
    mut note: impl FnMut(bool),
) {
    let frame = weather_frame(d, frame);
    let mut used = 0;
    let mut slot = 0;
    compose(d, day, x, frame, |c| {
        if cache[slot] != c.id {
            c.decode(&mut output[used..used + c.height]);
            cache[slot] = c.id;
            note(true);
        } else {
            note(false);
        }
        slot += 1;
        used += c.height;
    });
    let parts = accessories(d, frame);
    if parts != [0; 3] && (32..272).contains(&x) {
        let (cx, cy, _) = ANCHORS[frame.sprite()];
        let (left, top, scale) = if frame.id.is_visitor() {
            (-4, 52, 5)
        } else if frame.id.compact() {
            (56, 104, 4)
        } else {
            (32, 52, 5)
        };
        let col = (x as i32 - left).div_euclid(scale) - cx as i32 + 20;
        if !(0..48).contains(&col) {
            return;
        }
        for layer in [1, 0, 2] {
            let id = parts[layer];
            if id == 0 {
                continue;
            }
            let i = ACCESSORY_START[layer] + id as usize * 48 + col as usize;
            if i >= ACCESSORY_START[layer + 1] {
                continue;
            }
            let start = ACCESSORY_COLS[i] as usize;
            let end = ACCESSORY_COLS[i + 1] as usize;
            let floor = if top == 104 { top } else { 40 };
            let mut anchor = i32::from(cy);
            if layer == 0 {
                anchor = anchor.max(HAT_HEADROOM[usize::from(id)] - (top - floor) / scale);
            }
            for &(dy, len, rgb) in &ACCESSORY_RUNS[start..end] {
                let y = top + scale * (anchor + i32::from(dy));
                let a = y.clamp(floor, 264) as usize;
                let b = (y + scale * len as i32).clamp(floor, 264) as usize;
                output[320 - b..320 - a].fill(rgb.to_be());
            }
            if start != end {
                cache.fill(usize::MAX);
            }
        }
    }
}
pub(super) fn clock_text(d: &Data) -> [u8; 8] {
    let [a, b, _, c, e] = d.clock;
    let sec = ((d.epoch_ms / 1000) % 60) as u8;
    if d.online {
        [a, b, b':', c, e, b':', b'0' + sec / 10, b'0' + sec % 10]
    } else {
        *b"--:--:--"
    }
}

pub(super) fn footer(d: &Data, day: bool, x: usize) -> Column {
    let (digits, anchor) = match x {
        0..120 => (&d.climate[0], 92usize),
        120..232 => (&d.climate[1], 198),
        232..324 => (&d.wan[0], 262),
        _ => (&d.wan[1], 342),
    };
    let first = digits.iter().position(|&b| b != b' ').unwrap_or(0);
    let width = (6 - first - (digits[5] == b' ') as usize) * 10;
    let left = if x < 232 { anchor - width } else { anchor };
    if (left..left + width).contains(&x) {
        RATE.text(day, &digits[first..], x - left, false)
    } else {
        FOOT.column(day, 0, x)
    }
}
fn compose(d: &Data, day: bool, x: usize, frame: Frame, mut write: impl FnMut(Column)) {
    let s = if d.active {
        2
    } else if !d.online || matches!(d.status, 0 | 5) {
        0
    } else {
        1
    };
    write(BASE.column(day, 0, x));
    write(footer(d, day, x));
    write(RIM.column(day, 0, x));
    let digit = Asset {
        start: DIGIT.start + s * 16 * 13,
        ..DIGIT
    };
    let visitor = frame.id.is_visitor();
    let bounds = if visitor { 21..236 } else { 32..272 };
    if bounds.contains(&x) {
        let p = frame.sprite();
        let u = if visitor { x + 4 } else { x - 32 };
        if frame.id.compact() {
            for part in [FEET, TAIL, PAWS, FACE, EARS] {
                write(if (24..216).contains(&u) {
                    part.column(day, p, (u - 24) / 4)
                } else {
                    part.column(day, p, 0)
                });
            }
            match (frame.id, d.mood) {
                (
                    Id::Gain | Id::Loss,
                    Mood::Quote {
                        label,
                        price,
                        change,
                        ..
                    },
                ) => {
                    let loss = frame.id == Id::Loss;
                    let delta = if loss { QUOTE_LOSS } else { QUOTE_GAIN };
                    let price = price.trim_ascii_start();
                    let change = change.trim_ascii_end();
                    let (asset, text, center) = if u < 122 {
                        (QUOTE_PRICE, price, 71)
                    } else {
                        (delta, change, 185)
                    };
                    let width = match text.len() {
                        8 => 12,
                        7 => 13,
                        _ => asset.w,
                    };
                    let offset = u.wrapping_sub(center - text.len() * width / 2);
                    write(if offset < text.len() * width {
                        let x = if width == asset.w {
                            offset
                        } else {
                            offset * asset.w / width
                        };
                        asset.text(day, text, x, true)
                    } else {
                        QUOTE_BOT.column(day, usize::from(loss), u)
                    });
                    write(quote::header(day, &label, u));
                }
                _ => write(BUBBLE.column(day, frame.id.bubble().unwrap_or(0), u)),
            }
        } else {
            for part in SPRITE_PARTS {
                write(part.column(day, p, u / 5));
            }
        }
    } else {
        write(EDGE.column(day, s, x));
        write(if (323..388).contains(&x) {
            digit.text(day, &d.total, x - 323, false)
        } else {
            TOTAL.column(day, s, x)
        });
        write(DIVIDER.column(day, s, x));
        write(if d.active && (312..416).contains(&x) {
            digit.text(day, &d.range[..8], x - 312, false)
        } else if !d.active && (293..436).contains(&x) {
            digit.text(day, &d.range, x - 293, false)
        } else {
            STATS.column(day, s, x)
        });
        write(LABELS.column(day, s, x));
        write(TITLE.column(day, s, x));
    }
    write(match x {
        12..100 => {
            let clock = clock_text(d);
            CLOCK.text(day, &clock, x - 12, false)
        }
        110..200 if d.online => {
            let mut date = d.date;
            date[2] = b'/';
            date[5] = b'/';
            DATE.text(day, &date, x - 110, false)
        }
        _ => TOP.column(day, d.online as usize, x),
    });
}

#[test]
fn holiday_hats_respect_dates_and_existing_headwear() {
    use crate::pet::art::Hat;
    let mut d = Data {
        online: true,
        holiday_mode: true,
        ..Data::OFF
    };
    let party = Hat::Party as u8;
    for (date, hat) in [
        (b"06.12.2026", 0),
        (b"07.12.2026", SANTA_HAT),
        (b"29.12.2026", SANTA_HAT),
        (b"30.12.2026", party),
        (b"31.12.2026", party),
        (b"01.01.2027", party),
        (b"02.01.2027", party),
        (b"03.01.2027", 0),
    ] {
        d.date = *date;
        assert_eq!(accessories(&d, Id::Work.rest())[0], hat);
    }
    for index in 0..Id::Sleep.spec().frames {
        let frame = Frame {
            id: Id::Sleep,
            index,
        };
        let pose = Id::Sleep.pose(usize::from(index));
        if pose.curl.is_some_and(|curl| curl >= 3) {
            let (x, y, _) = ANCHORS[frame.sprite()];
            assert_eq!(x, 11);
            assert_eq!(i32::from(y), pose.y + pose.breath + 3);
        }
    }
    d.date = *b"24.12.2026";
    for &id in crate::pet::ALL {
        for index in 0..id.spec().frames {
            let frame = Frame { id, index };
            if matches!(id, Id::Meeting | Id::Christmas | Id::Guard) {
                assert_eq!(accessories(&d, frame)[0], 0, "{id:?}");
            } else if ANCHORS[weather_frame(&d, frame).sprite()].2[0] == 0 {
                assert_eq!(accessories(&d, frame)[0], SANTA_HAT, "{id:?}");
            }
        }
    }
    d.accessories = [Hat::Crown as u8, 1, 1];
    assert_eq!(accessories(&d, Id::Work.rest()), d.accessories);
    d.accessories = [0; 3];
    d.holiday_mode = false;
    assert_eq!(accessories(&d, Id::Work.rest()), [0; 3]);
}
