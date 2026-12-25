use esp_cat::pet::art::*;
use esp_cat::pet::{ALL, Id, Mode, REACTION_PRIORITY};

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
}

mod pet {
    pub mod art {
        pub use esp_cat::pet::art::*;
    }
}
#[path = "../art/tabby/mod.rs"]
pub mod tabby;

const PAPER: Color = 0xffffff;
const ORANGE: [Color; 7] = [
    0x9c4022, 0xd95d1d, 0xff8d29, 0xffb74f, 0xffdb94, 0xfff1d6, 0xeaa36c,
];

fn render(pose: Pose, f: usize) -> Canvas {
    tabby::small(pose, f, PAPER)
}

fn diff(a: &Canvas, b: &Canvas) -> usize {
    a.p.iter().zip(b.p.iter()).filter(|(x, y)| x != y).count()
}

fn count(c: &Canvas, color: Color) -> usize {
    c.p.iter().filter(|&&p| p == color).count()
}

fn non_paper(c: &Canvas) -> usize {
    c.p.iter().filter(|&&p| p != PAPER).count()
}

fn hash(c: &Canvas) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &px in &c.p {
        h ^= px as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h ^ c.w as u64
}

fn showcase_dance() -> Pose {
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

fn sample_times(intensity: u8) -> [u32; 4] {
    let b = phase_bounds(intensity);
    [
        (b[0] + b[1]) / 2,
        b[1] + (b[2] - b[1]) / 4,
        b[1] + (b[2] - b[1]) * 3 / 4,
        (b[2] + b[3]) / 2,
    ]
}

fn rle_bytes(c: &Canvas) -> usize {
    let mut bytes = 4usize;
    let mut last = u32::MAX;
    let mut run = 0u32;
    for &px in &c.p {
        let rgb = ((px >> 8) & 0xf800) | ((px >> 5) & 0x7e0) | ((px >> 3) & 0x1f);
        if rgb == last && run < 65000 {
            run += 1;
        } else {
            if run > 0 {
                bytes += 4;
            }
            last = rgb;
            run = 1;
        }
    }
    bytes + 4
}

#[test]
fn layer_order_and_occlusion_are_canonical_and_deterministic() {
    let names: Vec<&str> = Layer::ORDER.iter().map(|l| l.as_str()).collect();
    assert_eq!(
        names,
        [
            "tail",
            "body",
            "arms",
            "head",
            "face",
            "eyes",
            "mouth",
            "glasses",
            "hat",
            "neck",
            "item",
            "front_props",
            "effects",
            "bubble"
        ]
    );
    assert_eq!(Layer::ORDER.len(), LAYER_COUNT);
    assert_eq!(LayerSet::ALL.count() as usize, LAYER_COUNT);
    for (i, &above) in Layer::ORDER.iter().enumerate() {
        for (j, &below) in Layer::ORDER.iter().enumerate() {
            assert_eq!(above.occludes(below), i > j, "{:?} {:?}", above, below);
        }
    }
    let pose = Pose {
        eyes: Eyes::Happy,
        look: CatLook {
            hat: Hat::Crown,
            glasses: Glasses::Shades,
            neck: Neck::Scarf,
            item: Item::Espresso,
            ears: Ears::Tufted,
            head: HeadShape::Fluffy,
            arms: Arms::Wave,
            mouth: Mouth::Smile,
            ..CatLook::DEFAULT
        },
        prop: Prop::Coins,
        effects: [
            Effect::CoinRain,
            Effect::Sparkle,
            Effect::Hearts,
            Effect::None,
        ],
        paw_item_l: Item::Cookie,
        ..bob(0)
    };
    assert_eq!(pose.layers().count() as usize, 13);
    let full = render(pose, 1);
    let repeat = render(pose, 1);
    assert_eq!(full.p, repeat.p);
    let mut per_layer = Vec::new();
    for layer in Layer::ORDER {
        let c = tabby::layer_canvas(pose, 1, layer);
        assert_eq!((c.w, c.h), (48, 40));
        per_layer.push(c);
    }
    for y in 0..40 {
        for x in 0..48 {
            let i = y * 48 + x;
            let mut expected = PAPER;
            for (li, layer) in Layer::ORDER.iter().enumerate() {
                if !pose.layers().contains(*layer) {
                    continue;
                }
                let c = per_layer[li].p[i];
                if c != tabby::TRANSPARENT {
                    expected = c;
                }
            }
            assert_eq!(full.p[i], expected, "pixel {x},{y}");
        }
    }
    let layer_pixels = |layer: Layer| per_layer[layer.index()].p.clone();
    let eyes = layer_pixels(Layer::Eyes);
    let glasses = layer_pixels(Layer::Glasses);
    let head = layer_pixels(Layer::Head);
    let hat = layer_pixels(Layer::Hat);
    let neck = layer_pixels(Layer::Neck);
    let item = layer_pixels(Layer::Item);
    let overlap = |a: &[Color], b: &[Color]| {
        a.iter()
            .zip(b.iter())
            .filter(|(x, y)| **x != tabby::TRANSPARENT && **y != tabby::TRANSPARENT)
            .count()
    };
    assert!(overlap(&eyes, &glasses) > 0);
    assert!(overlap(&head, &hat) > 0);
    assert!(overlap(&neck, &item) > 0);
    for (idx, c) in glasses.iter().enumerate() {
        if *c == tabby::TRANSPARENT {
            continue;
        }
        if hat[idx] != tabby::TRANSPARENT
            || neck[idx] != tabby::TRANSPARENT
            || item[idx] != tabby::TRANSPARENT
            || per_layer[Layer::FrontProp.index()].p[idx] != tabby::TRANSPARENT
            || per_layer[Layer::Effects.index()].p[idx] != tabby::TRANSPARENT
        {
            continue;
        }
        assert_eq!(full.p[idx], *c, "glasses must occlude eyes pixel {idx}");
    }
    let scaled = tabby::layer(pose, 1, Layer::Hat, false);
    assert_eq!((scaled.w, scaled.h), (48, 224));
    assert!(scaled.p.contains(&tabby::TRANSPARENT));
}

#[test]
fn look_overlay_never_replaces_action_or_emotion() {
    let base = showcase_dance();
    let base_img = render(base, 0);
    let default =
        LookOverlay::parse_tokens("none", "none", "none", "orange", "normal", "classic").unwrap();
    assert!(default.is_default());
    assert_eq!(render(default.with(base), 0).p, base_img.p);
    for &hat in HAT_TOKENS.iter().filter(|&&t| t != "none") {
        let o =
            LookOverlay::parse_tokens(hat, "none", "none", "orange", "normal", "classic").unwrap();
        let p = o.with(base);
        assert_eq!(p.eyes, base.eyes);
        assert_eq!(p.mouth, base.mouth);
        assert_eq!(p.look.mouth, base.look.mouth);
        assert_eq!(p.look.arms, base.look.arms);
        assert_eq!(p.look.ears, base.look.ears);
        assert_eq!(p.look.head, base.look.head);
        assert_eq!(p.look.outline, base.look.outline);
        assert_eq!(p.look.hat.as_str(), hat);
        assert_ne!(render(p, 0).p, base_img.p, "hat {hat} invisible");
    }
    for (hat, glasses, item, fur, build, tail) in [
        ("crown", "shades", "espresso", "orange", "fluffy", "fluffy"),
        ("party", "round", "latte", "cream", "slim", "short"),
        ("headset", "nerd", "cookie", "gray", "normal", "classic"),
        ("beanie", "none", "fish", "black", "fluffy", "fluffy"),
        ("cap", "none", "straw", "orange", "slim", "short"),
        ("none", "shades", "mug", "orange", "fluffy", "fluffy"),
    ] {
        let o = LookOverlay::parse_tokens(hat, glasses, item, fur, build, tail).unwrap();
        let p = o.with(base);
        assert_eq!(p.eyes, base.eyes);
        assert_eq!(p.look.mouth, base.look.mouth);
        assert_eq!(p.look.arms, base.look.arms);
        assert_eq!(p.look.ears, base.look.ears);
        assert_eq!(p.look.head, base.look.head);
        let img = render(p, 0);
        assert_ne!(img.p, base_img.p);
        assert!(non_paper(&img) > 200);
    }
    let crown = LookOverlay::new(
        Hat::Crown,
        Glasses::None,
        Item::None,
        Fur::Orange,
        Build::Normal,
        TailStyle::Classic,
    )
    .with(showcase_dance());
    assert_eq!(crown.eyes, Eyes::Happy);
    assert_eq!(crown.look.mouth, Mouth::Smile);
    assert_eq!(crown.look.arms, Arms::Wave);
    let crown_img = render(crown, 0);
    assert!(count(&crown_img, 0xffd34d) > 0);
    assert!(count(&crown_img, 0xd99a1a) > 0);
    assert!(count(&crown_img, 0xffd34d) > count(&base_img, 0xffd34d));
    let mut open = showcase_dance();
    open.eyes = Eyes::Open;
    assert_ne!(render(open, 0).p, base_img.p);
    let mut arms_down = showcase_dance();
    arms_down.look.arms = Arms::Down;
    assert_ne!(render(arms_down, 0).p, base_img.p);
    for t in sample_times(80) {
        let p = apply_tracks(crown, t, 80, DANCE_TRACKS);
        assert_eq!(p.eyes, Eyes::Happy);
        assert_eq!(p.look.mouth, Mouth::Smile);
        assert_eq!(p.look.arms, Arms::Wave);
        assert_eq!(p.look.hat, Hat::Crown);
        let img = render(p, 0);
        assert!(count(&img, 0xffd34d) > 0);
    }
    let frames: Vec<u64> = sample_times(80)
        .iter()
        .map(|&t| hash(&render(apply_tracks(crown, t, 80, DANCE_TRACKS), 0)))
        .collect();
    assert!(frames.windows(2).any(|w| w[0] != w[1]));
}

#[test]
fn sleepy_espresso_keeps_sleepy_expression_and_adds_drink() {
    let sleepy = Pose {
        eyes: Eyes::Closed,
        look: CatLook {
            mouth: Mouth::Neutral,
            ears: Ears::Folded,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    };
    let base_img = render(sleepy, 0);
    let combo = LookOverlay::new(
        Hat::None,
        Glasses::None,
        Item::Espresso,
        Fur::Orange,
        Build::Normal,
        TailStyle::Classic,
    )
    .with(sleepy);
    assert_eq!(combo.eyes, Eyes::Closed);
    assert_eq!(combo.look.ears, Ears::Folded);
    assert_eq!(combo.look.mouth, Mouth::Neutral);
    assert_eq!(combo.look.item, Item::Espresso);
    assert_eq!(combo.look.arms, Arms::Down);
    let img = render(combo, 0);
    assert_ne!(img.p, base_img.p);
    let cup_brown = 0xc98a4a;
    assert!(count(&img, cup_brown) >= count(&base_img, cup_brown));
    assert!(count(&img, 0xf5f5f5) > count(&base_img, 0xf5f5f5));
    let mut frames = Vec::new();
    for t in [0u32, 300, 900, 1500, 2400] {
        let p = apply_tracks(combo, t, 70, SIP_TRACKS);
        assert_eq!(p.eyes, Eyes::Closed);
        assert_eq!(p.look.ears, Ears::Folded);
        assert_eq!(p.look.item, Item::Espresso);
        let c = render(p, 0);
        assert!(c.p.iter().any(|&px| px != PAPER));
        frames.push(hash(&c));
    }
    assert!(frames.windows(2).any(|w| w[0] != w[1]));
    let stand = render(combo, 1);
    assert_eq!(stand.w, 48);
}

#[test]
fn laptop_meeting_sleep_and_stock_combinations_stay_distinct_and_animated() {
    let work = Pose {
        prop: Prop::Laptop,
        gaze_y: 1,
        ..sitting(0)
    };
    let mut work_hashes = Vec::new();
    let mut looks = Vec::new();
    for t in [0u32, 500, 1100, 1700, 2300, 3100] {
        let p = apply_tracks(work, t, 70, WORK_TRACKS);
        looks.push((p.gaze, p.gaze_y, p.head_dx));
        let c = render(p, 0);
        assert!(count(&c, 0x78838a) > 0 || count(&c, 0x394147) > 0);
        work_hashes.push(hash(&c));
    }
    assert!(work_hashes.windows(2).any(|w| w[0] != w[1]));
    assert!(looks.iter().any(|x| *x != looks[0]));

    let meeting = Pose {
        look: CatLook {
            hat: Hat::Headset,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    };
    assert_eq!(Id::Meeting.spec().priority, 255);
    assert!(Id::Meeting.spec().priority > REACTION_PRIORITY);
    assert!(Mode::React != Id::Meeting.spec().mode);
    let mut mouth_values = Vec::new();
    let mut ear_values = Vec::new();
    let mut meeting_hashes = Vec::new();
    for t in [0u32, 300, 700, 1100, 1500, 1900, 2500] {
        let p = apply_tracks(meeting, t, 75, MEETING_TRACKS);
        mouth_values.push(p.mouth);
        ear_values.push((p.ear_l, p.ear_r));
        let c = render(p, 0);
        assert!(count(&c, 0x78838a) > 0 || count(&c, 0x394147) > 0);
        meeting_hashes.push(hash(&c));
    }
    assert!(mouth_values.windows(2).any(|w| w[0] != w[1]));
    assert!(ear_values.windows(2).any(|w| w[0] != w[1]));
    assert!(meeting_hashes.windows(2).any(|w| w[0] != w[1]));

    let sleep = Pose {
        curl: Some(4),
        x: 16,
        y: 12,
        eyes: Eyes::Half,
        effects: [Effect::Zzz, Effect::None, Effect::None, Effect::None],
        ..sitting(0)
    };
    assert!(!sleep.compatible(Layer::Tail));
    assert!(!sleep.compatible(Layer::Head));
    assert!(!sleep.compatible(Layer::Eyes));
    assert!(!sleep.compatible(Layer::Mouth));
    assert!(sleep.compatible(Layer::Body));
    assert!(sleep.compatible(Layer::Effects));
    let mut sleep_hashes = Vec::new();
    let mut sleep_y = Vec::new();
    for t in [0u32, 400, 900, 1400, 2000, 2600] {
        let p = apply_tracks(sleep, t, 60, SLEEP_TRACKS);
        sleep_y.push((p.breath, p.tail));
        let c = render(p, 0);
        assert!(count(&c, 0x555555) > 0);
        sleep_hashes.push(hash(&c));
    }
    assert!(sleep_hashes.windows(2).any(|w| w[0] != w[1]));
    assert!(sleep_y.windows(2).any(|w| w[0] != w[1]));

    let stock = Pose {
        prop: Prop::Coins,
        eyes: Eyes::Money,
        mouth: 2,
        effects: [Effect::Sparkle, Effect::None, Effect::None, Effect::None],
        ..bob(0)
    };
    let mut stock_hashes = Vec::new();
    for t in sample_times(80) {
        let p = apply_tracks(stock, t, 80, STOCK_TRACKS);
        let c = render(p, 0);
        assert!(count(&c, 0xffd34d) > 0);
        assert_eq!(p.eyes, Eyes::Money);
        stock_hashes.push(hash(&c));
    }
    assert!(stock_hashes.windows(2).any(|w| w[0] != w[1]));
    assert!(ALL.contains(&Id::Gain));
    assert_eq!(Id::Gain.spec().bubble, esp_cat::pet::Bubble::Quote);
}

#[path = "character_visual/composition.rs"]
mod composition;

#[path = "character_visual/meals.rs"]
mod meals;

#[test]
fn guard_uniform_stays_on_the_body_when_the_head_turns() {
    for paper in [0, PAPER] {
        let front = tabby::small(Id::Guard.pose(0), 0, paper);
        for f in 0..usize::from(Id::Guard.spec().frames) {
            let pose = Id::Guard.pose(f);
            assert_eq!(pose.look.hat, Hat::Cap);
            let cat = tabby::small(pose, f, paper);
            for row in 25..34 {
                let chest = row * cat.w + 10..row * cat.w + 31;
                assert_eq!(cat.p[chest.clone()], front.p[chest]);
            }
            assert_eq!(cat.p[28 * cat.w + 14], 0x42c7bd);
            assert_eq!(cat.p[28 * cat.w + 25], 0xffd34d);
        }
    }
}

#[test]
fn whiskers_respect_the_face_and_foreground_in_every_registered_frame() {
    for &id in ALL {
        for f in 0..usize::from(id.spec().frames) {
            let pose = id.pose(f);
            let mut bare = pose;
            bare.whiskers = false;
            let curled = pose.curl.is_some_and(|n| n >= 3);
            let (x, y) = pose.head_origin();
            let root = if curled { 6 } else { 10 };
            let center = if curled { 12 } else { x };
            let layers = pose.layers();
            let obstacles: Vec<_> = Layer::ORDER
                .into_iter()
                .filter(|l| {
                    layers.contains(*l) && !matches!(l, Layer::Head | Layer::Body | Layer::Face)
                })
                .filter(|&layer| layer != Layer::FrontProp || pose.prop != Prop::Door)
                .map(|l| tabby::layer_canvas(bare, f, l))
                .collect();
            for paper in [0, PAPER] {
                let on = tabby::small(pose, f, paper);
                let off = tabby::small(bare, f, paper);
                for (i, (a, b)) in on.p.iter().zip(&off.p).enumerate() {
                    if a == b {
                        continue;
                    }
                    let dx = (i % 48) as i32 - center;
                    assert!(dx.abs() >= root, "{id:?} frame {f} crossed muzzle");
                    for mask in &obstacles {
                        for j in [i, i.checked_add_signed(dx.signum() as isize).unwrap()] {
                            assert_eq!(mask.p[j], tabby::TRANSPARENT, "{id:?} {f} at {i}");
                        }
                    }
                }
                if !curled && pose.whiskers {
                    for side in [-1, 1] {
                        let cheek = (x + side * 10) as usize;
                        let roots: Vec<_> = (0..40)
                            .filter(|row| {
                                let i = row * 48 + cheek;
                                on.p[i] != off.p[i]
                            })
                            .collect();
                        assert!(
                            roots.len() <= 3 && roots.windows(2).all(|p| p[1] - p[0] >= 2),
                            "{id:?} frame {f}"
                        );
                        if id == Id::Disconnected || id == Id::Work || (id == Id::Guard && f < 8) {
                            assert_eq!(roots.len(), 3, "{id:?} frame {f} side {side}");
                        }
                    }
                }
            }
            if !curled {
                let head = tabby::layer_canvas(bare, f, Layer::Head);
                for side in [-1, 1] {
                    for dx in 10..=13 {
                        for dy in 14..=16 {
                            let i = (y + dy) as usize * 48 + (x + side * dx) as usize;
                            assert!(
                                ORANGE.contains(&head.p[i]) || pose.look.fur != Fur::Orange,
                                "extra stroke in head {id:?} {f}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn waving_paws_connect_to_their_own_shoulders() {
    for lift in 0..=6 {
        let mut pose = showcase_dance();
        pose.paw_l = lift.max(1);
        pose.paw_r = lift;
        let arms = tabby::layer_canvas(pose, 0, Layer::Arms);
        for side in [-1, 1] {
            let mut last = 0u32;
            for y in 23..=31 {
                let mut row = 0;
                for x in 1..=19 {
                    if arms.p[48 * y + (20 + side * x) as usize] != tabby::TRANSPARENT {
                        row |= 1 << x;
                    }
                }
                assert!(
                    row != 0 && (y == 23 || row & last != 0),
                    "side {side}, lift {lift}, y {y}"
                );
                last = row;
            }
        }
    }
}

#[test]
fn door_gust_lifts_the_attached_scarf_then_settles_without_covering_the_face() {
    let steps = (Id::Door.spec().play)(2, Default::default());
    let (gust, rest) = steps.split_at(36);
    assert_eq!(rest[0].0, 0);
    let mut tips = Vec::new();
    let mut tuft = false;
    for &(index, _) in gust {
        let f = usize::from(index);
        let pose = Id::Door.pose(f);
        let scarf = tabby::layer_canvas(pose, f, Layer::Neck);
        let effects = tabby::layer_canvas(pose, f, Layer::Effects);
        let visible = |x: usize, y: usize| scarf.p[y * scarf.w + x] != tabby::TRANSPARENT;
        assert!(visible(23, 24) && visible(23, 26), "loose knot at {f}");
        let tip = (0..scarf.w)
            .find(|&x| (26..36).any(|y| visible(x, y)))
            .unwrap();
        assert!(
            (tip..=23).all(|x| (24..36).any(|y| visible(x, y))),
            "broken scarf at {f}"
        );
        tips.push(tip);
        for (i, &pixel) in effects.p.iter().enumerate() {
            if pixel == tabby::TRANSPARENT {
                continue;
            }
            let (x, y) = (i % effects.w, i / effects.w);
            assert!(
                (x >= 28 && y < 13) || y >= 18,
                "effect over face at {f}: {x},{y}"
            );
            tuft |= y < 13 && ORANGE.contains(&pixel);
        }
    }
    assert!(tuft && tips.iter().min().unwrap() <= &3);
    assert!(tips[0] >= 19 && tips.last().unwrap() >= &19);
    assert!(tips.windows(2).all(|pair| pair[0].abs_diff(pair[1]) <= 4));
    let end = usize::from(gust.last().unwrap().0);
    for paper in [PAPER, 0] {
        assert_eq!(
            tabby::small(Id::Door.pose(0), 0, paper).p,
            tabby::small(Id::Door.pose(end), end, paper).p
        );
    }
}

#[test]
fn door_stays_alive_between_gusts() {
    for (seed, duration) in [18320, 8040, 11160, 6400].into_iter().enumerate() {
        let steps = (Id::Door.spec().play)(seed as u32, Default::default());
        assert_eq!(steps.iter().map(|s| u32::from(s.1)).sum::<u32>(), duration);
        for paper in [0, PAPER] {
            let mut last = tabby::small(Id::Door.pose(0), 0, paper).p;
            let mut held = 0;
            for &(index, ms) in steps {
                let f = usize::from(index);
                let pixels = tabby::small(Id::Door.pose(f), f, paper).p;
                if pixels != last {
                    held = 0;
                    last = pixels;
                }
                held += u32::from(ms);
                assert!(held <= 2400, "door sequence {seed} frozen for {held} ms");
            }
        }
    }
}

#[test]
fn butterfly_stays_above_the_cat_and_the_existing_paw_lifts() {
    for frame in 0..usize::from(Id::Chase.spec().frames) {
        let pose = Id::Chase.pose(frame);
        let prop = tabby::layer_canvas(pose, frame, Layer::FrontProp);
        assert!(prop.p[..12 * 48].iter().any(|&v| v != tabby::TRANSPARENT));
        assert!(prop.p[12 * 48..].iter().all(|&v| v == tabby::TRANSPARENT));
        let arms = tabby::layer_canvas(pose, frame, Layer::Arms);
        let body = tabby::layer_canvas(pose, frame, Layer::Body);
        assert_eq!(body.p[34 * 48 + 36], tabby::TRANSPARENT);
        let resting = |x: usize| arms.p[35 * 48 + x] != tabby::TRANSPARENT;
        assert!(resting(15));
        assert_eq!(resting(25), frame == 0);
        assert_eq!(pose.paw_r > 0, frame != 0);
    }
}

#[test]
fn chin_shadow_is_continuous_across_the_muzzle() {
    let pose = Id::Lunch.pose(15);
    let head = tabby::layer_canvas(pose, 15, Layer::Head);
    let (x, y) = pose.head_origin();
    for row in [20, 21] {
        let center = ((y + row) * 48 + x) as usize;
        assert!(
            head.p[center - 5..=center + 5]
                .iter()
                .all(|&c| c == head.p[center])
        );
    }
}

#[path = "character_visual/anatomy.rs"]
mod anatomy;
