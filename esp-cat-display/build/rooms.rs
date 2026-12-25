#[path = "office.rs"]
mod office;
#[path = "scenes.rs"]
mod scenes;
use super::{Canvas, Color};
#[path = "alpine.rs"]
mod alpine;

const PANEL: Color = 0x141f36;
const SKY: [[Color; 7]; 5] = [
    [
        0x6383b4, 0x93acc9, 0xcbbcca, 0xf3b599, 0xffc18c, 0xffdc9e, 0xffebc3,
    ],
    [
        0x3288ba, 0x499ece, 0x66badd, 0x8bcfe6, 0xa2dfe8, 0xbfeae7, 0xe9f9e9,
    ],
    [
        0x356fa5, 0x578dbc, 0x83aacc, 0xa3bbc9, 0xeec296, 0xffcf85, 0xffe6b9,
    ],
    [
        0x292d60, 0x51447c, 0x85528b, 0xc76880, 0xef8270, 0xffac69, 0xffdc93,
    ],
    [
        0x132142, 0x192c54, 0x1f3567, 0x264276, 0x34518a, 0x46649e, 0x6976aa,
    ],
];

fn block(c: &mut Canvas, x: usize, y: usize, w: usize, h: usize, color: Color) {
    c.rect(2 * x, 2 * y, 2 * w, 2 * h, 0, color);
}

fn sky(c: &mut Canvas, phase: usize, weather: u8, panorama: bool) {
    let colors = SKY[phase];
    for (i, color) in colors.into_iter().enumerate() {
        block(c, 114, i * 14, 126, 14, color);
    }
    block(c, 114, 98, 126, 20, colors[6]);
    if phase == 4 && matches!(weather, b'S' | b'P' | b'W') {
        for i in 0..45 {
            let x = 116 + i * 47 % 122;
            let y = 2 + i * (13 + i) % 56;
            block(c, x, y, 1, 1, 0x93b7dc);
            if i % 7 == 0 {
                block(c, x - 1, y, 3, 1, 0xb4d7ed);
                block(c, x, y - 1, 1, 3, 0xb4d7ed);
            }
        }
    }
    if panorama && matches!(weather, b'S' | b'P' | b'W') {
        let (cx, cy) = [(149, 29), (149, 22), (204, 23), (204, 32), (204, 23)][phase];
        for x in cx - 6..=cx + 6 {
            for y in cy - 20..=cy + 20 {
                let dx = (x as i32 - cx as i32) * 34;
                let dy = (y as i32 - cy as i32) * 10;
                let r = dx * dx + dy * dy;
                if r <= 40000 && !(phase == 4 && (dx - 92).pow(2) + (dy + 60).pow(2) < 33400) {
                    block(
                        c,
                        x,
                        y,
                        1,
                        1,
                        if phase == 4 {
                            0xfff5cd
                        } else if r < 32500 {
                            0xfff2b3
                        } else {
                            0xffc169
                        },
                    );
                }
            }
        }
    } else if matches!(weather, b'S' | b'P' | b'W') {
        let (x, y) = [(203, 46), (210, 28), (204, 35), (199, 41), (206, 33)][phase];
        for u in 0_usize..25 {
            for v in 0_usize..25 {
                let r = u.abs_diff(12).pow(2) + v.abs_diff(12).pow(2);
                if r > 144 || (phase == 4 && u.abs_diff(17).pow(2) + v.abs_diff(8).pow(2) <= 121) {
                    continue;
                }
                let color = if phase == 4 {
                    0xfff5cd
                } else if r < 100 {
                    0xfff2b3
                } else {
                    0xffc169
                };
                block(c, x + u - 12, y + v - 12, 1, 1, color);
            }
        }
    }
    let light = if phase == 4 { 0x6676a6 } else { colors[6] };
    if weather == b'P' {
        cloud(c, 124, 55, 26, light);
        cloud(c, 199, 46, 33, light);
        cloud(c, 152, 23, 24, light);
    } else if weather == b'W' {
        for (x, y, w) in [
            (118, 49, 32),
            (137, 54, 24),
            (189, 29, 25),
            (195, 33, 14),
            (215, 41, 20),
        ] {
            block(c, x, y, w, 1, light);
            block(c, x + w - 2, y - 2, 3, 2, light);
        }
    } else if matches!(weather, b'C' | b'R' | b'N' | b'F') {
        let color = if weather == b'R' {
            0x43506b
        } else if phase >= 3 {
            0x485888
        } else {
            0xe4e9e9
        };
        for (x, y, w) in [
            (115, 23, 43),
            (149, 26, 39),
            (182, 20, 47),
            (204, 28, 35),
            (177, 43, 35),
            (116, 58, 51),
            (201, 72, 36),
        ] {
            cloud(c, x, y, w, color);
            block(
                c,
                x + 4,
                y + 2,
                w - 8,
                2,
                if phase >= 3 { 0x38456c } else { 0x93acc9 },
            );
        }
    }
}

