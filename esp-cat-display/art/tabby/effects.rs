use super::Painter;
use crate::pet::art::*;

const COIN: &[&str] = &[".+++.", "+ygy+", "+gog+", "+ygy+", ".+++."];
const SPARK: &[&str] = &["..1..", "..1..", "11711", "..1..", "..1.."];
const NOTE: &[&str] = &[
    "..##.", "..##.", "..##.", ".###.", ".###.", "#.##.", "#..#.",
];

fn zzz(p: &mut Painter, pose: &Pose, f: usize) {
    let (x, y) = pose.head_origin();
    let drift = (f % 2) as i32;
    p.stamp(
        (x + 11).min(38),
        (y - 1).max(0) - drift,
        1,
        &["zzzz", "..z", ".z", "zzzz"],
    );
    p.stamp(
        (x + 18).min(42),
        (y - 5).max(0) - drift,
        1,
        &["zzzzz", "...z", "..z", ".z", "zzzzz"],
    );
}

fn sparkle(p: &mut Painter, _pose: &Pose, f: usize) {
    let step = (f % 2) as i32;
    p.stamp(3 + step, 8 + step, 1, SPARK);
    p.stamp(40 - step, 13 - step, 1, SPARK);
    p.stamp(37, 26 + step, 1, SPARK);
}

fn note(p: &mut Painter, pose: &Pose, f: usize) {
    let (x, y) = pose.head_origin();
    let wobble = (f % 2) as i32;
    p.stamp((x + 12 + wobble).min(40), (y + 1).max(0), 1, NOTE);
    p.stamp((x - 16 - wobble).max(2), (y + 4).max(0), 1, NOTE);
}

fn steam(p: &mut Painter, pose: &Pose, f: usize) {
    let (x, y) = pose.head_origin();
    let drift = (f % 2) as i32;
    for s in [-1, 1] {
        p.stamp(
            (x + s * 7 - 1).clamp(2, 42),
            (y + 9 - drift).max(0),
            1,
            &["l.l", ".l.", "l.l", ".l."],
        );
    }
}

fn sweat(p: &mut Painter, pose: &Pose, _f: usize) {
    let (x, y) = pose.head_origin();
    p.stamp(
        (x + 13).min(43),
        (y + 2).max(0),
        1,
        &[".b.", "bab", "bwb", ".b."],
    );
}

fn dizzy(p: &mut Painter, pose: &Pose, f: usize) {
    let (x, y) = pose.head_origin();
    let step = (f % 2) as i32;
    let pts = [
        (x - 14 + step, y + 1),
        (x + 12 - step, y + 2),
        (x - 5 + step, y - 2),
        (x + 5 - step, y - 2),
    ];
    for (i, (px, py)) in pts.into_iter().enumerate() {
        p.stamp(
            px.clamp(0, 43),
            py.max(0),
            1,
            if i % 2 == 0 {
                &["1.1", ".1.", "1.1"]
            } else {
                &[".1.", "111", ".1."]
            },
        );
    }
}

fn coin_rain(p: &mut Painter, pose: &Pose, f: usize) {
    let step = f as i32;
    for i in 0..4 {
        let base_x = [2, 10, 34, 42][i];
        let phase = (step * 3 + i as i32 * 5) % 14;
        p.stamp(base_x, 1 + phase, 1, COIN);
    }
    sparkle(p, pose, f);
}

pub(super) fn draw(p: &mut Painter, pose: &Pose, f: usize) {
    if pose.prop == Prop::Door && (4..40).contains(&f) {
        super::gust::wind(p, f);
    }
    for effect in pose.effects {
        match effect {
            Effect::None => {}
            Effect::Zzz => zzz(p, pose, f),
            Effect::Sparkle => sparkle(p, pose, f),
            Effect::Note => note(p, pose, f),
            Effect::Steam => steam(p, pose, f),
            Effect::Sweat => sweat(p, pose, f),
            Effect::Dizzy => dizzy(p, pose, f),
            Effect::CoinRain => coin_rain(p, pose, f),
            Effect::Hearts => hearts(p, pose, f),
            Effect::Blush => blush(p, pose),
            Effect::StockUp => stock(p, pose, f, -1),
            Effect::StockDown => stock(p, pose, f, 1),
        }
    }
}

fn hearts(p: &mut Painter, pose: &Pose, f: usize) {
    let (x, y) = pose.head_origin();
    let drift = (f as i32 % 2) * 2;
    for (dx, dy) in [(-13, 1), (11, 3), (-6, -4)] {
        p.stamp(
            (x + dx + drift).clamp(1, 40),
            (y + dy - drift).max(0),
            1,
            &[
                ".PP.PP.", "PppPppP", "PpppppP", ".PpppP.", "..PpP..", "...P...",
            ],
        );
    }
}

fn blush(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    for s in [-1, 1] {
        p.stamp(x + s * 7, y + 14, s, &["ppp"]);
    }
}

fn stock(p: &mut Painter, pose: &Pose, f: usize, dir: i32) {
    let (x, y) = pose.head_origin();
    let bob = (f % 2) as i32;
    let px = (x + 12).min(38);
    let py = (y + 1 + bob).max(0);
    if dir < 0 {
        p.stamp(
            px,
            py,
            1,
            &[
                "....a", "...aa", "..aaa", ".aaa.", "aaaaa", "a.a..", "..a..",
            ],
        );
    } else {
        p.stamp(
            px,
            py,
            1,
            &[
                "..a..", "a.a..", "aaaaa", ".aaa.", "..aaa", "...aa", "....a",
            ],
        );
    }
}
