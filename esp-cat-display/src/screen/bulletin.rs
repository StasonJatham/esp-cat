use super::{glyph, rgb565, room};
use crate::state::Idle;

pub(super) fn column(info: &Idle, x: usize, out: &mut [u16]) {
    out[133..226].fill(room::PANEL);
    let mut buffer = [0; 33];
    buffer[..11].copy_from_slice(&info.main);
    if info.detail[0] != b'_' || info.detail[1] != 0 {
        buffer[11..].copy_from_slice(&info.detail);
    }
    let len = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    let lines = &buffer[..len];
    let count = lines.iter().filter(|&&b| b == b'@').count().min(2);
    for (index, text) in lines.split(|&b| b == b'@').take(3).enumerate() {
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
        let rows = glyph(match text[col / 6] {
            b'~' => b'%',
            b'=' => b',',
            b'$' => b'/',
            other => other,
        });
        for (i, bits) in rows.iter().enumerate() {
            if bits & (16 >> (col % 6)) != 0 {
                let bottom = 320 - y + 7 * scale / 2 - i * scale;
                out[bottom - scale..bottom].fill(rgb565(color));
            }
        }
    }
}
