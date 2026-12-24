use esp_cat::pet::art::*;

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
    fn blit_scaled(&mut self, src: &Canvas, ox: usize, oy: usize, scale: usize) {
        for y in 0..src.h {
            for x in 0..src.w {
                let c = src.p[y * src.w + x];
                for sy in 0..scale {
                    for sx in 0..scale {
                        let u = ox + x * scale + sx;
                        let v = oy + y * scale + sy;
                        if u < self.w && v < self.h {
                            self.p[v * self.w + u] = c;
                        }
                    }
                }
            }
        }
    }
    fn blit(&mut self, src: &Canvas, ox: usize, oy: usize) {
        self.blit_scaled(src, ox, oy, 1);
    }
}

mod pet {
    pub mod art {
        pub use esp_cat::pet::art::*;
    }
}
#[path = "../art/tabby/mod.rs"]
pub mod tabby;
use tabby::bubble::BubbleSpec;

fn ppm(c: &Canvas) -> Vec<u8> {
    let mut out = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
    out.reserve(c.w * c.h * 3);
    for &px in &c.p {
        out.push(((px >> 16) & 255) as u8);
        out.push(((px >> 8) & 255) as u8);
        out.push((px & 255) as u8);
    }
    out
}

fn showcase_pose() -> Pose {
    Pose {
        eyes: Eyes::Happy,
        look: CatLook {
            mouth: Mouth::Smile,
            arms: Arms::Wave,
            ears: Ears::Tufted,
            head: HeadShape::Fluffy,
            ..CatLook::DEFAULT
        },
        ..bob(0)
    }
}

fn sample_times(intensity: u8) -> [u32; 5] {
    let b = phase_bounds(intensity);
    [
        b[0] / 2,
        (b[0] + b[1]) / 2,
        b[1] + (b[2] - b[1]) / 4,
        b[1] + (b[2] - b[1]) * 3 / 4,
        (b[2] + b[3]) / 2,
    ]
}

fn row_pose(kind: usize, t: u32) -> Pose {
    match kind {
        0 => {
            let p = LookOverlay::new(
                Hat::Crown,
                Glasses::None,
                Item::None,
                Fur::Orange,
                Build::Fluffy,
                TailStyle::Fluffy,
            )
            .with(showcase_pose());
            apply_tracks(p, t, 80, DANCE_TRACKS)
        }
        1 => {
            let p = Pose {
                eyes: Eyes::Closed,
                look: CatLook {
                    mouth: Mouth::Neutral,
                    ears: Ears::Folded,
                    item: Item::Espresso,
                    ..CatLook::DEFAULT
                },
                ..sitting(0)
            };
            apply_tracks(p, t, 70, SIP_TRACKS)
        }
        2 => {
            let p = Pose {
                prop: Prop::Laptop,
                gaze_y: 1,
                ..sitting(0)
            };
            apply_tracks(p, t, 70, WORK_TRACKS)
        }
        3 => {
            let p = Pose {
                look: CatLook {
                    hat: Hat::Headset,
                    ..CatLook::DEFAULT
                },
                ..sitting(0)
            };
            apply_tracks(p, t, 75, MEETING_TRACKS)
        }
        4 => {
            let p = Pose {
                curl: Some(4),
                x: 16,
                y: 12,
                eyes: Eyes::Half,
                effects: [Effect::Zzz, Effect::None, Effect::None, Effect::None],
                ..sitting(0)
            };
            apply_tracks(p, t, 60, SLEEP_TRACKS)
        }
        5 => {
            let p = Pose {
                prop: Prop::Coins,
                eyes: Eyes::Money,
                mouth: 2,
                effects: [Effect::Sparkle, Effect::None, Effect::None, Effect::None],
                ..bob(0)
            };
            apply_tracks(p, t, 80, STOCK_TRACKS)
        }
        6 => {
            let tracks = [
                Track::new(Target::Body, MotionKind::Bounce, 3, 120, 85, 0, 800),
                Track::new(Target::PawLeft, MotionKind::Wave, 3, 100, 80, 0, 700),
                Track::new(Target::Tail, MotionKind::Wag, 2, 110, 90, 0, 900),
                Track::new(Target::Head, MotionKind::Nod, 2, 100, 85, 60, 700),
            ];
            let p = Pose {
                eyes: Eyes::Happy,
                brow: Brow::Raised,
                look: CatLook {
                    hat: Hat::Crown,
                    glasses: Glasses::Shades,
                    fur: Fur::Orange,
                    build: Build::Fluffy,
                    tail: TailStyle::Fluffy,
                    mouth: Mouth::Smile,
                    arms: Arms::Down,
                    ears: Ears::Tufted,
                    head: HeadShape::Fluffy,
                    ..CatLook::DEFAULT
                },
                effects: [
                    Effect::CoinRain,
                    Effect::Sparkle,
                    Effect::None,
                    Effect::None,
                ],
                ..bob(0)
            };
            apply_track_list(p, &tracks, t, 85, 100)
        }
        7 => apply_tracks(showcase_claim(), t, 20, DANCE_TRACKS),
        _ => apply_tracks(showcase_claim(), t, 95, DANCE_TRACKS),
    }
}

