use super::*;

pub(super) const WIFI_RSSI: &[u8] = b"WIFI RSSI";

pub(super) fn weather_column(
    output: &mut [u16],
    x: usize,
    day: bool,
    text: &[u8],
    rect: SlotRect,
    clear: u16,
) -> bool {
    let [b'W', b'X', code, rest @ ..] = text else {
        return false;
    };
    let Some(icon) = b"TSPCRNMFL".iter().position(|v| v == code) else {
        return false;
    };
    let split = rest.iter().position(|&b| b == b' ').unwrap_or(rest.len());
    if !(1..=3).contains(&split) {
        return false;
    }
    let city = rest.get(split + 1..).unwrap_or_default();
    let city = if rect.w < 180 { &[][..] } else { city };
    let width = 32 + 10 * (split + 2 + usize::from(!city.is_empty()) + city.len().min(9));
    let Some(dx) = x.checked_sub(rect.x + (rect.w.saturating_sub(width)) / 2) else {
        return true;
    };
    let col = match dx {
        0..26 => WX_ICONS.column(day, icon, dx),
        32.. if dx < width => {
            let i = (dx - 32) / 10;
            let glyph = if i == split {
                11
            } else {
                let c = if i < split {
                    rest[i]
                } else if i == split + 1 {
                    b'C'
                } else if i == split + 2 {
                    b' '
                } else {
                    city[i - split - 3]
                };
                match c {
                    b'0'..=b'9' => usize::from(c - b'0'),
                    b'-' => 10,
                    b'A'..=b'Z' => 12 + usize::from(c - b'A'),
                    b'.' => 39,
                    _ => 38,
                }
            };
            WX_FONT.column(day, glyph, (dx - 32) % 10)
        }
        _ => return true,
    };
    let mut pixels = [0; 40];
    col.decode(&mut pixels);
    let bg = if day { DAY_BG } else { NIGHT_BG };
    let height = rect.h.min(40);
    let bottom = FRAME_HEIGHT - rect.y - rect.h / 2 - height / 2;
    for (dst, src) in output[bottom..bottom + height]
        .iter_mut()
        .zip(&pixels[(40 - height) / 2..])
    {
        *dst = if *src == bg { clear } else { *src };
    }
    true
}

pub(super) fn wifi_column(output: &mut [u16], x: usize, bars: u8, day: bool, rect: SlotRect) {
    let dx = x.abs_diff(if rect.x == 400 {
        450
    } else {
        rect.x + rect.w / 2
    });
    if dx > 10 {
        return;
    }
    let lit = if day { DAY_FG } else { NIGHT_FG };
    let dim = if day {
        rgb565(0xc0c0c0)
    } else {
        rgb565(0x484848)
    };
    for y in 13usize..=27 {
        let dy = y.abs_diff(26);
        let level = match dx * dx + dy * dy {
            0..=2 => 1,
            12..=25 if dx <= dy => 2,
            49..=81 if dx <= dy + 1 => 3,
            121..=169 if dx <= dy + 1 => 4,
            _ => continue,
        };
        output[FRAME_HEIGHT - 1 - (y + rect.y + rect.h / 2 - 20)] =
            if bars >= level { lit } else { dim };
    }
}

