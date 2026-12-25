use super::{Canvas, Color, alpine, sky, weather_glass};

const PAPER: Color = 0xffefca;
const WOOD: Color = 0x9e543c;
const INK: Color = 0x40263a;
const GREEN: Color = 0x173e39;

fn shelf(c: &mut Canvas, y: usize, h: usize) {
    c.rect(0, y, 480, h, 0, WOOD);
    c.rect(0, y + 3, 480, h - 6, 0, 0xda8552);
    for i in 0..43 {
        c.rect(
            i * 91 % 441,
            y + 4 + i * 7 % (h - 10),
            9 + i * 13 % 30,
            2,
            0,
            if i % 3 == 0 { 0xfcb675 } else { 0xbf6747 },
        );
    }
}
fn plant(c: &mut Canvas, x: usize, y: usize) {
    for (dx, dy, w, h, col) in [
        (0, 9, 10, 14, 0x337055),
        (5, 4, 8, 11, 0x83a34a),
        (13, 0, 8, 23, 0x24574a),
        (16, 2, 4, 11, 0xaac359),
        (23, 9, 10, 14, 0x3e7340),
        (24, 7, 6, 9, 0x9cba56),
        (9, 14, 17, 12, 0x4c883f),
        (4, 24, 26, 17, INK),
        (2, 22, 30, 7, INK),
        (7, 29, 20, 9, 0xf5a353),
        (5, 24, 24, 3, 0xffd385),
        (22, 29, 5, 9, 0xce7041),
    ] {
        c.rect(x + dx, y + dy, w, h, 0, col);
    }
}
fn retreat(c: &mut Canvas, status: &str, active: bool) {
    c.rect(0, 4, 480, 133, 0, 0x00f800);
    shelf(c, 137, 31);
    for (i, len) in [7, 4, 6, 3, 2, 4, 2].into_iter().enumerate() {
        let x = 9 + i * 10;
        c.rect(x, 4, 3, len * 8, 0, 0x235444);
        for j in 0..len {
            let u = if (i + j) % 2 == 0 { x - 5 } else { x + 1 };
            let y = 4 + j * 8;
            c.rect(u, y, 7, 7, 0, 0x326141);
            c.rect(
                u + 2,
                y,
                4,
                5,
                0,
                if (i + 2 * j) % 3 == 0 {
                    0xa2bf4f
                } else {
                    0x6da447
                },
            );
            c.rect(u + 3, y + 6, 3, 3, 0, 0x326141);
        }
    }
    plant(c, 34, 107);
    for (i, col) in [0x447971, 0xe8a44b, 0x48716d, 0xc05839]
        .into_iter()
        .enumerate()
    {
        let x = 388 + i * 13;
        let y = [118, 113, 122, 126][i];
        c.rect(x, y, 15, 151 - y, 0, INK);
        c.rect(x + 3, y + 3, 9, 145 - y, 0, col);
        c.rect(x + 3, y + 7, 9, 3, 0, PAPER);
    }
    c.rect(0, 168, 480, 56, 0, PAPER);
    for x in [155, 333] {
        c.rect(x, 176, 2, 40, 0, 0xd18c60);
    }
    c.label(78, 196, 21., status, if active { 0xb11c34 } else { GREEN });
    c.label(
        244,
        182,
        15.,
        if active { "Aktuell" } else { "Zuletzt" },
        WOOD,
    );
    c.label(405, 182, 15., "Heute gesamt", WOOD);
    c.label(448, 205, 20., "h", GREEN);
}
fn office(c: &mut Canvas, status: &str, active: bool) {
    for x in (4..480).step_by(24) {
        c.rect(x, 0, 3, 200, 0, 0xdb7b55);
        c.rect(x + 3, 0, 2, 200, 0, 0xffbe80);
    }
    c.rect(0, 0, 480, 6, 0, 0xb56246);
    c.rect(9, 15, 245, 177, 0, WOOD);
    c.rect(13, 19, 237, 172, 0, PAPER);
    c.rect(17, 23, 229, 169, 0, INK);
    c.rect(265, 21, 202, 170, 7, WOOD);
    c.rect(268, 17, 196, 170, 6, INK);
    c.rect(272, 21, 188, 162, 3, PAPER);
    for x in (287..452).step_by(34) {
        c.rect(x, 10, 9, 20, 2, INK);
        c.rect(x + 3, 13, 3, 14, 0, 0xe9b692);
    }
    for y in [67, 126] {
        c.rect(294, y, 144, 2, 0, 0xe7b28a);
    }
    c.label(366, 48, 24., status, if active { 0xb11c34 } else { INK });
    c.label(
        366,
        85,
        16.,
        if active { "Aktuell" } else { "Zuletzt" },
        WOOD,
    );
    c.label(366, 142, 16., "Heute gesamt", WOOD);
    c.label(407, 165, 21., "h", INK);
    c.rect(21, 27, 221, 160, 0, 0x00f800);
    shelf(c, 190, 34);
    plant(c, 226, 155);
    c.rect(314, 206, 113, 7, 0, INK);
    c.rect(321, 207, 92, 4, 0, 0xffc963);
    c.rect(416, 207, 9, 4, 0, 0xff9890);
}
fn sign(c: &mut Canvas, mode: usize) {
    c.rect(
        20,
        7,
        440,
        1,
        0,
        if mode == 2 { 0xd45964 } else { 0x498177 },
    );
    let (a, b, sub) = match mode {
        2 => ("Im", "Meeting", "Bitte nicht stören"),
        1 => ("Kein", "Meeting", ""),
        _ => ("Status", "offen", ""),
    };
    c.label([101, 84, 54][mode], 52, 61., a, PAPER);
    c.label(if mode == 0 { 89 } else { 121 }, 114, 59., b, PAPER);
    c.label(117, 174, 25., sub, PAPER);
    c.rect(
        0,
        212,
        480,
        12,
        0,
        if mode == 2 { 0x641428 } else { 0x102e30 },
    );
}
pub(super) fn bake(save: &mut impl FnMut(&str, Canvas, bool)) {
    for (i, c) in "0123456789-,:. –".chars().enumerate() {
        let mut digit = Canvas::new(12, 26, PAPER);
        digit.label(6, 13, 22., &c.to_string(), INK);
        for p in &mut digit.p {
            *p &= 0xf8f8f8;
        }
        save(if i == 0 { "PAPER_DIGIT" } else { "" }, digit, false);
    }
    for phase in 0..5 {
        for (i, &weather) in b"SPCRNFWT".iter().enumerate() {
            let mut canvas = Canvas::new(480, 320, 0);
            sky(&mut canvas, phase, weather, true);
            alpine::paint(&mut canvas, phase, weather);
            weather_glass(&mut canvas, phase, weather);
            let mut glass = Canvas::new(126, 118, 0);
            for (j, p) in glass.p.iter_mut().enumerate() {
                *p = canvas.p[j / 126 * 960 + 2 * (114 + j % 126)];
            }
            save(
                if phase == 0 && i == 0 {
                    "ALPINE_VIEW"
                } else {
                    ""
                },
                glass,
                false,
            );
        }
    }
    for (name, bg) in [("RETREAT", GREEN), ("OFFICE", 0xf09b65), ("SIGN", 0x206156)] {
        for (mode, title) in ["Status offen", "Kein Meeting", "Im Meeting"]
            .iter()
            .enumerate()
        {
            let mut c = Canvas::new(
                480,
                224,
                if mode == 2 && name == "SIGN" {
                    0xae1831
                } else {
                    bg
                },
            );
            match name {
                "RETREAT" => retreat(&mut c, title, mode == 2),
                "OFFICE" => office(&mut c, title, mode == 2),
                _ => sign(&mut c, mode),
            }
            for p in &mut c.p {
                *p &= 0xf8f8f8;
            }
            save(if mode == 0 { name } else { "" }, c, false);
        }
    }
}
