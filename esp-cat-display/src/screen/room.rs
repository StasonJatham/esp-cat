use super::*;
use crate::state::{Room, Theme, Weather};

pub(super) const PANEL: u16 = rgb565(0x141f36);
const FOOTER: u16 = rgb565(0x0e192c);
pub(super) fn selected(data: &Data, frame: Frame, widgets: &WidgetProfile) -> Option<Room> {
    let room = data.room?;
    let slots = &widgets.slots;
    let header = slots[1].text.as_bytes();
    if !slots[..5]
        .iter()
        .zip(DEFAULT_WIDGET_PROFILE.slots)
        .all(|(s, d)| s.enabled && s.kind == d.kind)
        || !(header.is_empty() || header == data.date || header.starts_with(b"WX"))
        || !matches!(slots[2].text.as_bytes(), b"" | WIFI_RSSI)
    {
        return None;
    }
    if data.active || !frame.id.allows_idle() || room.theme == Theme::Sign {
        return Some(Room {
            warning: 0,
            pollen: 0,
            ..room
        });
    }
    Some(room)
}

pub(super) fn background(room: Room, data: &Data, frame: Frame, x: usize, out: &mut [u16]) {
    background_with_draft(room, data, x, out, storm::draft(frame));
}

pub(super) fn background_with_draft(
    room: Room,
    data: &Data,
    x: usize,
    out: &mut [u16],
    draft: i32,
) {
    Pass::default().paint(room, data, x, out, draft);
}

pub(super) struct Pass {
    line: [u16; 140],
    key: usize,
    pub live: core::ops::Range<usize>,
}
impl Default for Pass {
    fn default() -> Self {
        Self {
            line: [0; 140],
            key: usize::MAX,
            live: 0..0,
        }
    }
}
impl Pass {
    fn paint(&mut self, room: Room, data: &Data, x: usize, out: &mut [u16], draft: i32) {
        let tick = data.weather_tick;
        let x = storm::shake(room.warning, tick, x);
        if self.key != x / 2 {
            self.key = x / 2;
            paint_line(room, data, tick, x, draft, &mut self.line);
        }
        for (pair, &c) in out[40..320].chunks_exact_mut(2).zip(&self.line) {
            pair.fill(c);
        }
    }
}
fn paint_line(room: Room, data: &Data, tick: u8, x: usize, draft: i32, line: &mut [u16; 140]) {
    INTERIOR.column(false, 0, x / 2).decode(line);
    if x >= 228 {
        let id = usize::from(room.theme.alpine()) * 42
            + match room.warning {
                2 => 40,
                3 => 41,
                1 => usize::from(room.phase.min(4)) * 8 + 2,
                _ => usize::from(room.phase.min(4)) * 8 + weather::base(room.weather),
            };
        WINDOW
            .column(false, id, x / 2 - 114)
            .decode(&mut line[22..]);
        let pane = x / 2 - 114;
        if !(61..65).contains(&pane) {
            super::sky::paint(room, &data.date, pane, line);
            let mut bar = [0; 4];
            bar.copy_from_slice(&line[79..83]);
            if room.warning < 2 && (room.warning == 1 || room.weather.windy()) {
                storm::clouds(
                    pane,
                    usize::from(tick) * 6,
                    false,
                    room.theme.alpine(),
                    line,
                );
            }
            if room.warning < 2
                || matches!(room.weather, Weather::Hail | Weather::Snow | Weather::Sleet)
            {
                weather::paint(room.weather, tick, x / 2 - 114, line);
            }
            if room.warning != 0 {
                storm::gust(room, tick, x / 2 - 114, line);
            }
            if room.pollen > 0 && room.warning == 0 {
                pollen::drift(pane, tick, room.pollen, line);
            }
            line[79..83].copy_from_slice(&bar);
        }
        storm::lights(room, tick, x / 2 - 114, line, draft);
    }
}
pub(super) fn bars(widgets: &WidgetProfile) -> u8 {
    widgets.slots[2]
        .value
        .as_bytes()
        .first()
        .copied()
        .unwrap_or(b'0')
        .saturating_sub(b'0')
}
fn panel(d: &Data, x: usize, out: &mut [u16]) {
    if d.active {
        meeting_panel(d, x, out);
        return;
    }
    let mode = if !d.online || matches!(d.status, 0 | 5) {
        0
    } else {
        1
    };
    if d.idle.is_none() {
        ROOM_LABELS
            .column(false, mode, x)
            .decode(&mut out[116..228]);
    }
    let ink = rgb565(0xffedc2);
    if (16..200).contains(&x) {
        let i = (x - 16) / 23;
        let c = columns::clock_text(d)[i];
        draw_glyph_column(
            (out, x),
            SlotRect {
                x: 0,
                y: 0,
                w: 216,
                h: 56,
            },
            glyph(c),
            16 + 23 * i,
            18,
            4,
            ink,
        );
    }
    if d.online && (18..138).contains(&x) {
        let mut date = d.date;
        date[2] = b'/';
        date[5] = b'/';
        let dx = (x - 18) / 12 * DATE.w + ((x - 18) % 12).min(DATE.w - 1);
        DATE.text(false, &date, dx, false)
            .decode(&mut out[228..268]);
        for p in &mut out[228..268] {
            if *p == NIGHT_BG || (x - 18) % 12 >= DATE.w {
                *p = PANEL;
            }
        }
    }
    if let Some(info) = &d.idle {
        idle::panel(d, info, x, out);
        return;
    }
    for (bytes, right, center) in [(&d.range[..], 198, 157), (&d.total[..], 181, 191)] {
        let left = right - bytes.len() * RATE.w;
        if (left..right).contains(&x) {
            let mut line = [0; 32];
            RATE.text(false, bytes, x - left, false).decode(&mut line);
            for (dst, pixel) in out[304 - center..336 - center].iter_mut().zip(line) {
                if pixel != NIGHT_CARD {
                    *dst = pixel;
                }
            }
        }
    }
}