pub(super) fn glyph(c: u8) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        b'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        b'B' => [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e],
        b'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
        b'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
        b'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
        b'F' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10],
        b'G' => [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0e],
        b'H' => [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        b'I' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x1f],
        b'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0c],
        b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
        b'M' => [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11],
        b'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        b'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        b'P' => [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
        b'Q' => [0x0e, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0d],
        b'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        b'S' => [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e],
        b'T' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        b'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0a, 0x04],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0a],
        b'X' => [0x11, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x11],
        b'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        b'Z' => [0x1f, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1f],
        b'0' => [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e],
        b'1' => [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e],
        b'2' => [0x0e, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1f],
        b'3' => [0x1e, 0x01, 0x01, 0x0e, 0x01, 0x01, 0x1e],
        b'4' => [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02],
        b'5' => [0x1f, 0x10, 0x1e, 0x01, 0x01, 0x11, 0x0e],
        b'6' => [0x06, 0x08, 0x10, 0x1e, 0x11, 0x11, 0x0e],
        b'7' => [0x1f, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        b'8' => [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e],
        b'9' => [0x0e, 0x11, 0x11, 0x0f, 0x01, 0x02, 0x0c],
        b'.' => [0, 0, 0, 0, 0, 0x06, 0x06],
        b',' => [0, 0, 0, 0, 0x06, 0x04, 0x08],
        b':' => [0, 0x06, 0x06, 0, 0x06, 0x06, 0],
        b'-' => [0, 0, 0, 0x1f, 0, 0, 0],
        b'/' => [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
        b'%' => [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03],
        b'+' => [0, 0x04, 0x04, 0x1f, 0x04, 0x04, 0],
        b'!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0, 0x04],
        b'?' => [0x0e, 0x11, 0x01, 0x02, 0x04, 0, 0x04],
        b'=' => [0, 0, 0x1f, 0, 0x1f, 0, 0],
        b'(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        b')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        _ => [0; 7],
    }
}
fn icon_glyph(icon: WidgetIcon) -> [u8; 7] {
    match icon {
        WidgetIcon::Thermo => [0x04, 0x0a, 0x0a, 0x0a, 0x1f, 0x1f, 0x0e],
        WidgetIcon::Drop => [0x04, 0x04, 0x0e, 0x1f, 0x1f, 0x0e, 0x04],
        WidgetIcon::Down => [0x04, 0x04, 0x04, 0x04, 0x15, 0x0e, 0x04],
        WidgetIcon::Up => [0x04, 0x0e, 0x15, 0x04, 0x04, 0x04, 0x04],
        WidgetIcon::Power => [4, 4, 21, 21, 17, 17, 14],
        WidgetIcon::Co2 => glyph(b'C'),
        WidgetIcon::Window => [0x1f, 0x11, 0x11, 0x15, 0x11, 0x11, 0x1f],
        WidgetIcon::Wind => [0x1f, 0x04, 0x1f, 0x04, 0x0e, 0x11, 0x0e],
        WidgetIcon::Sun => [0x04, 0x15, 0x0e, 0x1f, 0x0e, 0x15, 0x04],
        WidgetIcon::Bolt => [0x02, 0x04, 0x08, 0x1f, 0x02, 0x04, 0x08],
        WidgetIcon::Generic => [0; 7],
    }
}
fn clear_rect_column(output: &mut [u16], x: usize, rect: SlotRect, color: u16) {
    if x < rect.x || x >= rect.x_end() {
        return;
    }
    for y in rect.y..rect.y_end() {
        output[FRAME_HEIGHT - 1 - y] = color;
    }
}
pub(super) fn draw_glyph_column(
    (output, x): (&mut [u16], usize),
    rect: SlotRect,
    glyph_rows: [u8; 7],
    gx: usize,
    y: usize,
    scale: usize,
    color: u16,
) {
    if x < gx || x >= gx + 5 * scale {
        return;
    }
    let col = (x - gx) / scale;
    let bit = 1u8 << (4 - col);
    for (row, glyph_row) in glyph_rows.iter().enumerate() {
        if glyph_row & bit == 0 {
            continue;
        }
        for dy in 0..scale {
            let py = y + row * scale + dy;
            if rect.contains(x, py) {
                output[FRAME_HEIGHT - 1 - py] = color;
            }
        }
    }
}
fn draw_text_column(
    (output, x): (&mut [u16], usize),
    rect: SlotRect,
    text: &[u8],
    max_chars: usize,
    y: usize,
    scale: usize,
    color: u16,
) {
    let scale = scale.min((rect.w / (6 * text.len().max(1))).max(1));
    let fit = ((rect.w + scale) / (6 * scale)).max(1);
    let count = text.len().min(max_chars).min(fit);
    if count == 0 {
        return;
    }
    let total = count * 6 * scale - scale;
    let start = rect.x + rect.w.saturating_sub(total) / 2;
    for (i, &c) in text[..count].iter().enumerate() {
        let mut c = c;
        if c == b'_' {
            c = b' ';
        }
        draw_glyph_column(
            (output, x),
            rect,
            glyph(c),
            start + i * 6 * scale,
            y,
            scale,
            color,
        );
    }
}
fn draw_icon_column(
    output: &mut [u16],
    x: usize,
    rect: SlotRect,
    icon: WidgetIcon,
    scale: usize,
    color: u16,
) {
    if icon == WidgetIcon::Generic {
        return;
    }
    draw_glyph_column(
        (output, x),
        rect,
        icon_glyph(icon),
        rect.x + 3,
        rect.y + 3,
        scale,
        color,
    );
}
fn unit_display(slot: &WidgetSlot) -> &[u8] {
    match slot.unit.as_bytes() {
        b"C" => b"C",
        b"pct" => b"%",
        b"mbit" => b"Mbit/s",
        b"generic" | b"none" | b"" => b"",
        other => other,
    }
}
fn combine_bytes(parts: &[&[u8]], out: &mut [u8; 40]) -> usize {
    let mut len = 0;
    for part in parts {
        for &b in *part {
            if len >= out.len() {
                return len;
            }
            out[len] = b;
            len += 1;
        }
    }
    len
}
fn trimmed_data_text(bytes: &[u8]) -> WidgetText {
    let mut out = [0u8; MAX_WIDGET_TEXT];
    let mut len = 0;
    for &b in bytes {
        if b != b' ' && len < out.len() {
            out[len] = b;
            len += 1;
        }
    }
    WidgetText::new(&out[..len])
}
pub(super) fn custom_covers(data: &Data, profile: &WidgetProfile, x: usize) -> bool {
    if profile == &DEFAULT_WIDGET_PROFILE {
        return false;
    }
    for (i, &rect) in SLOT_RECTS.iter().enumerate() {
        if x >= rect.x
            && x < rect.x_end()
            && (wide(profile, i) || slot_custom(data, i, &profile.slots[i]))
        {
            return true;
        }
    }
    false
}
pub(super) fn slot_custom(data: &Data, index: usize, slot: &WidgetSlot) -> bool {
    if data.active && (index == 3 || index == 4) {
        return false;
    }
    if slot.kind == WidgetKind::Unknown {
        return false;
    }
    if !slot.enabled {
        return true;
    }
    if slot.kind != DEFAULT_WIDGET_PROFILE.slots[index].kind {
        return true;
    }
    match index {
        0..=2 => !slot.text.is_empty(),
        3 | 4 => false,
        5..=8 => {
            let (unit, icon) = match index - 5 {
                0 => ("C", WidgetIcon::Thermo),
                1 => ("pct", WidgetIcon::Drop),
                2 => ("mbit", WidgetIcon::Down),
                _ => ("mbit", WidgetIcon::Up),
            };
            slot.alert
                || !slot.value.is_empty()
                || !slot.label.is_empty()
                || (!slot.unit.is_empty() && slot.unit.as_bytes() != unit.as_bytes())
                || (slot.icon != WidgetIcon::Generic && slot.icon != icon)
        }
        _ => false,
    }
}
fn draw_sensor_overlay(
    output: &mut [u16],
    x: usize,
    rect: SlotRect,
    data: &Data,
    day: bool,
    index: usize,
    slot: &WidgetSlot,
) {
    let (_bg, _card, fg, sub, _soft, blue, alert) = theme(day);
    let fallback;
    let value = if !slot.value.is_empty() {
        slot.value.as_bytes()
    } else {
        fallback = match index {
            _ if data.widgets.active && data.widgets.slots[index].present => WidgetText::new(b"-"),
            5 => trimmed_data_text(&data.climate[0]),
            6 => trimmed_data_text(&data.climate[1]),
            7 => trimmed_data_text(&data.wan[0]),
            8 => trimmed_data_text(&data.wan[1]),
            _ => WidgetText::new(b"-"),
        };
        fallback.as_bytes()
    };
    let unit = unit_display(slot);
    let mut combined = [0u8; 40];
    let mut parts: [&[u8]; 3] = [value, b"", unit];
    if !unit.is_empty() {
        parts[1] = b" ";
    }
    let len = combine_bytes(&parts, &mut combined);
    let label = !slot.label.is_empty();
    let center = rect.y + rect.h / 2;
    let large = rect.h > 40;
    if label {
        let scale = if large { 2 } else { 1 };
        draw_text_column(
            (output, x),
            rect,
            slot.label.as_bytes(),
            MAX_WIDGET_LABEL,
            if large { center - 40 } else { rect.y + 1 },
            scale,
            sub,
        );
    }
    let scale =
        (if large { 4 } else { 2 }).min((rect.w.saturating_sub(16) / (6 * len.max(1))).max(1));
    let y = center + if label { if large { 8 } else { 4 } } else { 0 } - 7 * scale / 2;
    draw_text_column(
        (output, x),
        rect,
        &combined[..len],
        MAX_WIDGET_VALUE + MAX_WIDGET_UNIT,
        y,
        scale,
        fg,
    );
    let size = if large { 3 } else { 1 };
    let icon_rect = SlotRect {
        x: rect.x + if large { rect.w / 2 - 10 } else { 1 },
        y: if large {
            center - 83
        } else {
            rect.y + rect.h / 2 - 7
        },
        ..rect
    };
    draw_icon_column(output, x, icon_rect, slot.icon, size, blue);
    if slot.alert {
        draw_glyph_column(
            (output, x),
            rect,
            glyph(b'!'),
            rect.x_end().saturating_sub(8),
            rect.y + 2,
            1,
            alert,
        );
    }
}
pub(super) fn wide(profile: &WidgetProfile, i: usize) -> bool {
    if i < 5 {
        return false;
    }
    let peer = &profile.slots[if i < 7 { 6 } else { 8 }];
    peer.kind == WidgetKind::Calendar && peer.text.as_bytes() == b"WIDE"
}
pub(super) fn footer_rect(i: usize) -> SlotRect {
    let first = if i < 7 { 5 } else { 7 };
    let mut rect = SLOT_RECTS[first];
    rect.w += SLOT_RECTS[first + 1].w;
    rect
}
fn network_column(output: &mut [u16], x: usize, rect: SlotRect, day: bool, raw: &[u8]) {
    let (_, card, _, _, _, _, alert) = theme(day);
    let cell = rect.w.saturating_sub(16) / 3;
    if cell == 0 {
        return;
    }
    let i = ((x - rect.x) / cell).min(2);
    let Some(value) = raw.split(|&b| b == b' ').nth(i) else {
        return;
    };
    if value.len() > 4
        || (value != b"--" && (value.is_empty() || !value.iter().all(u8::is_ascii_digit)))
    {
        return;
    }
    let digits = RATE.w * value.len();
    let width = cell + if i == 2 { 16 } else { 0 };
    let unit = if i == 2 { MILLIS.w } else { 0 };
    let icon = if width >= 16 + digits + unit { 16 } else { 0 };
    let gap = width.saturating_sub(icon + digits + unit).min(3);
    let start = icon + gap;
    let total = start + digits + unit;
    let slack = width.saturating_sub(total);
    let inset = (slack / 2).saturating_sub(3).min(6);
    let offset = match i {
        0 => slack / 2 + inset,
        1 => slack / 2,
        _ => slack / 2 - inset,
    };
    let Some(dx) = x.checked_sub(rect.x + i * cell + offset) else {
        return;
    };
    if dx >= total || total > width {
        return;
    }
    let col = if dx < icon {
        if i == 2 {
            PULSE.column(day, 0, dx)
        } else {
            FOOT.column(day, 0, 244 + i * 80 + dx)
        }
    } else if dx < start {
        return;
    } else if dx < start + digits {
        RATE.text(day, value, dx - start, false)
    } else {
        MILLIS.column(day, 0, dx - start - digits)
    };
    let tint = match (i, value) {
        (2, [_, _, _, ..]) => Some(alert),
        (2, [b'5'..=b'9', _]) => Some(rgb565(if day { 0xb75400 } else { 0xffac45 })),
        _ => None,
    };
    let bottom = FRAME_HEIGHT - rect.y - rect.h / 2 - RATE.h / 2;
    let pixels = &mut output[bottom..bottom + RATE.h];
    col.decode(pixels);
    if dx < icon
        && let Some(color) = tint
    {
        for pixel in pixels {
            if *pixel != card {
                *pixel = color;
            }
        }
    }
}
fn native_column(
    output: &mut [u16],
    x: usize,
    rect: SlotRect,
    data: &Data,
    day: bool,
    frame: Frame,
    pet: bool,
) {
    let (source, width) = if pet { (32, 240) } else { (272, 184) };
    let height = rect.h.min(224).min(rect.w * 224 / width);
    let w = height * width / 224;
    let left = rect.x + (rect.w - w) / 2;
    if !(left..left + w).contains(&x) {
        return;
    }
    let mut pixels = [0; FRAME_HEIGHT];
    column(
        data,
        day,
        source + (x - left) * width / w,
        &mut pixels,
        &mut [usize::MAX; 12],
        frame,
    );
    let bottom = FRAME_HEIGHT - rect.y - (rect.h + height) / 2;
    for (i, pixel) in output[bottom..bottom + height].iter_mut().enumerate() {
        let color = pixels[56 + i * 224 / height];
        if color != if day { DAY_SOFT } else { NIGHT_SOFT } {
            *pixel = color;
        }
    }
}
fn draw_slot_overlay(
    output: &mut [u16],
    x: usize,
    data: &Data,
    day: bool,
    index: usize,
    slot: &WidgetSlot,
    layout: (SlotRect, Frame),
) {
    let (mut rect, frame) = layout;
    if index >= 5 {
        let (left, right) = if index < 7 { (22, 218) } else { (245, 457) };
        let end = rect.x_end().min(right);
        rect.x = rect.x.max(left);
        rect.w = end - rect.x;
    } else if index == 4 {
        rect.w = 186;
    }
    if x < rect.x || x >= rect.x_end() {
        return;
    }
    let (bg, card, fg, _sub, soft, _blue, alert) = theme(day);
    if index >= 5
        && slot.alert
        && slot.kind == WidgetKind::Sensor
        && slot.icon == WidgetIcon::Generic
        && slot.unit.is_empty()
        && slot.value.is_empty()
        && slot.label.is_empty()
        && slot.enabled
    {
        draw_glyph_column(
            (output, x),
            rect,
            glyph(b'!'),
            rect.x + 14,
            rect.y + 2,
            1,
            alert,
        );
        return;
    }
    let clear = if index <= 2 {
        bg
    } else if index >= 5 {
        card
    } else {
        soft
    };
    if index == 4 && x >= 448 {
        let dx = x - 448;
        let inset = 20 - (400 - dx * dx).isqrt();
        rect.y += inset;
        rect.h -= 2 * inset;
    }
    clear_rect_column(output, x, rect, clear);
    if !slot.enabled {
        return;
    }
    let raw = slot.text.as_bytes();
    let center = rect.y + rect.h / 2;
    let scale = if rect.h <= 40 { 2 } else { 3 };
    let y = center - 7 * scale / 2;
    match slot.kind {
        WidgetKind::Clock if rect.w >= 188 && rect.h == 40 => {
            let Some(u) = x.checked_sub(rect.x + (rect.w - 188) / 2) else {
                return;
            };
            if u < 188 {
                let mut pixels = [0; FRAME_HEIGHT];
                column(data, day, u + 12, &mut pixels, &mut [usize::MAX; 12], frame);
                output[280..320].copy_from_slice(&pixels[280..320]);
            }
        }
        WidgetKind::Clock => {
            let [a, b, _, c, d] = data.clock;
            let seconds = (data.epoch_ms / 1000 % 60) as u8;
            let time = [
                a,
                b,
                b':',
                c,
                d,
                b':',
                b'0' + seconds / 10,
                b'0' + seconds % 10,
            ];
            draw_text_column((output, x), rect, &time, 8, y, scale, fg);
        }
        WidgetKind::Calendar => {
            if weather_column(output, x, day, raw, rect, clear) {
                return;
            }
            match raw {
                b"BLANK" | b"WIDE" => (),
                b"INTERNET" | [b'N', b' ', ..] if !data.online || data.internet_down => {
                    let text = if rect.w >= 192 {
                        b"KEINE VERBINDUNG".as_slice()
                    } else {
                        b"OFFLINE"
                    };
                    let size = scale.min((rect.w / (6 * text.len())).max(1));
                    draw_text_column(
                        (output, x),
                        rect,
                        text,
                        text.len(),
                        center - 7 * size / 2,
                        size,
                        alert,
                    );
                }
                [b'N', b' ', rest @ ..] => network_column(output, x, rect, day, rest),
                b"CLIMATE" | b"INTERNET" => {
                    let (values, units) = if raw == b"CLIMATE" {
                        (&data.climate, [b"C".as_slice(), b"%".as_slice()])
                    } else {
                        (&data.wan, [b"DN".as_slice(), b"UP".as_slice()])
                    };
                    for i in 0..2 {
                        let value = trimmed_data_text(&values[i]);
                        let mut buf = [0; 40];
                        let len = combine_bytes(&[value.as_bytes(), b" ", units[i]], &mut buf);
                        let mut cell = rect;
                        if rect.h > 40 || rect.w < 150 {
                            cell.h /= 2;
                            cell.y += i * cell.h;
                        } else {
                            cell.w /= 2;
                            cell.x += i * cell.w;
                        }
                        let size = scale.min((cell.w / (6 * len.max(1))).max(1));
                        draw_text_column(
                            (output, x),
                            cell,
                            &buf[..len],
                            len,
                            cell.y + cell.h / 2 - 7 * size / 2,
                            size,
                            fg,
                        );
                    }
                }
                _ => {
                    let text = if raw.is_empty() {
                        &data.date[..]
                    } else {
                        raw.strip_prefix(b"TXT ").unwrap_or(raw)
                    };
                    draw_text_column((output, x), rect, text, MAX_WIDGET_TEXT, y, scale, fg);
                }
            }
        }
        WidgetKind::RoomStatus => {
            if raw == WIFI_RSSI {
                let bars = slot
                    .value
                    .as_bytes()
                    .first()
                    .copied()
                    .unwrap_or(b'0')
                    .saturating_sub(b'0');
                wifi_column(output, x, bars, day, rect);
            } else {
                let text: &[u8] = if !raw.is_empty() {
                    raw
                } else if data.online {
                    b"ONLINE"
                } else {
                    b"OFFLINE"
                };
                draw_text_column((output, x), rect, text, MAX_WIDGET_ROOM, y, scale, fg);
            }
        }
        WidgetKind::Sensor => draw_sensor_overlay(output, x, rect, data, day, index, slot),
        WidgetKind::Pet => native_column(output, x, rect, data, day, frame, true),
        WidgetKind::Meeting if rect.h > 40 => {
            native_column(output, x, rect, data, day, frame, false)
        }
        WidgetKind::Meeting => {
            let text: &[u8] = if data.active { b"MEETING" } else { b"FREI" };
            draw_text_column(
                (output, x),
                rect,
                text,
                8,
                y,
                scale,
                if data.active { alert } else { fg },
            );
        }
        WidgetKind::Unknown => {}
    }
}
pub(super) fn apply_widget_overlays(
    data: &Data,
    day: bool,
    x: usize,
    output: &mut [u16],
    frame: Frame,
    profile: &WidgetProfile,
) {
    overlays(data, day, x, output, frame, profile, 0);
}
pub(super) fn footer_overlays(
    data: &Data,
    x: usize,
    output: &mut [u16],
    frame: Frame,
    profile: &WidgetProfile,
) {
    overlays(data, false, x, output, frame, profile, 5);
}
fn overlays(
    data: &Data,
    day: bool,
    x: usize,
    output: &mut [u16],
    frame: Frame,
    profile: &WidgetProfile,
    first: usize,
) {
    for (i, slot) in profile.slots.iter().enumerate().skip(first) {
        let whole = wide(profile, i);
        if whole && matches!(i, 6 | 8) {
            continue;
        }
        if whole || slot_custom(data, i, slot) {
            let rect = if whole { footer_rect(i) } else { SLOT_RECTS[i] };
            draw_slot_overlay(output, x, data, day, i, slot, (rect, frame));
        }
    }
}
