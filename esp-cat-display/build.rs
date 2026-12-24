#[path = "build/labels.rs"]
mod labels;
use std::{env, fs, path::PathBuf};
#[path = "build/accessories.rs"]
mod accessories;
#[path = "build/animation.rs"]
mod animation;
#[path = "build/cat.rs"]
mod cat;
#[path = "build/duration.rs"]
mod duration;
#[path = "build/json.rs"]
mod json;
#[path = "src/pet/bake.rs"]
pub mod pet;
#[path = "art/tabby/mod.rs"]
pub mod tabby;
type Color = u32;
pub struct Canvas {
    w: usize,
    h: usize,
    p: Vec<Color>,
}
impl Canvas {
    fn new(w: usize, h: usize, bg: Color) -> Self {
        Self {
            w,
            h,
            p: vec![bg; w * h],
        }
    }
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, r: usize, color: Color) {
        for j in 0..h {
            for i in 0..w {
                let dx = r.saturating_sub(i.min(w - 1 - i));
                let dy = r.saturating_sub(j.min(h - 1 - j));
                if dx * dx + dy * dy <= r * r {
                    self.p[(y + j) * self.w + x + i] = color;
                }
            }
        }
    }
    fn label(&mut self, cx: i32, cy: i32, size: f32, text: &str, ink: Color) {
        labels::draw(cx, cy, size, text, |x, y, v| {
            if x >= 0 && x < self.w as i32 && y >= 0 && y < self.h as i32 {
                let bg = &mut self.p[y as usize * self.w + x as usize];
                let mut rgb = 0;
                for shift in [0, 8, 16] {
                    let ch = |c: Color| ((c >> shift) & 255u32) as f32;
                    rgb |= ((ch(*bg) * (1. - v) + ch(ink) * v).round() as u32) << shift;
                }
                *bg = rgb;
            }
        });
    }
    fn pixel_text(&mut self, x: i32, y: i32, scale: usize, text: &str, ink: Color) {
        let mut cx = x;
        for ch in text.chars() {
            for (ry, row) in pixel_glyph(ch).iter().enumerate() {
                for rx in 0..5 {
                    if row & (1 << (4 - rx)) == 0 {
                        continue;
                    }
                    for py in 0..scale {
                        for px in 0..scale {
                            let u = cx + (rx * scale + px) as i32;
                            let v = y + (ry * scale + py) as i32;
                            if u >= 0 && u < self.w as i32 && v >= 0 && v < self.h as i32 {
                                self.p[v as usize * self.w + u as usize] = ink;
                            }
                        }
                    }
                }
            }
            cx += 6 * scale as i32;
        }
    }
    fn emit(self, out: &mut Vec<u8>) {
        for x in 0..self.w {
            for y in (0..self.h).rev() {
                let c = self.p[y * self.w + x];
                let rgb = (((c >> 8) & 0xf800) | ((c >> 5) & 0x7e0) | ((c >> 3) & 31)) as u16;
                out.extend(rgb.to_be_bytes());
            }
        }
    }
}
impl Canvas {
    fn line(&mut self, a: (i32, i32), b: (i32, i32), weight: f32, ink: Color) {
        let (x, y) = (a.0 as f32, a.1 as f32);
        let (u, v) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        for j in (a.1.min(b.1) - 5)..=(a.1.max(b.1) + 5) {
            for i in (a.0.min(b.0) - 5)..=(a.0.max(b.0) + 5) {
                let (dx, dy) = (i as f32 - x, j as f32 - y);
                let t = ((dx * u + dy * v) / (u * u + v * v).max(0.01)).clamp(0., 1.);
                let f = (weight / 2. + 0.5 - (dx - t * u).hypot(dy - t * v)).clamp(0., 1.);
                if f == 0. {
                    continue;
                }
                let p = &mut self.p[j as usize * self.w + i as usize];
                *p = [0, 8, 16]
                    .iter()
                    .map(|&s| {
                        let ch = |c: Color| ((c >> s) & 255u32) as f32;
                        ((ch(ink) * f + ch(*p) * (1. - f)) as u32) << s
                    })
                    .sum();
            }
        }
    }
    fn path(&mut self, x: i32, y: i32, pts: &[(i32, i32)], w: f32, c: Color) {
        for ab in pts.windows(2) {
            self.line((x + ab[0].0, y + ab[0].1), (x + ab[1].0, y + ab[1].1), w, c);
        }
    }
    fn icon(&mut self, x: i32, y: i32, n: usize, c: Color) {
        if n == 0 {
            self.path(
                x,
                y,
                &[
                    (-3, 3),
                    (-3, -8),
                    (-2, -10),
                    (0, -11),
                    (2, -10),
                    (3, -8),
                    (3, 3),
                    (5, 5),
                    (5, 8),
                    (3, 11),
                    (0, 12),
                    (-3, 11),
                    (-5, 8),
                    (-5, 5),
                    (-3, 3),
                ],
                1.9,
                c,
            );
            self.line((x, y - 2), (x, y + 7), 2., c);
            self.line((x, y + 7), (x, y + 7), 4.6, c);
        } else {
            self.path(
                x,
                y,
                &[
                    (0, -11),
                    (-6, -2),
                    (-8, 2),
                    (-8, 5),
                    (-6, 9),
                    (-3, 11),
                    (0, 11),
                    (3, 11),
                    (6, 9),
                    (8, 5),
                    (8, 2),
                    (6, -2),
                    (0, -11),
                ],
                1.9,
                c,
            );
            self.path(x, y, &[(-4, 4), (-3, 6), (-1, 7)], 1.7, c);
        }
    }
    fn arrow(&mut self, x: i32, y: i32, d: i32, c: Color) {
        self.line((x, y - 6 * d), (x, y + 6 * d), 1.8, c);
        self.path(x, y, &[(-5, d), (0, 6 * d), (5, d)], 1.8, c);
    }
}
fn pixel_glyph(c: char) -> [u8; 7] {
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
        _ => [0; 7],
    }
}
fn main() {
    println!("cargo:rerun-if-env-changed=ESP_CAT_FONT");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=panel.x");
    for path in ["build", "cat", "art/tabby", "src/pet"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("xtensa") {
        for key in ["WIFI_SSID", "HA_IP", "HA_PORT"] {
            println!("cargo:rerun-if-env-changed={key}");
        }
        let ssid = env::var("WIFI_SSID").expect("WIFI_SSID required");
        assert!((1..=32).contains(&ssid.len()) && !ssid.contains(['\0', '\r', '\n']));
        let ha: std::net::Ipv4Addr = env::var("HA_IP")
            .expect("HA_IP required")
            .parse()
            .expect("Invalid HA_IP");
        assert!(
            !ha.is_unspecified() && !ha.is_broadcast() && !ha.is_multicast() && !ha.is_loopback()
        );
        let port: std::num::NonZeroU16 = env::var("HA_PORT")
            .unwrap_or_else(|_| "8123".into())
            .parse()
            .expect("Invalid HA_PORT");
        fs::write(
            dir.join("network.rs"),
            format!(
                "pub const HA: [u8; 4] = {:?}; pub const HA_PORT: u16 = {port};",
                ha.octets()
            ),
        )
        .unwrap();
    }
    let model = cat::load("cat/states.json");
    cat::emit(&model, &dir);
    cat::validate_render(&model);
    let clip_names =
        animation::clips_from_ids(&pet::ALL.iter().map(|id| id.name()).collect::<Vec<_>>());
    let clip_refs: Vec<&str> = clip_names.iter().map(String::as_str).collect();
    let emotions_refs: Vec<&str> = model.emotions.iter().map(|e| e.token.as_str()).collect();
    let actions_refs: Vec<&str> = model.actions.iter().map(|a| a.token.as_str()).collect();
    let expressions_refs: Vec<&str> = model.expressions.iter().map(|(n, _)| n.as_str()).collect();
    let neck = ["none", "scarf"];
    let props = [
        "none",
        "laptop",
        "bowl",
        "coins",
        "hearts",
        "butterfly",
        "door",
    ];
    let rust = animation::RustRegistry {
        hat: pet::art::HAT_TOKENS,
        glasses: pet::art::GLASSES_TOKENS,
        item: pet::art::ITEM_TOKENS,
        fur: pet::art::FUR_TOKENS,
        build: pet::art::BUILD_TOKENS,
        tail: pet::art::TAIL_TOKENS,
        eyes: pet::art::EYES_TOKENS,
        mouth: pet::art::MOUTH_TOKENS,
        arms: pet::art::ARMS_TOKENS,
        ears: pet::art::EARS_TOKENS,
        head: pet::art::HEAD_TOKENS,
        neck: &neck,
        props: &props,
        clips: &clip_refs,
        expressions: &expressions_refs,
        emotions: &emotions_refs,
        actions: &actions_refs,
    };
    let reg = animation::load("cat/character.v2.json", "cat/animations.v2.json", &rust)
        .unwrap_or_else(|e| panic!("{e}"));
    animation::emit(&reg, &rust, &dir).unwrap_or_else(|e| panic!("{e}"));
    let mut pool = Vec::new();
    let mut palette = Vec::new();
    let mut colors = std::collections::BTreeMap::new();
    let mut index = Vec::new();
    let mut part_ids = Vec::new();
    let mut parts = Vec::new();
    let mut unique_parts = std::collections::BTreeMap::new();
    let mut offsets = Vec::new();
    let mut ids = std::collections::BTreeMap::<Vec<u8>, u16>::new();
    let mut code = String::new();
    accessories::emit(&model, &mut code);

    for &id in pet::ALL {
        let clip = id.spec();
        assert!(clip.frames > 0, "clip {} has no frames", id.name());
        for &(frame, ms) in clip.enter {
            assert!(frame < clip.frames && ms > 0, "clip {} enter", id.name());
        }
        for random in 0..64u32 {
            for &(frame, ms) in (clip.play)(random, pet::Feelings::default()) {
                assert!(frame < clip.frames && ms > 0, "clip {} play", id.name());
            }
        }
        if let pet::Bubble::Text(text) = clip.bubble {
            assert!(!text.is_empty(), "clip {} empty bubble", id.name());
        }
    }
    for day in [false, true] {
        let mut save = |name: &str, c: Canvas, sprite: bool| {
            let (w, h) = (c.w, c.h);
            if !day && !name.is_empty() {
                if sprite {
                    code += &format!(
                        "const {name}:SpritePart=SpritePart{{start:{},h:{h}}};\n",
                        part_ids.len()
                    );
                } else {
                    code += &format!(
                        "const {name}:Asset=Asset{{start:{},w:{w},h:{h}}};\n",
                        index.len()
                    );
                }
            }
            let start = index.len();
            let mut bytes = Vec::new();
            c.emit(&mut bytes);
            for column in bytes.chunks_exact(2 * h) {
                let id = ids.get(column).copied().unwrap_or_else(|| {
                    let id = u16::try_from(offsets.len()).expect("column dictionary exceeds u16");
                    offsets.push(u32::try_from(pool.len() / 2).unwrap());

                    let mut pixels = column.chunks_exact(2).peekable();
                    while let Some(pixel) = pixels.next() {
                        let color = *colors.entry(pixel.to_vec()).or_insert_with(|| {
                            let n = palette.len() / 2;
                            assert!(n < 1024);
                            palette.extend_from_slice(pixel);
                            n as u16
                        });
                        let mut repeat = 0u16;
                        while pixels.next_if_eq(&pixel).is_some() {
                            repeat += 1;
                        }
                        assert!(repeat < 64);
                        pool.extend((color | (repeat << 10)).to_le_bytes());
                    }
                    ids.insert(column.to_vec(), id);
                    id
                });
                index.push(id);
            }
            if sprite {
                let band: [u16; 48] = index[start..].try_into().unwrap();
                index.truncate(start);
                let id = unique_parts.entry(band).or_insert_with(|| {
                    let id = u16::try_from(parts.len()).expect("sprite dictionary exceeds u16");
                    parts.push(band);
                    id
                });
                part_ids.push(*id);
            }
        };
        let (bg, card, fg, sub, contrast, soft, rule, blue) = if day {
            (
                0xf1f1f1, 0xffffff, 0x101010, 0x505050, 0x000000, 0xffffff, 0xc0c0c0, 0x20668f,
            )
        } else {
            (
                0x000000, 0x191919, 0xf5f5f5, 0xc1c1c1, 0xffffff, 0x000000, 0x454545, 0x95d5fa,
            )
        };
        let mut c = Canvas::new(480, 320, bg);
        let band = |c: &Canvas, y: usize, h: usize| Canvas {
            w: 480,
            h,
            p: c.p[y * 480..(y + h) * 480].to_vec(),
        };
        for online in [false, true] {
            c.label(
                440,
                20,
                18.,
                if online { "Büro" } else { "Offline" },
                if online { sub } else { contrast },
            );
            save(if online { "" } else { "TOP" }, band(&c, 0, 40), false);
            c.p[..480 * 40].fill(bg);
        }
        c.rect(12, 272, 216, 40, 13, card);
        c.rect(236, 272, 232, 40, 13, card);
        c.icon(31, 292, 0, contrast);
        c.icon(139, 292, 1, blue);
        c.label(104, 292, 19., "°C", sub);
        c.label(210, 292, 19., "%", sub);
        c.arrow(252, 292, 1, contrast);
        c.arrow(332, 292, -1, blue);
        c.label(435, 292, 16., "Mbit/s", sub);
        save("BASE", band(&c, 308, 12), false);
        save("FOOT", band(&c, 276, 32), false);
        save("RIM", band(&c, 264, 12), false);
        let bubble = if day { 0xeeeeee } else { 0x222222 };

        let mut tops = Vec::new();
        let mut bots = Vec::new();
        for label in ["World IT", "Realty Income", "S&P 500", "NVIDIA"] {
            let mut b = Canvas::new(240, 64, soft);
            b.rect(4, 4, 232, 42, 18, bubble);
            b.rect(122, 48, 9, 9, 4, bubble);
            b.rect(111, 57, 5, 5, 2, bubble);
            let width = label.chars().count() as i32 * 12 - 2;
            b.pixel_text(120 - width / 2, 8, 2, label, fg);
            b.pixel_text(109, 28, 2, "€", fg);
            tops.push(Canvas {
                w: 240,
                h: 26,
                p: b.p[..26 * 240].to_vec(),
            });
            bots.push(Canvas {
                w: 240,
                h: 38,
                p: b.p[26 * 240..].to_vec(),
            });
        }
        for (i, c) in tops.into_iter().enumerate() {
            save(if i == 0 { "QUOTE_TOP" } else { "" }, c, false);
        }
        for (i, c) in bots.into_iter().enumerate() {
            save(if i == 0 { "QUOTE_BOT" } else { "" }, c, false);
        }

        for (idx, &id) in pet::ALL.iter().enumerate() {
            let mut b = Canvas::new(240, 64, soft);
            b.rect(4, 4, 232, 42, 18, bubble);
            b.rect(122, 48, 9, 9, 4, bubble);
            b.rect(111, 57, 5, 5, 2, bubble);
            if let pet::Bubble::Text(label) = id.spec().bubble {
                let size = if label.chars().count() > 18 { 16. } else { 21. };
                let ink = match id {
                    pet::Id::Cold => blue,
                    _ => fg,
                };
                b.label(120, 25, size, label, ink);
            }
            save(if idx == 0 { "BUBBLE" } else { "" }, b, false);
        }
        for (i, ch) in "0123456789-,:. +%".chars().enumerate() {
            let mut b = Canvas::new(12, 38, soft);
            b.rect(0, 0, 12, 20, 0, bubble);
            b.pixel_text(1, 2, 2, &ch.to_string(), fg);
            save(if i == 0 { "GLYPH" } else { "" }, b, false);
        }
        let mut panels = Vec::new();
        for (state, title) in ["Status offen", "Kein Meeting", "Im Meeting"]
            .iter()
            .enumerate()
        {
            let busy = state == 2;
            let (accent, tint) = match (busy, day) {
                (true, true) => (0x9b3441, 0xffe0e1),
                (true, false) => (0xff9aa9, 0x502535),
                _ => (contrast, soft),
            };
            c.rect(12, 40, 456, 224, 20, tint);
            c.label(364, 78, 31., title, accent);
            c.label(364, 119, 17., if busy { "Aktuell" } else { "Zuletzt" }, fg);
            c.line((304, 177), (424, 177), 1., if busy { accent } else { rule });
            c.label(364, 200, 17., "Heute gesamt", fg);
            c.label(404, 232, 24., "h", fg);
            panels.push(Canvas {
                w: 480,
                h: 320,
                p: c.p.clone(),
            });
            for (i, ch) in "0123456789-,:. –".chars().enumerate() {
                let mut digit = Canvas::new(13, 32, tint);
                digit.label(6, 16, 26., &ch.to_string(), fg);
                save(if state + i == 0 { "DIGIT" } else { "" }, digit, false);
            }
            if busy {
                let sprites: Vec<_> = pet::ALL
                    .iter()
                    .flat_map(|&id| {
                        let paper = if id == pet::Id::Meeting { tint } else { soft };
                        let compact = id.compact();
                        let model = &model;
                        (0..id.spec().frames as usize).map(move |f| {
                            let mut pose =
                                cat::bake_pose(model, id, f).unwrap_or_else(|| id.pose(f));
                            if id.spec().mode == pet::Mode::React {
                                pose.look.hat = pet::art::Hat::None;
                                pose.look.glasses = pet::art::Glasses::None;
                                pose.look.item = pet::art::Item::None;
                            }
                            tabby::cat(pose, f, paper, compact)
                        })
                    })
                    .collect();
                for (name, y, h) in [
                    ("TUFT", 0, 64),
                    ("EARS", 64, 32),
                    ("FACE", 96, 32),
                    ("PAWS", 128, 48),
                    ("TAIL", 176, 32),
                    ("FEET", 208, 16),
                ] {
                    for (i, b) in sprites.iter().enumerate() {
                        save(
                            if i == 0 { name } else { "" },
                            Canvas {
                                w: 48,
                                h,
                                p: b.p[y * 48..(y + h) * 48].to_vec(),
                            },
                            true,
                        );
                    }
                }
            }
        }
        for (name, y, h) in [
            ("TITLE", 40, 64),
            ("LABELS", 104, 32),
            ("STATS", 136, 32),
            ("DIVIDER", 168, 48),
            ("TOTAL", 216, 32),
            ("EDGE", 248, 16),
        ] {
            for (i, p) in panels.iter().enumerate() {
                save(if i == 0 { name } else { "" }, band(p, y, h), false);
            }
        }
        for (i, ch) in "0123456789-°ABCDEFGHIJKLMNOPQRSTUVWXYZ ."
            .chars()
            .enumerate()
        {
            let mut glyph = Canvas::new(10, 40, bg);
            glyph.label(5, 20, 17., &ch.to_string(), fg);
            save(if i == 0 { "WX_FONT" } else { "" }, glyph, false);
        }
        for (i, &code) in b"TSPCRNMFL".iter().enumerate() {
            let mut c = Canvas::new(26, 40, bg);
            let gold = if day { 0xef9c12 } else { 0xffcd48 };
            let sky = if day { 0x59748b } else { 0xb4cbe0 };
            if code == b'T' {
                c.rect(9, 8, 8, 20, 4, sky);
                c.rect(7, 20, 12, 12, 6, sky);
                c.rect(11, 10, 4, 15, 2, bg);
                c.rect(12, 15, 2, 12, 0, 0xff6742);
                c.rect(9, 22, 8, 8, 4, 0xff6742);
            } else if code == b'M' {
                c.rect(3, 10, 20, 20, 10, gold);
                c.rect(10, 7, 17, 17, 8, bg);
            } else {
                if matches!(code, b'S' | b'P') {
                    let (x, y) = if code == b'S' { (13, 20) } else { (12, 16) };
                    c.rect(x - 6, y - 6, 12, 12, 6, gold);
                    for (dx, dy) in [
                        (0, 10),
                        (0, -10),
                        (10, 0),
                        (-10, 0),
                        (7, 7),
                        (-7, 7),
                        (7, -7),
                        (-7, -7),
                    ] {
                        c.line(
                            (x as i32 + dx, y as i32 + dy),
                            (x as i32 + dx * 4 / 5, y as i32 + dy * 4 / 5),
                            2.,
                            gold,
                        );
                    }
                }
                if code != b'S' {
                    let y = match code {
                        b'P' => 22,
                        b'C' => 19,
                        _ => 14,
                    };
                    c.rect(2, y, 23, 9, 4, sky);
                    c.rect(7, y - 5, 13, 13, 6, sky);
                    match code {
                        b'R' | b'N' => {
                            for x in [6, 13, 20] {
                                if code == b'R' {
                                    c.line((x, 25), (x - 2, 30), 2., blue);
                                } else {
                                    c.line((x, 25), (x, 30), 1.5, blue);
                                    c.line((x - 2, 27), (x + 2, 27), 1.5, blue);
                                }
                            }
                        }
                        b'F' => {
                            c.rect(3, 25, 20, 2, 1, sky);
                            c.rect(6, 29, 14, 2, 1, sky);
                        }
                        b'L' => {
                            c.line((15, 21), (11, 26), 3., gold);
                            c.line((11, 26), (16, 26), 3., gold);
                            c.line((16, 26), (12, 32), 3., gold);
                        }
                        _ => {}
                    }
                }
            }
            save(if i == 0 { "WX_ICONS" } else { "" }, c, false);
        }
        for (name, w, h, size, paper, ink) in [
            ("CLOCK", 11, 40, 21., bg, fg),
            ("DATE", 9, 40, 16., bg, sub),
            ("RATE", 10, 32, 19., card, fg),
        ] {
            for (i, ch) in "0123456789-,:. –".chars().enumerate() {
                let ch = if name == "DATE" && ch == '–' {
                    '/'
                } else {
                    ch
                };
                let mut digit = Canvas::new(w, h, paper);
                digit.label(w as i32 / 2, h as i32 / 2, size, &ch.to_string(), ink);
                save(if i == 0 { name } else { "" }, digit, false);
            }
        }
    }
    code += &format!("static PART_IDS: &[u16] = &{part_ids:?};\n");
    code += &format!("static PARTS: &[[u16; 48]] = &{parts:?};\n");
    palette.resize(2048, 0);
    code += &format!("static INDEX: &[u16] = &{index:?};\n");
    code += &format!("static OFFSETS: &[u32] = &{offsets:?};\n");
    for (name, bytes) in [("RUNS", pool), ("PALETTE", palette)] {
        let words: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect();
        code += &format!("static {name}: &[u16] = &{words:?};\n");
    }
    fs::write(dir.join("assets.rs"), code).unwrap();
    #[cfg(feature = "bake-labels")]
    labels::save();
}