fn meeting_panel(d: &Data, x: usize, out: &mut [u16]) {
    ROOM_MEETING.column(false, 0, x).decode(&mut out[102..320]);
    if (69..205).contains(&x) {
        let i = (x - 69) / 17;
        draw_glyph_column(
            (out, x),
            SlotRect {
                x: 0,
                y: 0,
                w: 216,
                h: 218,
            },
            glyph(d.range[i]),
            69 + 17 * i,
            126,
            3,
            rgb565(0xffedc2),
        );
    }
    let mut date = d.date;
    date[2] = b'/';
    date[5] = b'/';
    let clock = columns::clock_text(d);
    for (bytes, left, center) in [
        (&d.total[..], 143, 163),
        (&clock[..], 13, 193),
        (&date[..], 113, 193),
    ] {
        if (left..left + bytes.len() * DATE.w).contains(&x) {
            let mut line = [0; 40];
            DATE.text(false, bytes, x - left, false).decode(&mut line);
            for (dst, pixel) in out[300 - center..340 - center].iter_mut().zip(line) {
                if pixel != NIGHT_BG {
                    *dst = pixel;
                }
            }
        }
    }
}

pub(super) fn weather_at(
    room: Room,
    widget: &WidgetSlot,
    x: usize,
    out: &mut [u16],
    rect: SlotRect,
    paper: u16,
) {
    if !(rect.x..rect.x_end()).contains(&x) || !widget.text.as_bytes().starts_with(b"WX") {
        return;
    }
    let mut text = widget.text;
    text.bytes[2] = match (room.phase, room.weather) {
        (4, Weather::Clear) => b'M',
        (_, Weather::Wind | Weather::OvercastWind) => b'C',
        (_, Weather::Sleet) => b'N',
        (_, Weather::Hail | Weather::Downpour) => b'R',
        (_, Weather::DryLightning) => b'L',
        (_, Weather::Exceptional) => b'T',
        (_, Weather::Unknown) => text.bytes[2],
        (_, other) => other as u8,
    };
    weather_column(out, x, false, text.as_bytes(), rect, paper);
}
pub(super) fn pet_rect(room: Room, frame: Frame) -> SlotRect {
    match room.theme {
        Theme::Office => {
            return SlotRect {
                x: 0,
                y: 48,
                w: 240,
                h: 224,
            };
        }
        Theme::Retreat if !frame.id.is_visitor() => {
            return SlotRect {
                x: 144,
                y: 38,
                w: 192,
                h: 180,
            };
        }
        Theme::Retreat => {
            return SlotRect {
                x: 252,
                y: 38,
                w: 192,
                h: 180,
            };
        }
        Theme::Sign => {
            return SlotRect {
                x: 240,
                y: 39,
                w: 240,
                h: 224,
            };
        }
        _ => {}
    }
    if matches!(frame.id, Id::Sleep | Id::Gain | Id::Loss) {
        SlotRect {
            x: if frame.id == Id::Sleep { 218 } else { 228 },
            y: 52,
            w: 240,
            h: 224,
        }
    } else {
        SlotRect {
            x: 248,
            y: 94,
            w: 192,
            h: 180,
        }
    }
}
impl Pass {
    pub(super) fn render(
        &mut self,
        room: Room,
        d: &Data,
        frame: Frame,
        widgets: &WidgetProfile,
        x: usize,
        out: &mut [u16],
    ) {
        columns::footer(d, false, x).decode(&mut out[12..44]);
        out[..2].fill(NIGHT_BG);
        widgets::footer_overlays(d, x, out, frame, widgets);
        if room.theme.custom() {
            scenes::panel(room, d, frame, widgets, x, out);
        } else {
            out.copy_within(12..44, 2);
            self.paint(room, d, x, out, storm::draft(frame));
            out[34..40].fill(FOOTER);
            for p in &mut out[..34] {
                if *p == NIGHT_BG || *p == NIGHT_CARD {
                    *p = FOOTER;
                }
            }
            if x >= 457 {
                wifi_column(
                    out,
                    x,
                    bars(widgets),
                    false,
                    SlotRect {
                        x: 457,
                        y: 282,
                        w: 20,
                        h: 40,
                    },
                );
            }
            if x == 232 {
                out[8..28].fill(rgb565(0x394765));
            }
            if x < 216 {
                panel(d, x, out);
                weather_at(
                    room,
                    &widgets.slots[1],
                    x,
                    out,
                    SlotRect {
                        x: 12,
                        y: 222,
                        w: 190,
                        h: 34,
                    },
                    PANEL,
                );
                if let Some(actual) = d.room
                    && actual.warning != 0
                {
                    storm::badge(
                        actual.warning,
                        if d.active { 0 } else { d.weather_tick },
                        &widgets.slots[1],
                        x,
                        out,
                    );
                }
                return;
            }
        }
        if self.live.contains(&x) {
            return;
        }
        let frame = if room.warning > 0 {
            storm::pose(room.warning, d.weather_tick, frame)
        } else {
            pollen::pose(room.pollen, d.weather_tick, frame)
        };
        let rect = pet_rect(room, frame);
        if !(rect.x..rect.x_end()).contains(&x) {
            return;
        }
        let mut source = [0; 320];
        let u = (x - rect.x) * 240 / rect.w;
        if frame.id.is_visitor() {
            let mut start = 56;
            for part in columns::SPRITE_PARTS {
                let band = part.column(
                    false,
                    frame.sprite(),
                    if room.theme == Theme::Office {
                        u / 5
                    } else {
                        47 - u / 5
                    },
                );
                band.decode(&mut source[start..start + band.height]);
                start += band.height;
            }
        } else {
            column(d, false, 32 + u, &mut source, &mut [usize::MAX; 12], frame);
        }
        let bg = if d.active {
            rgb565(0x502535)
        } else {
            NIGHT_SOFT
        };
        let drop = if room.theme.custom() {
            0
        } else {
            storm::drop(room.warning, d.weather_tick)
        };
        let first = if !room.theme.custom() && matches!(frame.id, Id::Gain | Id::Loss) {
            for y in 0..71 {
                let row = if y < 35 {
                    y * 26 / 35
                } else {
                    26 + (y - 35) * 3 / 4
                };
                let pixel = source[279 - row];
                if pixel != bg {
                    out[319 - (rect.y - 18) - y - drop] = pixel;
                }
            }
            53
        } else {
            0
        };
        for y in first..rect.h {
            let row = if rect.w == 192 && !frame.id.compact() {
                (y / 4) * 5
            } else {
                y * 224 / rect.h
            };
            let pixel = source[279 - row];
            if pixel != bg && y + drop < rect.h {
                out[319 - rect.y - y - drop] = pixel;
            }
        }
        if room.warning == 3 && !room.theme.custom() {
            storm::laptop(x, out);
        }
    }
}
fn mark_readings(prev: &Data, next: &Data, dirty: &mut DirtyColumns) {
    if prev.climate != next.climate || prev.wan != next.wan {
        for x in 0..FRAME_COLUMNS {
            if columns::footer(prev, false, x).id != columns::footer(next, false, x).id {
                dirty.set(x);
            }
        }
    }
    if next.active {
        for (old, new, start, step, width) in [
            (&prev.range[..8], &next.range[..8], 69, 17, 15),
            (&prev.total[..], &next.total[..], 143, DATE.w, DATE.w),
        ] {
            for (i, (a, b)) in old.iter().zip(new).enumerate() {
                if a != b {
                    for x in start + i * step..start + i * step + width {
                        dirty.set(x);
                    }
                }
            }
        }
    } else if let Some(info) = next.idle {
        if prev.range != next.range {
            for x in 108..200 {
                dirty.set(x);
            }
        }
        if info.kind == b'H' && prev.epoch_ms / 5000 != next.epoch_ms / 5000 {
            for x in 162..183 {
                dirty.set(x);
            }
        }
        if info.kind == b'P' && prev.epoch_ms / 1000 != next.epoch_ms / 1000 {
            for x in 148..202 {
                dirty.set(x);
            }
        }
    } else {
        let len = 11;
        for (old, new, right) in [
            (&prev.range[..len], &next.range[..len], 198),
            (&prev.total[..], &next.total[..], 181),
        ] {
            if old != new {
                for i in 0..old.len() * RATE.w {
                    if RATE.text(false, old, i, false).id != RATE.text(false, new, i, false).id {
                        dirty.set(right - old.len() * RATE.w + i);
                    }
                }
            }
        }
    }
    let left = columns::clock_text(prev);
    let right = columns::clock_text(next);
    for i in 0..8 {
        if left[i] != right[i] {
            let (start, step, width) = if next.active {
                (13, DATE.w, DATE.w)
            } else {
                (16, 23, 20)
            };
            let x0 = start + step * i;
            for x in x0..x0 + width {
                if next.active
                    && DATE.text(false, &left, x - start, false).id
                        == DATE.text(false, &right, x - start, false).id
                {
                    continue;
                }
                dirty.set(x);
            }
        }
    }
}

