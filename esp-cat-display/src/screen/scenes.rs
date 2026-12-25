use super::*;
use crate::state::{Room, Theme};
const CREAM: u16 = rgb565(0xffefca);
const FIELD: SlotRect = SlotRect {
    x: 0,
    y: 0,
    w: 480,
    h: 320,
};

fn digits(
    out: &mut [u16],
    x: usize,
    text: &[u8],
    origin: (usize, usize),
    scale: usize,
    color: u16,
) {
    let (left, top) = origin;
    if x >= left {
        let step = 6 * scale;
        let i = (x - left) / step;
        if let Some(&c) = text.get(i) {
            draw_glyph_column(
                (out, x),
                FIELD,
                glyph(if c == b'/' { b'-' } else { c }),
                left + i * step,
                top,
                scale,
                color,
            );
        }
    }
}

fn glass(room: Room, date: &[u8; 10], tick: u8, x: usize, out: &mut [u16]) {
    let panorama = room.theme == Theme::Retreat;
    let (pane, top, height) = if panorama {
        (x * 126 / 480, 48, 133)
    } else if (21..242).contains(&x) {
        ((x - 21) * 126 / 221, 71, 160)
    } else {
        return;
    };
    let mut line = [0; 140];
    let id = usize::from(room.phase.min(4)) * 8 + weather::base(room.weather);
    let view = if panorama { ALPINE_VIEW } else { WINDOW };
    view.column(false, id, pane).decode(&mut line[22..]);
    super::sky::paint(room, date, pane, &mut line);
    if room.weather.windy() {
        storm::clouds(pane, usize::from(tick) * 6, false, panorama, &mut line);
    }
    weather::paint(
        room.weather,
        tick,
        if panorama { x / 2 } else { pane },
        &mut line,
    );
    if room.pollen > 0 {
        pollen::drift(pane, tick, room.pollen, &mut line);
    }
    for y in 0..height {
        if out[319 - top - y] == rgb565(0x00f800) {
            out[319 - top - y] = line[139 - y * 118 / height];
        }
    }
    if panorama {
        let edge = x.min(479 - x);
        if edge < 7 || (94..104).contains(&edge) {
            out[139..272].fill(rgb565(if (97..101).contains(&edge) {
                0xf7b173
            } else {
                0x854739
            }));
        }
    }
}

pub(super) fn planter(theme: Theme) -> Option<(usize, usize)> {
    match theme {
        Theme::Retreat => Some((34, 151)),
        Theme::Office => Some((226, 199)),
        _ => None,
    }
}

fn foliage(theme: Theme, frame: Frame, x: usize, out: &mut [u16]) {
    let Some((left, top)) = planter(theme) else {
        return;
    };
    if !(left - 2..left + 35).contains(&x) {
        return;
    }
    let sway = storm::draft(frame);
    for (dx, dy, w, h, col) in [
        (0, 9, 10, 14, 0x337055),
        (5, 4, 8, 11, 0x83a34a),
        (13, 0, 8, 23, 0x24574a),
        (16, 2, 4, 11, 0xaac359),
        (23, 9, 10, 14, 0x3e7340),
        (24, 7, 6, 9, 0x9cba56),
        (9, 14, 17, 12, 0x4c883f),
    ] {
        let start =
            (left + dx).wrapping_add_signed((sway * (16 - dy as i32) / 12).clamp(-2, 2) as isize);
        if (start..start + w).contains(&x) {
            out[320 - top - (dy + h).min(22)..320 - top - dy].fill(rgb565(col));
        }
    }
}

pub(super) fn backdrop(room: Room, d: &Data, frame: Frame, x: usize, out: &mut [u16]) {
    let mode = if d.active {
        2
    } else {
        usize::from(d.online && !matches!(d.status, 0 | 5))
    };
    let asset = match room.theme {
        Theme::Retreat => RETREAT,
        Theme::Office => OFFICE,
        _ => SIGN,
    };
    asset.column(false, mode, x).decode(&mut out[52..276]);
    if room.theme != Theme::Sign {
        glass(room, &d.date, d.weather_tick, x, out);
        foliage(room.theme, frame, x, out);
    }
}
fn start_time(d: &Data) -> [u8; 5] {
    if !d.online || d.clock[0] == b'-' {
        return *b"--:--";
    }
    let context = d.context();
    let seconds = (u32::from(context.hour) * 3600
        + u32::from(context.minute) * 60
        + ((d.epoch_ms / 1000) % 60) as u32
        + 86400
        - d.elapsed % 86400)
        % 86400;
    let hour = (seconds / 3600) as u8;
    let minute = (seconds / 60 % 60) as u8;
    [
        b'0' + hour / 10,
        b'0' + hour % 10,
        b':',
        b'0' + minute / 10,
        b'0' + minute % 10,
    ]
}

