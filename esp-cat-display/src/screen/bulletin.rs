use super::{notice, rgb565, room};
use crate::state::Idle;

pub(super) fn column(info: &Idle, x: usize, out: &mut [u16]) {
    out[133..226].fill(room::PANEL);
    let mut buffer = [0; 33];
    buffer[..11].copy_from_slice(&info.main);
    let legacy = info.kind == b'X';
    let separator = if legacy { b'@' } else { 10 };
    if !legacy || info.detail[0] != b'_' || info.detail[1] != 0 {
        buffer[11..].copy_from_slice(&info.detail);
    }
    if info.kind == b'Z' {
        extended(info.level, &buffer, x, out);
        return;
    }
    let len = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    let lines = &buffer[..len];
    let count = lines.iter().filter(|&&b| b == separator).count().min(2);
    for (index, text) in lines.split(|&b| b == separator).take(3).enumerate() {
        if text.is_empty() || text.len() > 16 {
            continue;
        }
        let y = 140 + 29 * index - 14 * count;
        let emphasis = info.level & (1 << index) != 0;
        let max_scale = if emphasis { 3 } else { 2 };
        let color = if emphasis { 0xffd683 } else { 0xfff6df };
        let scale = (192 / (6 * text.len())).min(max_scale);
        let left = 108 - (6 * text.len() - 1) * scale / 2;
        let Some(dx) = x.checked_sub(left) else {
            continue;
        };
        let col = dx / scale;
        if col % 6 >= 5 || col / 6 >= text.len() {
            continue;
        }
        let rows = notice::letter(if legacy {
            match text[col / 6] {
                b'~' => b'%',
                b'=' => b',',
                b'$' => b'/',
                other => other,
            }
        } else {
            text[col / 6]
        });
        for (i, bits) in rows.iter().enumerate() {
            if bits & (16 >> (col % 6)) != 0 {
                let bottom = 320 - y + 7 * scale / 2 - i * scale;
                out[bottom - scale..bottom].fill(rgb565(color));
            }
        }
    }
}

fn extended(flags: u8, b: &[u8; 33], x: usize, out: &mut [u16]) {
    let [styles, page, pages, graph, ..] = *b;
    let accent = rgb565([0xffd683, 0x80e9b3, 0xffac57, 0xff8a94][usize::from((flags >> 4) & 3)]);
    let content = &b[4..if graph == 255 { 20 } else { 33 }];
    let len = content
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(content.len());
    let lines = &content[..len];
    let rows = 1 + lines.iter().filter(|&&b| b == 10).count();
    let indicator = flags & 64 != 0;
    let y_end = match graph {
        0 if indicator => 177,
        0 => 187,
        255 => 132,
        _ => 159,
    };
    let spacing = 25;
    let height = (rows - 1) * spacing;
    let first = match flags & 3 {
        1 => 107,
        2 => y_end - 14 - height,
        _ => (94 + y_end - height) / 2,
    };
    for (i, line) in lines.split(|&v| v == 10).enumerate() {
        let y = first + spacing * i;
        let style = (styles >> (i * 2)) & 3;
        let (scale, color) = match style {
            1 => (2, accent),
            2 => (if line.len() <= 10 { 3 } else { 2 }, rgb565(0xfff6df)),
            3 => (2, rgb565(0x9fdbfa)),
            _ => (2, rgb565(0xd3e0f2)),
        };
        if line == b"---" {
            if (12..204).contains(&x) {
                out[319 - y] = accent;
            }
            continue;
        }
        let width = (line.len() * 6 - 1) * scale;
        let left = match (flags >> 2) & 3 {
            1 => 12,
            2 => 204 - width,
            _ => 108 - width / 2,
        };
        if let Some(dx) = x.checked_sub(left) {
            paint(line, y, dx, scale, color, out);
        }
    }
    if (12..204).contains(&x) {
        let dx = x - 12;
        if graph == 255 {
            let bins = &b[21..21 + usize::from(b[20])];
            let f = dx * (bins.len() - 1);
            let k = f / 191;
            let a = usize::from(bins[k]);
            let z = usize::from(*bins.get(k + 1).unwrap_or(&bins[k]));
            let h = (a * (191 - f % 191) + z * (f % 191)) / 191;
            out[150..151 + h].fill(rgb565(0x233d51));
            out[151 + h..154 + h].fill(accent);
        } else if graph > 0 {
            out[146..154].fill(if dx * 100 < usize::from(graph - 1) * 192 {
                accent
            } else {
                rgb565(0x374865)
            });
        }
        if indicator {
            let width = usize::from(pages).min(9);
            let selected = usize::from(page) * width / usize::from(pages);
            if let Some(j) = dx.checked_sub(96 - width * 5)
                && j < 10 * width
                && j % 10 < 7
            {
                out[136..139].fill(if j / 10 == selected {
                    accent
                } else {
                    rgb565(0x43556d)
                });
            }
        }
    }
}

fn paint(line: &[u8], y: usize, dx: usize, scale: usize, color: u16, out: &mut [u16]) {
    let col = dx / scale;
    let Some(&c) = line.get(col / 6) else {
        return;
    };
    if col % 6 >= 5 {
        return;
    }
    for (i, bits) in notice::letter(c).iter().enumerate() {
        if bits & (16 >> (col % 6)) != 0 {
            let bottom = 320 - y + 7 * scale / 2 - i * scale;
            out[bottom - scale..bottom].fill(color);
        }
    }
}
