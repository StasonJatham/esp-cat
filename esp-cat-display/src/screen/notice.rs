use super::*;
use crate::notice::Overlay;

fn letter(c: u8) -> [u8; 7] {
    match c {
        b'a' => [0, 0, 14, 1, 15, 17, 15],
        b'b' => [16, 16, 30, 17, 17, 17, 30],
        b'c' => [0, 0, 14, 16, 16, 16, 14],
        b'd' => [1, 1, 15, 17, 17, 17, 15],
        b'e' => [0, 0, 14, 17, 31, 16, 14],
        b'f' => [6, 8, 8, 28, 8, 8, 8],
        b'g' => [0, 14, 17, 17, 15, 1, 14],
        b'h' => [16, 16, 30, 17, 17, 17, 17],
        b'i' => [4, 0, 12, 4, 4, 4, 14],
        b'j' => [2, 0, 6, 2, 2, 18, 12],
        b'k' => [16, 16, 18, 20, 24, 20, 18],
        b'l' => [12, 4, 4, 4, 4, 4, 14],
        b'm' => [0, 0, 26, 21, 21, 17, 17],
        b'n' => [0, 0, 30, 17, 17, 17, 17],
        b'o' => [0, 0, 14, 17, 17, 17, 14],
        b'p' => [0, 30, 17, 17, 30, 16, 16],
        b'q' => [0, 15, 17, 17, 15, 1, 1],
        b'r' => [0, 0, 22, 25, 16, 16, 16],
        b's' => [0, 0, 15, 16, 14, 1, 30],
        b't' => [8, 8, 28, 8, 8, 9, 6],
        b'u' => [0, 0, 17, 17, 17, 19, 13],
        b'v' => [0, 0, 17, 17, 17, 10, 4],
        b'w' => [0, 0, 17, 17, 21, 21, 10],
        b'x' => [0, 0, 17, 10, 4, 10, 17],
        b'y' => [0, 17, 17, 17, 15, 1, 14],
        b'z' => [0, 0, 31, 2, 4, 8, 31],
        228 => [10, 0, 14, 1, 15, 17, 15],
        246 => [10, 0, 14, 17, 17, 17, 14],
        252 => [10, 0, 17, 17, 17, 19, 13],
        196 => [10, 0, 14, 17, 31, 17, 17],
        214 => [10, 14, 17, 17, 17, 17, 14],
        220 => [10, 0, 17, 17, 17, 17, 14],
        223 => [12, 18, 18, 20, 18, 17, 22],
        176 => [6, 9, 9, 6, 0, 0, 0],
        128 => [7, 8, 30, 8, 30, 8, 7],
        b'"' => [10, 10, 10, 0, 0, 0, 0],
        b'#' => [10, 10, 31, 10, 31, 10, 10],
        b'$' => [4, 15, 20, 14, 5, 30, 4],
        b'&' => [12, 18, 18, 12, 21, 18, 13],
        b'\'' => [4, 4, 8, 0, 0, 0, 0],
        b'*' => [0, 21, 14, 31, 14, 21, 0],
        b';' => [0, 6, 6, 0, 6, 4, 8],
        b'<' => [1, 2, 4, 8, 4, 2, 1],
        b'>' => [16, 8, 4, 2, 4, 8, 16],
        b'@' => [14, 17, 23, 21, 23, 16, 14],
        b'[' => [14, 8, 8, 8, 8, 8, 14],
        b'\\' => [16, 8, 8, 4, 2, 2, 1],
        b']' => [14, 2, 2, 2, 2, 2, 14],
        b'^' => [4, 10, 17, 0, 0, 0, 0],
        b'_' => [0, 0, 0, 0, 0, 0, 31],
        96 => [8, 4, 0, 0, 0, 0, 0],
        b'{' => [6, 8, 8, 16, 8, 8, 6],
        b'|' => [4, 4, 4, 4, 4, 4, 4],
        b'}' => [12, 2, 2, 1, 2, 2, 12],
        b'~' => [0, 0, 8, 21, 2, 0, 0],
        _ => widgets::glyph(c),
    }
}