fn sign(d: &Data, x: usize, out: &mut [u16]) {
    let bottom = rgb565(if d.active { 0x641428 } else { 0x102e30 });
    out[..64].fill(bottom);
    if d.active {
        digits(out, x, b"Seit", (20, 282), 2, CREAM);
        digits(out, x, &start_time(d), (81, 282), 2, CREAM);
        digits(out, x, b"Uhr", (154, 282), 2, CREAM);
        digits(out, x, &d.range[..8], (233, 271), 5, CREAM);
    } else {
        digits(out, x, b"Zuletzt", (18, 280), 2, CREAM);
        digits(out, x, &d.range, (118, 280), 2, CREAM);
        digits(out, x, b"Heute", (298, 280), 2, CREAM);
        digits(out, x, &d.total, (375, 280), 2, CREAM);
        digits(out, x, b"h", (444, 280), 2, CREAM);
    }
}

pub(super) fn panel(
    room: Room,
    d: &Data,
    frame: Frame,
    widgets: &WidgetProfile,
    x: usize,
    out: &mut [u16],
) {
    let paper = match room.theme {
        Theme::Office => rgb565(0x40263a),
        Theme::Sign if d.active => rgb565(0xae1831),
        Theme::Sign => rgb565(0x206156),
        _ => rgb565(0x173e39),
    };
    out.copy_within(12..44, 10);
    out[..10].fill(paper);
    out[42..52].fill(paper);
    for p in &mut out[10..42] {
        if *p == NIGHT_CARD || *p == NIGHT_BG {
            *p = paper;
        }
    }
    out[276..].fill(paper);
    if x < 234 {
        for (text, asset, start) in [
            (&columns::clock_text(d)[..], CLOCK, 14),
            (&d.date[..], DATE, 120),
        ] {
            if (start..start + asset.w * text.len()).contains(&x) {
                let mut buf = [0; 40];
                asset.text(false, text, x - start, false).decode(&mut buf);
                for (p, c) in out[278..318].iter_mut().zip(buf) {
                    if c != NIGHT_BG {
                        *p = c;
                    }
                }
            }
        }
        if let Some(r) = d.room
            && r.warning > 0
            && (220..234).contains(&x)
        {
            let h = 2 * x.abs_diff(227);
            out[290..306 - h].fill(rgb565(match r.warning {
                1 => 0xffdc46,
                2 => 0xff942e,
                _ => 0xff434d,
            }));
        }
    } else if x < 432 {
        room::weather_at(
            room,
            &widgets.slots[1],
            x,
            out,
            SlotRect {
                x: 237,
                y: 2,
                w: 192,
                h: 40,
            },
            paper,
        );
    } else {
        wifi_column(
            out,
            x,
            room::bars(widgets),
            false,
            SlotRect {
                x: 432,
                y: 2,
                w: 40,
                h: 40,
            },
        );
    }
    backdrop(room, d, frame, x, out);
    if room.theme == Theme::Sign {
        sign(d, x, out);
        return;
    }
    let office = room.theme == Theme::Office;
    let range = if d.active {
        &d.range[..8]
    } else {
        &d.range[..]
    };
    let (cx, cy, tx, ty) = if office {
        (366, 152, 330, 202)
    } else {
        (244, 249, 371, 242)
    };
    for (bytes, start, center) in [
        (range, cx - range.len() * 6, cy),
        (&d.total[..], tx, ty + 7),
    ] {
        if (start..start + bytes.len() * 12).contains(&x) {
            PAPER_DIGIT
                .text(false, bytes, x - start, false)
                .decode(&mut out[307 - center..333 - center]);
        }
    }
}

pub(super) fn changes(theme: Theme, a: &Data, b: &Data, dirty: &mut DirtyColumns) {
    let mut mark = |range: core::ops::Range<usize>| {
        for x in range {
            dirty.set(x);
        }
    };
    for (i, (old, new)) in columns::clock_text(a)
        .iter()
        .zip(columns::clock_text(b))
        .enumerate()
    {
        if *old != new {
            mark(14 + i * 11..25 + i * 11);
        }
    }
    if a.date != b.date {
        mark(0..480);
    }
    if a.climate != b.climate || a.wan != b.wan {
        mark(0..480);
    }
    if a.range != b.range
        || a.total != b.total
        || theme == Theme::Sign && b.active && start_time(a) != start_time(b)
    {
        mark(match theme {
            Theme::Retreat => 166..458,
            Theme::Office => 286..451,
            _ => 0..480,
        });
    }
}