fn cloud(c: &mut Canvas, x: usize, y: usize, w: usize, color: Color) {
    block(c, x, y - 1, w, 3, color);
    block(c, x + 4, y - 4, w - 8, 4, color);
    block(c, x + 7, y - 7, w / 3, 4, color);
    block(c, x + w / 2, y - 5, w / 4, 2, color);
}

fn city(c: &mut Canvas, phase: usize) {
    let (back, front, dark, unlit) = if phase >= 3 {
        (0x494879, 0x252d53, 0x141f3d, 0x48507c)
    } else {
        (0x738a99, 0xa46e59, 0x654757, 0x604855)
    };
    for i in 0..21 {
        let x = 114 + i * 6;
        let h = 39 + (i * 11) % 21;
        block(c, x, 114 - h, 6, h, back);
        for j in (3..h).step_by(5) {
            block(c, x + 1, 114 - h + j, 2, 2, unlit);
        }
    }
    let x = 127;
    block(c, x, 21, 1, 35, dark);
    block(c, x, 20, 1, 2, 0xff8154);
    for y in [25, 29, 33] {
        block(c, x, y, 1, 2, 0xffe6b9);
    }
    block(c, x - 1, 36, 3, 58, dark);
    block(c, x - 2, 54, 5, 39, dark);
    block(c, x - 3, 40, 7, 3, dark);
    c.rect((x - 6) * 2, 84, 26, 24, 10, dark);
    block(c, x - 6, 47, 13, 2, 0xd78969);
    block(c, x - 3, 44, 3, 1, 0xffe6b9);
    let copper = if phase >= 3 { 0x497381 } else { 0x48827f };
    for x in [214, 233] {
        block(c, x, 58, 6, 22, dark);
        block(c, x + 1, 55, 4, 4, copper);
        block(c, x + 2, 52, 2, 4, dark);
        block(c, x + 2, 61, 2, 4, 0xffc169);
    }
    block(c, 219, 52, 15, 25, dark);
    block(c, 226, 35, 1, 10, dark);
    block(c, 225, 39, 3, 4, copper);
    for (y, w) in [(43, 3), (45, 5), (48, 7), (52, 8)] {
        block(c, 226 - w, y, w * 2 + 1, 4, copper);
        block(c, 226 - w + 2, y, 1, 3, 0x87b2a1);
    }
    for x in (221..234).step_by(4) {
        block(c, x, 58, 2, 5, 0xffd18a);
    }
    for i in 0..14 {
        let x = 114 + i * 9;
        let h = 30 + i * 7 % 20;
        block(c, x, 114 - h, 9, h + 4, front);
        block(c, x, 113 - h, 9, 2, dark);
        block(c, x + 2, 111 - h, 3, 2, dark);
        for j in (3..h + 2).step_by(5) {
            for k in [1, 5] {
                let lit = (i + j + k) % 3 == 0;
                let col = match (phase >= 3, lit) {
                    (_, false) => unlit,
                    (true, true) => 0xffc169,
                    (false, true) => 0xffe6b9,
                };
                block(c, x + k, 114 - h + j, 2, 3, col);
            }
        }
    }
}

fn weather_glass(c: &mut Canvas, phase: usize, weather: u8) {
    if weather == b'N' {
        block(c, 114, 116, 126, 2, 0xe4e9e9);
    } else if weather == b'F' {
        let mist = if phase >= 3 { 0x6976aa } else { 0xbfeae7 };
        for i in 0..10 {
            block(c, 114 + i * 43 % 49, 31 + 8 * i, 77, 2 + i % 4, mist);
        }
    }
}

const GLASS_LEFT: usize = 114;
const GLASS_WIDTH: usize = 240 - GLASS_LEFT;
const GLASS_HEIGHT: usize = 118;

