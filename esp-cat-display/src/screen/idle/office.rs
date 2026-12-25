use super::*;

fn field(data: &[u8]) -> &[u8] {
    &data[..data.iter().position(|&b| b == 0).unwrap_or(data.len())]
}

fn glyphs<'a>(
    data: &'a [u8],
    unit: &'a [u8],
) -> impl Iterator<Item = (usize, core::ops::Range<usize>)> + 'a {
    let mut right: usize = 198;
    unit.iter().chain(data.iter().rev()).map_while(move |&b| {
        let (index, width) = match b {
            b'0'..=b'9' => (usize::from(b - b'0'), 10),
            b'.' => (10, 5),
            b':' => (11, 6),
            b'W' => (12, 16),
            b'h' => (13, 10),
            b'!' => (14, 16),
            b'k' => (15, 10),
            b'-' => (16, 7),
            b'+' => (17, 10),
            b'C' => (18, 13),
            b'o' => (19, 7),
            b'_' => {
                right = right.saturating_sub(4);
                return Some((0, right..right));
            }
            _ => return None,
        };
        if right < width + 14 {
            return None;
        }
        right -= width;
        Some((index, right..right + width))
    })
}

fn value(x: usize, out: &mut [u16], y: usize, color: usize, data: &[u8], unit: &[u8]) {
    if let Some((index, span)) = glyphs(data, unit).find(|(_, span)| span.contains(&x)) {
        OFFICE_VALUE
            .column(
                false,
                color * 20 + index,
                x - span.start + (16 - span.len()) / 2,
            )
            .decode(&mut out[308 - y..332 - y]);
    }
}

fn clock(epoch_ms: u64, x: usize, out: &mut [u16]) {
    const DIAL: [(i32, i32); 12] = [
        (0, 9),
        (5, 8),
        (8, 5),
        (9, 0),
        (8, -5),
        (5, -8),
        (0, -9),
        (-5, -8),
        (-8, -5),
        (-9, 0),
        (-8, 5),
        (-5, 8),
    ];
    let (dx, dy) = DIAL[((epoch_ms / 5000) % 12) as usize];
    for step in 0..=9 {
        if (171 + dx * step / 9..=173 + dx * step / 9).contains(&(x as i32)) {
            let y = (187 + dy * step / 9) as usize;
            out[y..y + 3].fill(rgb565(0xffefc4));
        }
    }
}

struct Power<'a> {
    rows: [(&'a [u8], &'static [u8], usize); 3],
    battery: Option<(usize, u16)>,
    bars: [usize; 2],
}

fn power(info: &Idle) -> Power<'_> {
    let main = field(&info.main);
    let detail = field(&info.detail);
    let mut parts = detail.split(|&v| v == b'_');
    let first = parts.next().unwrap_or_default();
    let second = parts.next().unwrap_or_default();
    if info.kind == b'R' {
        let pc = usize::from(info.level);
        let rack = if first == b"0" {
            0
        } else if pc < 9 {
            9
        } else {
            usize::from(second.first().copied().unwrap_or(b'9').saturating_sub(b'0')).min(9)
        };
        return Power {
            rows: [(main, b"W_", 2), (first, b"W_", 1), (b"", b"", 0)],
            battery: None,
            bars: [pc, rack],
        };
    }
    let charge = if info.kind == b'E' { main } else { first };
    let percent = charge
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .fold(0usize, |n, b| (n * 10 + usize::from(*b - b'0')).min(100));
    let (ink, color) = match percent {
        0..=19 => (4, rgb565(0xff6961)),
        20..=49 => (1, rgb565(0xffbc63)),
        _ => (0, rgb565(0x80e4bf)),
    };
    let rows: [(&[u8], &[u8], usize); 3] = match info.kind {
        b'E' => [(main, b"!_", ink), (first, b"W_", 1), (second, b"W_", 2)],
        b'F' => [(main, b"hW_", 2), (first, b"hW_", 1), (second, b"", 3)],
        _ => [(first, b"!_", ink), (second, b"!_", 1), (main, b"", 2)],
    };
    Power {
        rows,
        battery: (info.kind != b'F').then_some(((percent * 12).div_ceil(100), color)),
        bars: [0; 2],
    }
}

