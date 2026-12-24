use super::Canvas;
use super::Color;
use crate::pet::art::*;

pub struct BubbleSpec<'a> {
    pub kind: BubbleKind,
    pub icon: BubbleIcon,
    pub text: &'a str,
    pub value: &'a str,
    pub secondary: &'a str,
}

pub fn glyph(c: char) -> [u8; 7] {
    match c.to_ascii_uppercase() {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        ',' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100, 0b01000,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110,
        ],
        ':' => [
            0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
        ],
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '%' => [
            0b11000, 0b11001, 0b00010, 0b00100, 0b01000, 0b10011, 0b00011,
        ],
        '&' => [
            0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101,
        ],
        '€' => [
            0b00110, 0b01001, 0b11100, 0b01000, 0b11100, 0b01001, 0b00110,
        ],
        '!' => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
        '?' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100,
        ],
        '/' => [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
        '_' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111,
        ],
        _ => [0; 7],
    }
}

fn put(c: &mut Canvas, x: i32, y: i32, color: Color) {
    if x >= 0 && x < c.w as i32 && y >= 0 && y < c.h as i32 {
        c.p[y as usize * c.w + x as usize] = color;
    }
}

pub fn text_width(text: &str, scale: usize) -> i32 {
    text.chars().count() as i32 * 6 * scale as i32
}

pub fn draw_text(c: &mut Canvas, x: i32, y: i32, scale: usize, text: &str, ink: Color) {
    let mut cx = x;
    for ch in text.chars() {
        for (ry, row) in glyph(ch).iter().enumerate() {
            for rx in 0..5 {
                if row & (1 << (4 - rx)) == 0 {
                    continue;
                }
                for py in 0..scale {
                    for px in 0..scale {
                        put(
                            c,
                            cx + (rx * scale + px) as i32,
                            y + (ry * scale + py) as i32,
                            ink,
                        );
                    }
                }
            }
        }
        cx += 6 * scale as i32;
    }
}

fn round_rect(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, color: Color) {
    for j in 0..h {
        for i in 0..w {
            let dx = r - i.min(w - 1 - i);
            let dy = r - j.min(h - 1 - j);
            if dx.max(0) * dx.max(0) + dy.max(0) * dy.max(0) <= r * r {
                put(c, x + i, y + j, color);
            }
        }
    }
}

fn icon(c: &mut Canvas, icon: BubbleIcon, x: i32, y: i32, accent: Color, ink: Color) {
    let up = 2;
    match icon {
        BubbleIcon::None => {}
        BubbleIcon::StockUp | BubbleIcon::StockDown => {
            let d = if icon == BubbleIcon::StockUp { -1 } else { 1 };
            for i in 0..=8 {
                put(c, x + 7 - i, y + 12 - i, accent);
            }
            for i in 0..=4 {
                put(c, x + 3 + i, y + 4 + d * (i - 2), accent);
                put(c, x + 11 - i, y + 4 + d * (2 - i), accent);
            }
            put(c, x + 7, y + 6 + d * up, ink);
        }
        BubbleIcon::Coffee => {
            round_rect(c, x + 1, y + 4, 10, 8, 2, ink);
            round_rect(c, x + 3, y + 6, 6, 4, 1, accent);
            put(c, x + 12, y + 6, ink);
            put(c, x + 13, y + 7, ink);
            put(c, x + 12, y + 9, ink);
        }
        BubbleIcon::Heart => {
            let rows = [
                ".##.##.", "#######", "#######", ".#####.", "..###..", "...#...",
            ];
            for (j, row) in rows.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    if ch == b'#' {
                        put(c, x + i as i32, y + 4 + j as i32, accent);
                    }
                }
            }
        }
        BubbleIcon::Sleep => {
            draw_text(c, x + 1, y + 3, 1, "ZZ", accent);
            draw_text(c, x + 7, y + 9, 1, "Z", ink);
        }
        BubbleIcon::Bell => {
            let rows = [
                "..###..", ".#####.", ".#####.", "#######", "#######", "..###..", "...#...",
            ];
            for (j, row) in rows.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    if ch == b'#' {
                        put(c, x + i as i32, y + 3 + j as i32, accent);
                    }
                }
            }
        }
        BubbleIcon::Star | BubbleIcon::Sparkle => {
            let rows = [
                "...#...", "..###..", "#######", ".#####.", "..###..", ".##.##.", ".#...#.",
            ];
            for (j, row) in rows.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    if ch == b'#' {
                        put(c, x + i as i32, y + 3 + j as i32, accent);
                    }
                }
            }
        }
        BubbleIcon::Note => {
            let rows = [
                "..####", "..#..#", "..#..#", "..#..#", "###.##", "###.##", ".#...#",
            ];
            for (j, row) in rows.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    if ch == b'#' {
                        put(c, x + i as i32, y + 3 + j as i32, accent);
                    }
                }
            }
        }
    }
}

pub fn draw_bubble(
    spec: BubbleSpec,
    paper: Color,
    bubble: Color,
    fg: Color,
    accent: Color,
) -> Canvas {
    let mut c = Canvas::new(240, 64, paper);
    if spec.kind == BubbleKind::None {
        return c;
    }
    round_rect(&mut c, 4, 4, 232, 42, 18, bubble);
    match spec.kind {
        BubbleKind::Thought | BubbleKind::Quote => {
            round_rect(&mut c, 122, 48, 9, 9, 4, bubble);
            round_rect(&mut c, 111, 57, 5, 5, 2, bubble);
        }
        BubbleKind::Speech => {
            round_rect(&mut c, 112, 44, 16, 10, 4, bubble);
            round_rect(&mut c, 118, 50, 6, 10, 2, bubble);
        }
        BubbleKind::None => {}
    }
    let has_second = !spec.value.is_empty() || !spec.secondary.is_empty();
    if spec.icon != BubbleIcon::None {
        icon(&mut c, spec.icon, 11, 18, accent, fg);
    }
    let text_off = if spec.icon != BubbleIcon::None { 12 } else { 0 };
    let tw = text_width(spec.text, 2);
    draw_text(
        &mut c,
        (120 - tw / 2 + text_off).clamp(18, 220 - tw),
        if has_second { 8 } else { 19 },
        2,
        spec.text,
        fg,
    );
    if has_second {
        if !spec.value.is_empty() {
            draw_text(&mut c, 54 + text_off / 2, 30, 2, spec.value, fg);
        }
        if !spec.secondary.is_empty() {
            let sw = text_width(spec.secondary, 2);
            draw_text(&mut c, (228 - sw).max(120), 30, 2, spec.secondary, accent);
        }
    }
    c
}
