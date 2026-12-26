use super::*;
use crate::notice::Overlay;

pub(super) fn letter(c: u8) -> [u8; 7] {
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
        129 => [0, 10, 31, 31, 14, 4, 0],
        130 => [14, 17, 27, 17, 27, 17, 14],
        131 => [14, 17, 27, 17, 21, 27, 14],
        132 => [17, 27, 31, 21, 31, 14, 0],
        133 => [4, 17, 14, 31, 14, 17, 4],
        134 => [10, 4, 0, 31, 21, 14, 31],
        135 => [2, 6, 12, 31, 6, 12, 8],
        136 => [4, 14, 14, 14, 31, 0, 4],
        137 => [0, 1, 1, 18, 10, 4, 0],
        138 => [4, 10, 10, 21, 17, 21, 31],
        139 => [0, 4, 2, 31, 2, 4, 0],
        140 => [0, 4, 8, 31, 8, 4, 0],
        141 => [4, 14, 21, 4, 4, 4, 0],
        142 => [0, 4, 4, 4, 21, 14, 4],
        143 => [4, 4, 31, 14, 14, 17, 0],
        144 => [3, 7, 13, 30, 30, 4, 16],
        145 => [31, 17, 29, 17, 29, 17, 31],
        146 => [0, 0, 0, 0, 0, 0, 21],
        147 => [0, 17, 10, 4, 10, 17, 0],
        148 => [14, 17, 17, 31, 31, 31, 31],
        149 => [0, 7, 3, 5, 20, 8, 31],
        150 => [16, 8, 5, 2, 7, 0, 31],
        151 => [4, 14, 31, 17, 21, 21, 31],
        152 => [14, 21, 31, 21, 17, 17, 31],
        153 => [14, 17, 17, 14, 4, 14, 4],
        154 => [17, 14, 21, 23, 17, 14, 17],
        155 => [14, 17, 17, 31, 27, 27, 31],
        156 => [14, 17, 16, 31, 27, 27, 31],
        157 => [2, 13, 17, 31, 0, 10, 20],
        158 => [4, 21, 14, 31, 14, 21, 4],
        159 => [0, 6, 9, 17, 31, 0, 0],
        160 => [6, 12, 24, 24, 25, 15, 6],
        161 => [4, 6, 14, 31, 21, 17, 14],
        162 => [5, 1, 20, 24, 28, 30, 31],
        163 => [7, 5, 5, 5, 29, 25, 0],
        164 => [0, 31, 17, 10, 21, 17, 31],
        165 => [10, 31, 17, 31, 21, 17, 31],
        166 => [17, 27, 21, 21, 21, 27, 17],
        167 => [30, 18, 18, 22, 18, 18, 31],
        168 => [4, 10, 10, 14, 21, 31, 14],
        169 => [4, 4, 14, 14, 31, 31, 14],
        170 => [0, 10, 17, 4, 14, 31, 10],
        171 => [4, 4, 12, 31, 31, 31, 14],
        172 => [14, 31, 31, 17, 31, 31, 14],
        173 => [31, 17, 17, 17, 31, 0, 31],
        174 => [0, 1, 1, 5, 5, 21, 21],
        175 => [31, 17, 10, 4, 10, 21, 31],
        177 => [4, 4, 31, 4, 4, 0, 31],
        178 => [12, 2, 4, 14, 0, 0, 0],
        179 => [14, 6, 2, 14, 0, 0, 0],
        181 => [0, 0, 17, 17, 19, 29, 16],
        183 => [0, 0, 0, 4, 0, 0, 0],
        192 => [8, 4, 14, 17, 31, 17, 17],
        193 => [2, 4, 14, 17, 31, 17, 17],
        194 => [4, 10, 14, 17, 31, 17, 17],
        195 => [10, 20, 14, 17, 31, 17, 17],
        197 => [4, 10, 14, 17, 31, 17, 17],
        198 => [15, 20, 20, 31, 20, 20, 23],
        199 => [14, 17, 16, 16, 17, 14, 4],
        200 => [8, 4, 31, 16, 30, 16, 31],
        201 => [2, 4, 31, 16, 30, 16, 31],
        202 => [4, 10, 31, 16, 30, 16, 31],
        203 => [10, 0, 31, 16, 30, 16, 31],
        204 => [8, 4, 14, 4, 4, 4, 14],
        205 => [2, 4, 14, 4, 4, 4, 14],
        206 => [4, 10, 14, 4, 4, 4, 14],
        207 => [10, 0, 14, 4, 4, 4, 14],
        209 => [10, 20, 17, 25, 21, 19, 17],
        210 => [8, 4, 14, 17, 17, 17, 14],
        211 => [2, 4, 14, 17, 17, 17, 14],
        212 => [4, 10, 14, 17, 17, 17, 14],
        213 => [10, 20, 14, 17, 17, 17, 14],
        215 => [0, 0, 17, 10, 4, 10, 17],
        216 => [15, 19, 21, 21, 21, 25, 30],
        217 => [8, 4, 17, 17, 17, 17, 14],
        218 => [2, 4, 17, 17, 17, 17, 14],
        219 => [4, 10, 17, 17, 17, 17, 14],
        221 => [2, 4, 17, 10, 4, 4, 4],
        224 => [8, 4, 14, 1, 15, 17, 15],
        225 => [2, 4, 14, 1, 15, 17, 15],
        226 => [4, 10, 14, 1, 15, 17, 15],
        227 => [10, 20, 14, 1, 15, 17, 15],
        229 => [4, 10, 14, 1, 15, 17, 15],
        230 => [0, 0, 26, 5, 31, 20, 15],
        231 => [0, 14, 17, 16, 17, 14, 4],
        232 => [8, 4, 14, 17, 31, 16, 14],
        233 => [2, 4, 14, 17, 31, 16, 14],
        234 => [4, 10, 14, 17, 31, 16, 14],
        235 => [10, 0, 14, 17, 31, 16, 14],
        236 => [8, 4, 0, 12, 4, 4, 14],
        237 => [2, 4, 0, 12, 4, 4, 14],
        238 => [4, 10, 0, 12, 4, 4, 14],
        239 => [10, 0, 0, 12, 4, 4, 14],
        241 => [10, 20, 0, 30, 17, 17, 17],
        242 => [8, 4, 0, 14, 17, 17, 14],
        243 => [2, 4, 0, 14, 17, 17, 14],
        244 => [4, 10, 0, 14, 17, 17, 14],
        245 => [10, 20, 0, 14, 17, 17, 14],
        247 => [0, 4, 0, 31, 0, 4, 0],
        248 => [0, 0, 15, 19, 21, 25, 30],
        249 => [8, 4, 0, 17, 17, 17, 15],
        250 => [2, 4, 0, 17, 17, 17, 15],
        251 => [4, 10, 0, 17, 17, 17, 15],
        253 => [2, 4, 17, 17, 15, 1, 14],
        255 => [10, 0, 17, 17, 15, 1, 14],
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
        let paged = msg.total > 1;
        let y = 56 + (if paged { 6 } else { 8 } - usize::from(msg.rows)) * 9;
        let accent = if day {
            rgb565(0x935100)
        } else {
            rgb565(0xffd683)
        };
        let secondary = if day {
            rgb565(0x125681)
        } else {
            rgb565(0xbde2ff)
        };
        for (row, line) in msg.lines[..usize::from(msg.rows)].iter().enumerate() {
            let color = if msg.emphasis & (1 << row) != 0 {
                accent
            } else if msg.secondary & (1 << row) != 0 {
                secondary
            } else {
                ink
            };
            text(col, x, (199, y + row * 18), line, color);
        }
        if paged {
            if msg.turning {
                text(col, x, (306, 174), b"...", ink);
            } else if msg.indicator {
                use core::fmt::Write;
                let mut label = crate::logbuf::Buf::<8>::new();
                if write!(label, "{}/{}", msg.page, msg.total).is_ok() {
                    let bytes = label.as_bytes();
                    text(col, x, (324 - bytes.len() * 6, 174), bytes, secondary);
                }
            }
            if msg.navigate && !msg.turning && msg.page > 1 {
                block(col, x, (190, 163, 274, 200), rgb565(0xffb451));
                text(col, x, (226, 174), b"<", rgb565(0x301b10));
            }
            if msg.navigate && !msg.turning && msg.page < msg.total {
                block(col, x, (374, 163, 458, 200), rgb565(0xffb451));
                text(col, x, (410, 174), b">", rgb565(0x301b10));
            }
        }
        if msg.snooze {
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
        }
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
    for c in (b'!'..=b'~')
        .chain(128..=145)
        .chain([176, 196, 214, 220, 223, 228, 246, 252])
    {
        assert_ne!(letter(c), [0; 7], "{c}");
    }
}