fn window(c: &mut Canvas) {
    block(c, 0, 0, 108, 118, PANEL);
    block(c, 108, 0, 2, 118, 0x905146);
    block(c, 110, 0, 3, 118, PANEL);
    block(c, 110, 0, 1, 118, 0xefaa6b);
    block(c, 113, 0, 1, 118, 0x486898);
    let half = GLASS_WIDTH / 2;
    let x_mid = GLASS_LEFT + half;
    let y_mid = GLASS_HEIGHT / 2;
    block(c, x_mid - 2, 0, 3, GLASS_HEIGHT, PANEL);
    block(c, x_mid + 1, 0, 1, GLASS_HEIGHT, 0x486898);
    block(c, GLASS_LEFT, y_mid - 2, GLASS_WIDTH, 4, PANEL);
    block(c, GLASS_LEFT, y_mid - 2, GLASS_WIDTH, 1, 0x7492bb);
}

fn desk(c: &mut Canvas) {
    block(c, 0, 118, 240, 22, 0x734240);
    block(c, 0, 118, 240, 2, 0xdc8750);
    block(c, 0, 122, 240, 1, 0x975044);
    for i in 0..44 {
        block(c, i * 67 % 222, 123 + i * 9 % 16, 3 + i % 11, 1, 0x965146);
    }
    for (x, y, w, h, color) in [
        (109, 124, 120, 14, 0x392734),
        (110, 122, 118, 13, 0x984637),
        (111, 122, 116, 8, 0xe38143),
    ] {
        c.rect(x * 2, y * 2, w * 2, h * 2, 5, color);
    }
    for i in (114..226).step_by(9) {
        block(c, i, 129, 4, 5, 0xffb666);
        block(c, i, 127, 4, 2, 0xffe19b);
    }
    block(c, 6, 128, 98, 3, 0x502e36);
    block(c, 4, 110, 100, 20, 0x38243a);
    block(c, 5, 109, 98, 20, 0xc07b53);
    block(c, 6, 110, 96, 18, PANEL);
    block(c, 0, 140, 240, 20, 0x0e192c);
}

pub(super) fn paint(c: &mut Canvas, phase: usize, weather: u8, mountains: bool) {
    if matches!(weather, b'2' | b'3') {
        let colors = if weather == b'3' {
            [
                0x1b1933, 0x362040, 0x682540, 0xac3541, 0xef5936, 0xff9654, 0x703246,
            ]
        } else {
            [
                0x152039, 0x242745, 0x49405b, 0x795061, 0xb05a4d, 0xda805a, 0x673e57,
            ]
        };
        for (i, col) in colors.into_iter().enumerate() {
            block(c, 114, i * 17, 126, 17, col);
        }
    } else {
        sky(c, phase, weather, false);
    }
    if mountains {
        alpine::paint(c, phase, weather);
    } else {
        city(c, phase);
    }
    weather_glass(c, phase, weather);
    window(c);
    desk(c);
}