pub(super) fn dirty(prev: &ViewState, next: &ViewState, full: bool) -> Option<DirtyColumns> {
    let a = selected(&prev.data, prev.frame, &prev.widgets);
    let b = selected(&next.data, next.frame, &next.widgets);
    if a != b {
        return Some(DirtyColumns::all());
    }
    let room = a?;
    let mut dirty = DirtyColumns::EMPTY;
    let mut before = prev.data;
    before.needs = next.data.needs;
    if storm::draft(prev.frame) != storm::draft(next.frame) {
        let range = match scenes::planter(room.theme) {
            Some((left, _)) => left - 2..left + 35,
            None if room.theme == Theme::Sign => 0..0,
            None => 228..FRAME_COLUMNS,
        };
        for x in range {
            dirty.set(x);
        }
    }
    if !room.theme.custom() && before.date != next.data.date {
        for x in 228..FRAME_COLUMNS {
            dirty.set(x);
        }
    }
    if before.weather_tick != next.data.weather_tick {
        if !room.theme.custom()
            && !next.data.active
            && next.data.room.is_some_and(|actual| actual.warning != 0)
            && storm::bright(before.weather_tick) != storm::bright(next.data.weather_tick)
        {
            for x in 8..208 {
                dirty.set(x);
            }
        }
        if room.theme.custom() {
            if room.theme != Theme::Sign {
                for x in 0..if room.theme == Theme::Office {
                    246
                } else {
                    480
                } {
                    dirty.set(x);
                }
            }
        } else if room.warning != 0 || room.pollen > 0 || room.weather.windy() {
            for x in 228..480 {
                dirty.set(x);
            }
        } else {
            weather::invalidate(room.weather, &mut dirty);
        }
        before.weather_tick = next.data.weather_tick;
    }
    if before == next.data
        && prev.widgets == next.widgets
        && prev.frame == next.frame
        && prev.day == next.day
    {
        return Some(dirty);
    }
    let same_layout = prev.widgets == next.widgets && prev.day == next.day;
    let footer = &next.widgets.slots[5..];
    if same_layout
        && !footer
            .iter()
            .any(|slot| slot.enabled && slot.kind == WidgetKind::Clock)
    {
        before.clock = next.data.clock;
        before.epoch_ms = next.data.epoch_ms;
        before.widgets.slots[0] = next.data.widgets.slots[0];
        before.elapsed = next.data.elapsed;
        before.range = next.data.range;
        before.total = next.data.total;
        let standard = &DEFAULT_WIDGET_PROFILE.slots;
        if footer[..2] == standard[5..7]
            && (footer[2..] == standard[7..]
                || (footer[2].kind == WidgetKind::Calendar
                    && footer[2].text.as_bytes().starts_with(b"N ")
                    && widgets::wide(&next.widgets, 7)))
        {
            before.climate = next.data.climate;
            before.widgets.slots[5..7].copy_from_slice(&next.data.widgets.slots[5..7]);
            if footer[2..] == standard[7..] {
                before.wan = next.data.wan;
                before.widgets.slots[7..].copy_from_slice(&next.data.widgets.slots[7..]);
            }
        }
    }
    if !room.theme.custom()
        && before.idle != next.data.idle
        && let (Some(a), Some(b)) = (&before.idle, &next.data.idle)
        && a.kind == b.kind
        && matches!(a.kind, b'E' | b'R' | b'F' | b'U')
    {
        let mut left = [0; 320];
        let mut right = [0; 320];
        for x in 0..216 {
            idle::panel(&prev.data, a, x, &mut left);
            idle::panel(&next.data, b, x, &mut right);
            if left[103..230] != right[103..230] {
                dirty.set(x);
            }
        }
        before.idle = next.data.idle;
    }
    if !room.theme.custom() && before.idle != next.data.idle {
        for x in 0..216 {
            dirty.set(x);
        }
        before.idle = next.data.idle;
    }
    let comparable = same_layout && before == next.data;
    let sprite_only = prev.frame != next.frame
        && prev.frame.id.is_visitor() == next.frame.id.is_visitor()
        && !prev.frame.id.compact()
        && !next.frame.id.compact()
        && pet_rect(room, prev.frame) == pet_rect(room, next.frame)
        && !footer
            .iter()
            .any(|slot| slot.enabled && slot.kind == WidgetKind::Pet);
    if comparable && (prev.frame == next.frame || sprite_only) {
        if room.theme.custom() {
            scenes::changes(room.theme, &prev.data, &next.data, &mut dirty);
        } else {
            mark_readings(&prev.data, &next.data, &mut dirty);
        }
        if sprite_only {
            let rect = pet_rect(room, next.frame);
            if columns::accessories(&prev.data, prev.frame) != [0; 3]
                || columns::accessories(&next.data, next.frame) != [0; 3]
            {
                for x in rect.x..rect.x_end() {
                    dirty.set(x);
                }
                return Some(if full { DirtyColumns::all() } else { dirty });
            }
            for part in columns::SPRITE_PARTS {
                let from = part.band(false, prev.frame.sprite());
                let to = part.band(false, next.frame.sprite());
                if core::ptr::eq(from, to) {
                    continue;
                }
                for i in 0..48 {
                    if from[i] != to[i] {
                        let i = if next.frame.id.is_visitor() && room.theme != Theme::Office {
                            47 - i
                        } else {
                            i
                        };
                        for x in rect.x + i * rect.w / 48..rect.x + (i + 1) * rect.w / 48 {
                            dirty.set(x);
                        }
                    }
                }
            }
        }
    } else {
        let mut left = [0; 320];
        let mut right = [0; 320];
        for x in 0..FRAME_COLUMNS {
            column_widgets(
                &prev.data,
                prev.day,
                x,
                &mut left,
                &mut [usize::MAX; 12],
                prev.frame,
                &prev.widgets,
            );
            column_widgets(
                &next.data,
                next.day,
                x,
                &mut right,
                &mut [usize::MAX; 12],
                next.frame,
                &next.widgets,
            );
            if left != right {
                if full {
                    return Some(DirtyColumns::all());
                }
                dirty.set(x);
            }
        }
    }
    Some(if full && dirty != DirtyColumns::EMPTY {
        DirtyColumns::all()
    } else {
        dirty
    })
}

impl ViewState {
    pub fn displayed_room(&self) -> Option<Room> {
        selected(&self.data, self.frame, &self.widgets)
    }
}