pub const UPDATE_LEFT: usize = 402;

pub fn update_column(update: crate::ota::Progress, x: usize, col: &mut [u16]) {
    if !(UPDATE_LEFT..474).contains(&x) {
        return;
    }
    let percent = update.percent;
    let mint = rgb565(0x7ce8c3);
    let bottom = if update.seconds.is_some() { 55 } else { 37 };
    block(col, x, (UPDATE_LEFT, 5, 474, bottom), mint);
    block(
        col,
        x,
        (UPDATE_LEFT + 1, 6, 473, bottom - 1),
        rgb565(0x101c30),
    );
    if let Some(sec) = update.seconds {
        let mut eta = [
            b'~',
            b'0' + (sec / 100) as u8,
            b'0' + (sec / 10 % 10) as u8,
            b'0' + (sec % 10) as u8,
            b's',
        ];
        let skip = usize::from(sec < 100) + usize::from(sec < 10);
        eta[skip] = b'~';
        text(col, x, (409 + skip * 6, 35), &eta[skip..], mint);
    }
    let dx = x.abs_diff(413);
    if dx <= 6 {
        if dx <= 1 {
            col[301..308].fill(mint);
        }
        let y = 320 - 21 + dx;
        col[y - 2..y + 1].fill(mint);
        col[293..295].fill(mint);
    }
    let digits = [b'1', b'0' + percent / 10 % 10, b'0' + percent % 10, b'%'];
    let start = usize::from(percent < 100) + usize::from(percent < 10);
    text(
        col,
        x,
        (422 + start * 6, 12),
        &digits[start..],
        rgb565(0xfff4d9),
    );
    if (411..465).contains(&x) {
        let filled = (54 * usize::from(percent)).div_ceil(100);
        col[288..290].fill(if x < 411 + filled {
            mint
        } else {
            rgb565(0x44556b)
        });
    }
}

#[test]
fn firmware_badge_stays_in_corner_and_fills_from_left() {
    use crate::ota::Progress;
    for percent in [0, 1, 9, 10, 50, 99, 100] {
        let mut filled = 0;
        for x in 0..480 {
            let mut col = [0; 320];
            update_column(
                Progress {
                    percent,
                    seconds: (1..100).contains(&percent).then_some(42),
                },
                x,
                &mut col,
            );
            assert!(col[..265].iter().all(|&c| c == 0));
            assert!(col[315..].iter().all(|&c| c == 0));
            if !(402..474).contains(&x) {
                assert_eq!(col, [0; 320]);
            }
            if (411..465).contains(&x) && col[288] == rgb565(0x7ce8c3) {
                filled += 1;
            }
        }
        assert_eq!(filled, (54 * usize::from(percent)).div_ceil(100));
    }
}