fn text(col: &mut [u16], x: usize, xy: (usize, usize), s: &[u8], ink: u16) {
    let Some(dx) = x.checked_sub(xy.0) else {
        return;
    };
    let Some(&c) = s.get(dx / 12) else {
        return;
    };
    if dx % 12 >= 10 {
        return;
    }
    let bit = 16 >> (dx % 12 / 2);
    for (i, p) in letter(c).iter().enumerate() {
        if p & bit != 0 {
            let y = 320 - xy.1 - i * 2;
            col[y - 2..y].fill(ink);
        }
    }
}

fn block(col: &mut [u16], x: usize, bounds: (usize, usize, usize, usize), color: u16) {
    let (left, top, right, bottom) = bounds;
    if (left..right).contains(&x) {
        let inset = match (x - left).min(right - 1 - x) {
            0..=2 => 9,
            3..=5 => 6,
            6..=8 => 3,
            _ => 0,
        };
        col[320 - bottom + inset..320 - top - inset].fill(color);
    }
}

pub fn notice_column(
    view: &Overlay,
    day: bool,
    x: usize,
    col: &mut [u16],
    cache: &mut [usize; 12],
) {
    if view.count == 0 {
        return;
    }
    let center = if view.message.is_some() { 144 } else { 208 };
    if let Some(msg) = view.message.as_ref() {
        cache.fill(usize::MAX);
        let bg = if day { DAY_BG } else { NIGHT_BG };
        let ink = if day { DAY_FG } else { NIGHT_FG };
        let paper = if day {
            rgb565(0xffffff)
        } else {
            rgb565(0x222326)
        };
        col[56..280].fill(bg);
        if (0..180).contains(&x) {
            let mut sprite = [0u16; 224];
            let mut start = 0;
            for part in columns::SPRITE_PARTS {
                let band = part.column(day, Id::ReactWave.rest().sprite(), (x + 4) / 4);
                band.decode(&mut sprite[start..start + band.height]);
                start += band.height;
            }
            for i in 0..160 {
                col[72 + i] = sprite[12 + (i / 4) * 5];
            }
        }
        let border = if day {
            rgb565(0xd0cec8)
        } else {
            rgb565(0x505054)
        };
        block(col, x, (180, 44, 468, 260), border);
        block(col, x, (183, 47, 465, 257), paper);
        if (156..184).contains(&x) {
            let step = (x - 156) / 4 * 4;
            col[210..215 + step].fill(border);
            if step >= 4 {
                col[213..212 + step].fill(paper);
            }
        }
        let y = 56 + (8 - usize::from(msg.rows)) * 9;
        for (row, line) in msg.lines[..usize::from(msg.rows)].iter().enumerate() {
            text(col, x, (199, y + row * 18), line, ink);
        }
        block(
            col,
            x,
            (195, 207, 301, 247),
            if day {
                rgb565(0xeeeef1)
            } else {
                rgb565(0x38393d)
            },
        );
        text(col, x, (213, 220), b"Sp\xe4ter", ink);
        block(col, x, (313, 207, 453, 247), rgb565(0xffb451));
        let (left, label) = if msg.require_ack {
            (342, b"Gelesen".as_slice())
        } else {
            (372, b"OK".as_slice())
        };
        text(col, x, (left, 220), label, rgb565(0x301b10));
    }
    let dx = x.abs_diff(center);
    if dx <= 18 {
        cache.fill(usize::MAX);
        for y in 46usize..=82 {
            let r = dx * dx + y.abs_diff(64).pow(2);
            if r <= 324 {
                col[319 - y] = if r <= 256 {
                    rgb565(0xd62940)
                } else {
                    rgb565(0xffffff)
                };
            }
        }
        text(
            col,
            x,
            (center - 5, 57),
            &[b'0' + view.count],
            rgb565(0xffffff),
        );
    }
}

#[test]
fn all_message_characters_have_ink() {
    for c in (b'!'..=b'~').chain([128, 176, 196, 214, 220, 223, 228, 246, 252]) {
        assert_ne!(letter(c), [0; 7], "{c}");
    }
}