pub(in crate::screen) fn changes(a: &Idle, b: &Idle, dirty: &mut DirtyColumns) {
    let before = power(a);
    let after = power(b);
    if let (Some((a, color)), Some((b, next))) = (before.battery, after.battery) {
        let range = if color == next {
            20 + a.min(b)..20 + a.max(b)
        } else {
            17..39
        };
        for x in range {
            dirty.set(x);
        }
    }
    for (old, new) in before.bars.into_iter().zip(after.bars) {
        for x in 18 + 20 * old.min(new)..18 + 20 * old.max(new) {
            dirty.set(x);
        }
    }
    for (left, right) in before.rows.into_iter().zip(after.rows) {
        if left == right {
            continue;
        }
        let mut old = glyphs(left.0, left.1);
        let mut new = glyphs(right.0, right.1);
        loop {
            let pair = (old.next(), new.next());
            if pair == (None, None) {
                break;
            }
            if left.2 != right.2 || pair.0 != pair.1 {
                for (_, span) in [pair.0, pair.1].into_iter().flatten() {
                    for x in span {
                        dirty.set(x);
                    }
                }
            }
        }
    }
}

pub(super) fn render(info: &Idle, epoch_ms: u64, x: usize, out: &mut [u16]) {
    match info.kind {
        b'E' | b'F' | b'U' | b'R' => {
            let power = power(info);
            for (i, (v, u, c)) in power.rows.into_iter().enumerate() {
                let y = if info.kind == b'R' {
                    132 + 33 * i
                } else {
                    109 + 31 * i
                };
                value(x, out, y, c, v, u);
            }
            if let Some((width, color)) = power.battery
                && (17..39).contains(&x)
            {
                for pixel in &mut out[204..218] {
                    if *pixel == rgb565(0x80e4bf) {
                        *pixel = color;
                    }
                }
                if (20..20 + width).contains(&x) {
                    out[207..215].fill(color);
                }
            }
            if info.kind == b'R' && (18..198).contains(&x) {
                for (v, (y, c)) in power
                    .bars
                    .into_iter()
                    .zip([(144, 0x89d1f6), (179, 0xffbc63)])
                {
                    out[320 - y - 3..320 - y].fill(rgb565(if x - 18 < v * 20 {
                        c
                    } else {
                        0x395575
                    }));
                }
            }
        }
        b'A' | b'H' => {
            let main = field(&info.main);
            let detail = field(&info.detail);

            if x < 154 {
                text(IDLE_BIG, main, x, 18, 140, out);
            }
            if info.kind == b'A' {
                text(IDLE_SMALL, detail, x, 18, 169, out);
            } else {
                text(IDLE_SMALL, detail, x, 93, 169, out);
                if (162..183).contains(&x) {
                    clock(epoch_ms, x, out);
                }
            }
        }
        b'T' => {
            let main = field(&info.main);
            let detail = field(&info.detail);

            let falling = main.starts_with(b"-");
            let color = if falling { 0x89d1f6 } else { 0xffbc63 };
            if x < 116 {
                let mut signed = [0; 12];
                signed[0] = b'+';
                signed[1..=main.len()].copy_from_slice(main);
                let number = if falling || main == b"0.00" {
                    main
                } else {
                    &signed[..=main.len()]
                };
                value(
                    x + 87,
                    out,
                    135,
                    if falling { 2 } else { 1 },
                    number,
                    b"Co_",
                );
            }
            if (123..195).contains(&x)
                && (x - 123) % 6 < 5
                && let Some(&v @ b'0'..=b'9') = detail.get((x - 123) / 6)
            {
                let height = 4 + 4 * usize::from(v - b'0');
                out[164..164 + height].fill(rgb565(0x395575));
                out[161 + height..164 + height].fill(rgb565(color));
            }
        }
        _ => {}
    }
}
