use super::*;
mod office;
use crate::state::Idle;
pub(super) use office::changes;

fn text(asset: Asset, bytes: &[u8], x: usize, left: usize, center: usize, out: &mut [u16]) {
    let Some(mut dx) = x.checked_sub(left) else {
        return;
    };
    let small = asset.h == 20;
    let compact = !small && bytes.get(7).is_some_and(|&b| b != 0);
    for &byte in bytes {
        let c = match byte {
            0 => break,
            b'/' => b'-',
            b'Q' => b'^',
            b'~' => b'#',
            b'@' => b'$',
            other => other,
        };
        let space = c == b'_' || c == b' ';
        let id = usize::from(c.saturating_sub(b'!'));
        let advance = if space {
            if small || compact { 4 } else { 7 }
        } else {
            usize::from(IDLE_ADVANCE[usize::from(small)][id]).saturating_sub(usize::from(compact))
        };
        if dx < advance {
            if !space {
                let y = 320 - center - asset.h / 2;
                asset.column(false, id, dx).decode(&mut out[y..y + asset.h]);
            }
            break;
        }
        dx -= advance;
    }
}

pub(super) fn panel(d: &Data, info: &Idle, x: usize, out: &mut [u16]) {
    let title = match info.kind {
        b'W' => usize::from(info.level == 1),
        b'P' => 2,
        b'B' => 3,
        b'S' => 4,
        b'N' => 5,
        b'A' => 7,
        b'H' => 8,
        b'T' => 9,
        b'R' => 10,
        b'E' => 11,
        b'F' => 12,
        b'U' => 13,
        _ => 6,
    };
    IDLE_TILE.column(false, title, x).decode(&mut out[103..230]);
    if matches!(info.kind, b'X' | b'Y' | b'Z') {
        bulletin::column(info, x, out);
    } else if title >= 7 {
        office::render(info, d.epoch_ms, x, out);
    } else {
        if x < 150 {
            text(IDLE_BIG, &info.main, x, 18, 140, out);
        }
        text(IDLE_SMALL, &info.detail, x, 18, 169, out);
    }
    if d.last_date[0].is_ascii_digit() {
        text(IDLE_SMALL, &d.last_date, x, 73, 205, out);
        text(IDLE_SMALL, &d.range, x, 120, 205, out);
    } else {
        text(IDLE_SMALL, b"Kein Eintrag", x, 102, 205, out);
    }
    if title >= 7 || matches!(info.kind, b'X' | b'Y' | b'Z') {
        return;
    }
    if info.kind == b'P' && (97..147).contains(&x) && (x - 97) % 5 < 4 && info.main[0] != b'-' {
        let lit = (x - 97) / 5 < usize::from(info.level) || info.main.starts_with(b"100");
        out[175..186].fill(rgb565(if lit { 0x85cff4 } else { 0x394765 }));
    }
    if !(150..198).contains(&x) {
        return;
    }
    let u = (x - 150) / 3;
    let v = usize::from(info.level);
    let mut block = |a: usize, b: usize, w: usize, h: usize, c: u32| {
        if (a..a + w).contains(&u) {
            let top = if info.kind == b'N' { 201 } else { 210 };
            out[top - 3 * (b + h)..top - 3 * b].fill(rgb565(c));
        }
    };
    match info.kind {
        b'W' => {
            block(0, 0, 15, 15, 0xfff7e5);
            block(1, 1, 13, 13, 0x93d4f4);
            block(1, 7, 13, 1, 0xfdf6e4);
            block(7, 1, 1, 13, 0x355372);
            for i in 0..5 {
                block(9 + i, 5 - i, 1, 6 + 2 * i, 0x1e3854);
                block(9 + i, 6 - i, 1, 4 + 2 * i, 0xc1ebff);
            }
            block(9, 5, 1, 6, 0xfffcf0);
            block(14, 1, 1, 14, 0xfffcf0);
            block(10, 8, 2, 1, 0x42618c);
            block(0, 13, 6, 1, 0x4ab79b);
            block(1, 11, 3, 1, 0x4ab79b);
            block(4, 10, 1, 2, 0x80e4bf);
        }
        b'P' => {
            block(0, 0, 16, 16, 0x58718d);
            block(1, 1, 14, 14, 0xb5cce6);
            block(2, 2, 12, 12, 0x263e5a);
            block(2, 4, 12, 1, 0x76acd3);
            block(3, 12, 10, 1, 0xffefe0);
            let h = 1 + v / 3;
            block(5, 12 - h, 6, h, 0xffba70);
            block(6, 11 - h, 4, 1, 0xffdfad);
            let phase = (d.epoch_ms / 1000 % 8) as usize;
            let head = 4 + if info.main.starts_with(b"100") || info.main[0] == b'-' {
                0
            } else {
                phase.abs_diff(4)
            };
            block(head, 5, 4, 2, 0xffebce);
            block(head + 1, 7, 2, 1, 0xff9644);
            block(11, 14, 2, 1, 0x80e4bf);
        }
        b'B' => {
            let color = [0x65819f, 0x60baff, 0x66cc91, 0xffcf57, 0x87cebf][v.min(4)];
            block(3, 3, 10, 10, color);
            block(4, 13, 8, 1, color);
            for i in [5, 7, 9] {
                block(i, 5, 1, 6, 0x304966);
            }
            block(4, 14, 2, 1, 0xc3d2e3);
            block(10, 14, 2, 1, 0xc3d2e3);
            block(5, 0, 6, 1, 0xfff7e5);
            block(4, 1, 1, 1, 0xfff7e5);
            block(11, 1, 1, 1, 0xfff7e5);
            block(2, 2, 12, 1, 0xfff7e5);
            block(1, 3, 14, 1, color);
        }
        b'S' | b'N' => {
            if info.kind == b'N' {
                for step in 0..3 {
                    block(7 - step, step, 2 + 2 * step, 1, 0xfff4ce);
                }
                block(7, 3, 2, 2, 0xfff4ce);
                for edge in [0, 14] {
                    block(edge, 10, 2, 1, 0xffb354);
                }
                for edge in [2, 12] {
                    block(edge, 5, 2, 1, 0xffb354);
                }
                block(6, 6, 4, 1, 0xffb354);
                block(4, 7, 8, 1, 0xffd566);
                block(3, 8, 10, 2, 0xffe781);
                block(3, 10, 10, 1, 0xffb354);
                block(3, 11, 10, 1, 0xff8354);
            } else {
                let y = 11 - v.min(9);
                let color = if v <= 3 { 0xff884e } else { 0xffbc66 };
                let visible = 12 - y;
                block(4, y + 1, 8, 6.min(visible - 1), color);
                block(5, y, 6, 8.min(visible), color);
                block(5, y + 1, 6, 6.min(visible - 1), 0xffefb8);
                if v >= 3 {
                    block(1, y + 3, 2, 1, color);
                    block(13, y + 3, 2, 1, color);
                    if y >= 5 {
                        block(7, y - 3, 1, 2, color);
                    }
                }
            }
            block(0, 12, 16, 1, 0x8acdf8);
            block(3, 13, 10, 1, 0x487fa7);
            block(6, 14, 4, 1, 0x8acdf8);
        }
        _ => {
            for i in 0..4 {
                block(1, i + 1, i + 1, 5, 0xffad48);
                block(14 - i, i + 1, i + 1, 5, 0xffad48);
            }
            block(2, 3, 1, 2, 0xff8679);
            block(13, 3, 1, 2, 0xff8679);
            block(1, 5, 14, 6, 0xffbe66);
            block(2, 11, 12, 2, 0xffbe66);
            block(4, 13, 8, 1, 0xff9a4e);
            for i in [5, 7, 9] {
                block(i, 5, 1, 2, 0xde7138);
            }
            block(4, 10, 8, 3, 0xfff1d3);
            block(4, 8, 2, 2, 0x141f36);
            block(10, 8, 2, 2, 0x141f36);
            block(7, 10, 2, 1, 0xbf5954);
            for i in [0, 13] {
                block(i, 10, 3, 1, 0xb5cce6);
                block(i, 12, 3, 1, 0xb5cce6);
            }
        }
    }
}
