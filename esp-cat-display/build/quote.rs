use super::{Canvas, Color, pixel_glyph};

const INK: Color = 0x14182c;
const GOLD: Color = 0xffc963;
const PAPER: Color = 0xfff2d5;
const MINT: Color = 0x81f1c1;
const PEACH: Color = 0xff9989;

fn digit(b: &mut Canvas, x: usize, ch: char) {
    for (row, bits) in pixel_glyph(ch).iter().enumerate() {
        for col in 0..5 {
            if bits & (16 >> col) != 0 {
                b.rect(
                    x + if ch == '€' { col * 2 } else { col * 5 / 2 },
                    3 + row * 3,
                    3,
                    3,
                    0,
                    INK,
                );
            }
        }
    }
}

fn base(soft: Color, fill: Color) -> Canvas {
    let mut b = Canvas::new(240, 38, soft);
    b.rect(1, 0, 238, 32, 7, INK);
    b.rect(3, 0, 234, 30, 5, GOLD);
    b.rect(5, 0, 230, 28, 3, INK);
    b.rect(1, 0, 238, 9, 0, INK);
    b.rect(3, 0, 234, 9, 0, GOLD);
    b.rect(5, 0, 230, 9, 0, INK);
    b.rect(6, 0, 228, 27, 0, fill);
    for i in 0..3 {
        b.rect(114 + i * 2, 31 + i * 2, 12 - 4 * i, 2, 0, INK);
    }
    b.rect(117, 30, 6, 3, 0, GOLD);
    b
}

pub(super) fn bake(soft: Color, save: &mut impl FnMut(&str, Canvas, bool)) {
    {
        let mut b = Canvas::new(240, 26, soft);
        b.rect(1, 0, 238, 26, 7, INK);
        b.rect(3, 2, 234, 24, 5, GOLD);
        b.rect(5, 4, 230, 22, 3, INK);
        b.rect(1, 12, 238, 14, 0, INK);
        for x in [3, 235] {
            b.rect(x, 12, 2, 14, 0, GOLD);
        }
        save("QUOTE_TOP", b, false);
    }
    for (name, color) in [("QUOTE_NAME", PAPER), ("QUOTE_TICKER", GOLD)] {
        for (i, ch) in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.-&_~!"
            .chars()
            .enumerate()
        {
            let mut b = Canvas::new(16, 26, INK);
            b.rect(0, 2, 16, 2, 0, GOLD);
            if ch == '!' {
                for x in [0, 5, 10] {
                    b.rect(x, 21, 3, 3, 0, color);
                }
            }
            if ch == '~' {
                b.rect(6, 8, 2, 14, 0, GOLD);
            }
            for (y, bits) in pixel_glyph(ch).iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 {
                        b.rect(col * 11 / 4, 7 + y * 7 / 3, 3, 3, 0, color);
                    }
                }
            }
            save(if i == 0 { name } else { "" }, b, false);
        }
    }
    for (i, color) in [MINT, PEACH].into_iter().enumerate() {
        let mut b = base(soft, PAPER);
        b.rect(123, 0, 111, 27, 0, color);
        b.rect(121, 0, 2, 27, 0, INK);
        digit(&mut b, 10, '€');
        for y in 0..5 {
            b.rect(
                130 - y,
                if i == 0 { 9 + y * 2 } else { 17 - y * 2 },
                2 + 2 * y,
                2,
                0,
                INK,
            );
        }
        save(if i == 0 { "QUOTE_BOT" } else { "" }, b, false);
    }
    for (name, color) in [
        ("QUOTE_PRICE", PAPER),
        ("QUOTE_GAIN", MINT),
        ("QUOTE_LOSS", PEACH),
    ] {
        for (i, ch) in "0123456789-,:. +%".chars().enumerate() {
            let mut b = Canvas::new(16, 38, soft);
            b.rect(0, 0, 16, 32, 0, INK);
            b.rect(0, 28, 16, 2, 0, GOLD);
            b.rect(0, 0, 16, 27, 0, color);
            digit(&mut b, 1, ch);
            save(if i == 0 { name } else { "" }, b, false);
        }
    }
}