pub(super) fn bake(save: &mut impl FnMut(&str, Canvas, bool), advances: &mut [[u8; 90]; 2]) {
    scenes::bake(save);
    for (i, (title, color)) in [
        ("Zuletzt gelüftet", 0x80e4bf),
        ("Fenster offen", 0x80e4bf),
        ("3D-Druck", 0x85cff4),
        ("Nächste Abholung", 0xbccee4),
        ("Bis Sonnenuntergang", 0xffbd66),
        ("Bis Sonnenaufgang", 0xffcb87),
        ("Katze im Flur", 0xffbd66),
        ("Im Büro", 0x85cff4),
        ("Büro heute belegt", 0x80e4bf),
        ("Temperatur im Büro", 0xffbd66),
        ("PC & Serverschrank", 0xb5cce6),
        ("", 0),
        ("", 0),
        ("", 0),
    ]
    .into_iter()
    .enumerate()
    {
        let mut tile = Canvas::new(216, 127, PANEL);
        for y in [0, 99] {
            tile.rect(18, y, 180, 1, 0, 0x425371);
        }
        if !title.is_empty() {
            tile.label(-18, 17, 17., title, color);
        }
        office::paint(&mut tile, i);
        tile.label(-18, 109, 11., "Letztes", 0xb5cce6);
        tile.label(-18, 120, 11., "Meeting", 0xb5cce6);
        save(if i == 0 { "IDLE_TILE" } else { "" }, tile, false);
    }
    office::digits(save);
    for (key, w, h, size, ink) in [
        ("IDLE_BIG", 28, 32, 29., 0xfff6df),
        ("IDLE_SMALL", 18, 20, 16., 0xb5cce6),
    ] {
        for c in b'!'..=b'z' {
            let mut line = Canvas::new(w, h, PANEL);
            if !c.is_ascii_alphanumeric() && !b"!.:-#$^".contains(&c) {
                save("", line, false);
                continue;
            }
            let character = match c {
                b'!' => '%',
                b'^' => 'ö',
                b'#' => 'ü',
                b'$' => 'ä',
                _ => char::from(c),
            };
            line.label(-1, (h / 2) as i32, size, &character.to_string(), ink);
            let inked = |x: &usize| line.p.chunks_exact(w).any(|row| row[*x] != PANEL);
            let first = (0..w).find(inked).unwrap_or(0);
            let last = (0..w).rfind(inked).unwrap_or(0);
            let span = last - first + 1;
            for row in line.p.chunks_exact_mut(w) {
                row.rotate_left(first);
            }
            advances[usize::from(h == 20)][usize::from(c - b'!')] =
                (span + if h == 20 { 1 } else { 2 }).min(w) as u8;
            save(if c == b'!' { key } else { "" }, line, false);
        }
    }

    for mountains in [false, true] {
        for phase in 0..5 {
            let codes: &[u8] = if phase == 4 {
                b"SPCRNFWT23"
            } else {
                b"SPCRNFWT"
            };
            for &weather in codes {
                let mut canvas = Canvas::new(480, 320, PANEL);
                paint(&mut canvas, phase, weather, mountains);
                let mut half = Canvas::new(240, 140, 0);
                for (i, pixel) in half.p.iter_mut().enumerate() {
                    *pixel = canvas.p[(i / 240) * 960 + 2 * (i % 240)];
                }
                if !mountains && phase == 0 && weather == b'S' {
                    save("INTERIOR", half, false);
                }
                let mut glass = Canvas::new(126, 118, 0);
                for (y, line) in glass.p.chunks_exact_mut(126).enumerate() {
                    for (i, pixel) in line.iter_mut().enumerate() {
                        *pixel = canvas.p[y * 960 + 2 * (114 + i)];
                    }
                }
                save(
                    if !mountains && phase == 0 && weather == b'S' {
                        "WINDOW"
                    } else {
                        ""
                    },
                    glass,
                    false,
                );
            }
        }
    }
    for (state, title) in ["Status offen", "Kein Meeting"].iter().enumerate() {
        let mut label = Canvas::new(216, 112, PANEL);

        label.rect(18, 0, 180, 1, 0, 0x425371);
        label.label(108, 26, 27., title, 0xffdb90);
        label.label(45, 65, 16., "Zuletzt", 0xb5cce6);
        label.label(70, 99, 16., "Heute gesamt", 0xb5cce6);
        label.label(193, 99, 18., "h", 0xd4ecfa);
        for p in &mut label.p {
            if *p != PANEL {
                *p &= 0xf8f8f8;
            }
        }
        save(if state == 0 { "ROOM_LABELS" } else { "" }, label, false);
    }
    let mut sign = Canvas::new(216, 218, PANEL);
    for (i, w) in [6, 10, 12, 14, 14, 16, 16, 16, 16, 16, 16, 14, 14, 12, 10, 6]
        .into_iter()
        .enumerate()
    {
        sign.rect(58 - 3 * w, 10 + 6 * i, 6 * w, 6, 0, 0xeb6958);
    }
    sign.rect(28, 49, 60, 18, 0, 0xfff6e8);
    sign.label(127, 41, 23., "Im", 0xffedc5);
    sign.label(160, 72, 25., "Meeting", 0xfff6e8);
    sign.rect(13, 114, 190, 1, 0, 0x435574);
    sign.label(37, 136, 17., "Dauer", 0xb5cce6);
    sign.label(59, 163, 14., "Heute gesamt", 0xb5cce6);
    sign.label(198, 163, 15., "h", 0xb5cce6);
    for p in &mut sign.p {
        if *p != PANEL {
            *p &= 0xf8f8f8;
        }
    }
    save("ROOM_MEETING", sign, false);
}