fn showcase_claim() -> Pose {
    LookOverlay::new(
        Hat::Crown,
        Glasses::None,
        Item::None,
        Fur::Orange,
        Build::Fluffy,
        TailStyle::Fluffy,
    )
    .with(showcase_pose())
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "character_matrix".to_string());
    let scale = 4usize;
    let cols = 5usize;
    let rows = 9usize;
    let tile_w = 48 * scale;
    let tile_h = 40 * scale;
    let mut sheet = Canvas::new(cols * tile_w, rows * tile_h, 0);
    for r in 0..rows {
        let intensity = if r == 7 {
            20
        } else if r == 8 {
            95
        } else {
            0
        };
        let times = if intensity > 0 {
            let b = phase_bounds(intensity);
            [
                (b[0] + b[1]) / 2,
                b[1] + (b[2] - b[1]) / 4,
                (b[1] + b[2]) / 2,
                b[1] + (b[2] - b[1]) * 3 / 4,
                (b[2] + b[3]) / 2,
            ]
        } else {
            sample_times(match r {
                0 => 80,
                1 => 70,
                2 => 70,
                3 => 75,
                4 => 60,
                5 => 80,
                _ => 85,
            })
        };
        for (c, &t) in times.iter().enumerate() {
            let pose = row_pose(r, t);
            let paper = if (r + c) % 2 == 0 { 0x000000 } else { 0xffffff };
            let img = tabby::small(pose, c, paper);
            sheet.blit_scaled(&img, c * tile_w, r * tile_h, scale);
        }
    }
    let sheet_path = format!("{out}_sheet.ppm");
    std::fs::write(&sheet_path, ppm(&sheet)).unwrap();
    println!("wrote {sheet_path} {}x{}", sheet.w, sheet.h);

    let specs = [
        (
            BubbleSpec {
                kind: BubbleKind::Thought,
                icon: BubbleIcon::StockUp,
                text: "NVDA",
                value: "187.42",
                secondary: "+4.82%",
            },
            0xffffff,
            0xeeeeee,
            0x101010,
            0x1c8c3a,
        ),
        (
            BubbleSpec {
                kind: BubbleKind::Speech,
                icon: BubbleIcon::Star,
                text: "HALLO!",
                value: "",
                secondary: "",
            },
            0x111111,
            0x222222,
            0xf5f5f5,
            0xffd34d,
        ),
        (
            BubbleSpec {
                kind: BubbleKind::Thought,
                icon: BubbleIcon::Coffee,
                text: "KAFFEE!",
                value: "",
                secondary: "",
            },
            0xffffff,
            0xeeeeee,
            0x101010,
            0x8a5a2b,
        ),
        (
            BubbleSpec {
                kind: BubbleKind::Thought,
                icon: BubbleIcon::Sleep,
                text: "ZZZ",
                value: "",
                secondary: "",
            },
            0x111111,
            0x222222,
            0xf5f5f5,
            0xa7ddff,
        ),
        (
            BubbleSpec {
                kind: BubbleKind::Speech,
                icon: BubbleIcon::Heart,
                text: "SUPER",
                value: "",
                secondary: "",
            },
            0xffffff,
            0xeeeeee,
            0xba4754,
            0xe23b3b,
        ),
        (
            BubbleSpec {
                kind: BubbleKind::Thought,
                icon: BubbleIcon::StockDown,
                text: "ACME",
                value: "42.10",
                secondary: "-1.20%",
            },
            0x111111,
            0x222222,
            0xf5f5f5,
            0xe23b3b,
        ),
    ];
    let bcols = 3usize;
    let brows = 2usize;
    let mut bubbles = Canvas::new(bcols * 240, brows * 64, 0x303030);
    for (i, (spec, paper, bubble, fg, accent)) in specs.into_iter().enumerate() {
        let c = tabby::bubble::draw_bubble(spec, paper, bubble, fg, accent);
        bubbles.blit(&c, (i % bcols) * 240, (i / bcols) * 64);
    }
    let bubble_path = format!("{out}_bubbles.ppm");
    std::fs::write(&bubble_path, ppm(&bubbles)).unwrap();
    println!("wrote {bubble_path} {}x{}", bubbles.w, bubbles.h);
}
