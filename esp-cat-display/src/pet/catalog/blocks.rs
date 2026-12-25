use super::*;

pub const BLINK: Steps = &[(1, 85), (2, 115), (1, 80)];
pub const SWISH: Steps = &[(3, 140), (4, 160), (3, 150), (5, 110)];
pub const FLICK: Steps = &[(5, 120)];
pub const POP: Steps = &[(0, 360), (1, 320), (2, 380), (3, 360), (0, 640)];

pub fn micro(r: u32, main: Steps) -> Steps {
    match r % 10 {
        0 | 1 => BLINK,
        2 => SWISH,
        3 => FLICK,
        _ => main,
    }
}

pub const DAILY: Clip = Clip {
    frames: 12,
    ..DEFAULT
};
pub const BONUS: Clip = Clip {
    mode: Mode::Bonus,
    priority: 20,
    cooldown: 65000,
    ..DEFAULT
};
pub const ALERT: Clip = Clip {
    priority: 80,
    ..DEFAULT
};
pub const REACT: Clip = Clip {
    mode: Mode::React,
    priority: REACTION_PRIORITY,
    frames: 4,
    trigger: |_, _| false,
    cooldown: 1000,
    play: |_, _| &[(0, 220), (1, 260), (2, 220), (3, 300)],
    pause: 1200,
    ..DEFAULT
};
pub fn coffee_steps(r: u32) -> Steps {
    match r % 2 {
        0 => &[
            (0, 900),
            (1, 180),
            (2, 260),
            (3, 420),
            (1, 180),
            (0, 900),
            (1, 180),
            (4, 180),
            (5, 260),
            (6, 420),
            (4, 180),
        ],
        _ => &[(0, 1100), (1, 180), (7, 260), (0, 800)],
    }
}
pub fn coffee_pose(f: usize, item: Item) -> Pose {
    let sip = matches!(f, 2 | 3 | 5 | 6);
    Pose {
        eyes: match f {
            3 | 6 => Eyes::Closed,
            1 | 4 => Eyes::Half,
            _ => Eyes::Open,
        },
        milk_foam: item == Item::Latte && matches!(f, 4 | 7),
        mouth: if sip { 2 } else { 0 },
        gaze_y: if sip { -1 } else { 0 },
        look: CatLook {
            arms: Arms::Hold,
            item,
            ..CatLook::DEFAULT
        },
        ..sitting(f)
    }
}

pub const WEATHER: Clip = Clip {
    weight: |_| 9,
    cooldown: 600_000,
    play: |_, _| {
        &[
            (0, 660),
            (1, 480),
            (2, 220),
            (3, 580),
            (0, 460),
            (1, 420),
            (2, 180),
            (3, 780),
        ]
    },
    ..BONUS
};

pub fn cold_pause(random: u32, _: Feelings) -> Steps {
    match random % 4 {
        0 => &[(1, 150), (2, 170), (0, 18000)],
        1 => &[(3, 840), (0, 7200)],
        _ => &[(0, 6400)],
    }
}

pub fn jacket(s: &mut Stamp, cloth: &str, shade: &str) {
    for side in [-1, 1] {
        for y in 22..32 {
            let width = match y {
                22 => 11,
                23 | 31 => 12,
                24 | 30 => 13,
                _ => 14,
            };
            for i in 1..width {
                let col = if i == 8 && y >= 26 {
                    "#"
                } else if i > width - 3 || y == 31 {
                    shade
                } else {
                    cloth
                };
                s(20 + side * i, y, side, &[col]);
            }
            s(20 + side * width, y, side, &["#"]);
        }
        s(20, 22, side, &["###########", "#7777777###", ".#######"]);
        s(20 + side * 9, 29, side, &["7777"]);
    }
    s(
        19,
        23,
        1,
        &[
            "#l#", "#7#", ".#.", ".#.", ".#.", ".#.", ".#.", ".#.", ".#.",
        ],
    );
}

pub fn small_sun(s: &mut Stamp, f: usize) {
    s(
        36,
        3,
        1,
        &[
            "...222...",
            "..21112..",
            ".2111112.",
            "211111112",
            "211111112",
            "211111112",
            ".2111112.",
            "..21112..",
            "...222...",
        ],
    );
    let d = (f % 2) as i32;
    for side in [-1, 1] {
        s(40 + side * (6 + d), 7, side, &["1"]);
        s(40, 7 + side * (6 + d), side, &["1"]);
        for v in [-1, 1] {
            s(40 + side * (4 + d), 7 + v * (4 + d), side, &["1"]);
        }
    }
}

pub fn aloha(s: &mut Stamp) {
    for side in [-1, 1] {
        s(
            20,
            21,
            side,
            &[
                "...########....",
                "ww#7ppp#RpR##..",
                "w#77pP#RpRRRR#.",
                "#77pP#PRRRRRRP#",
                "P#pPp7#RRRRRRR#",
                "PP##P#RRPRRRRP#",
                "PRRRRRRR#RRRRP#",
                "PRRRRRRR#RRRRP#",
                "PRRRRRRR#pRRpP#",
                "PRRRRRRP#PppP#.",
                "PPPPPPPP#####..",
                "#########......",
            ],
        );
    }
    for (x, y, side) in [(7, 24, 1), (18, 26, -1), (29, 24, 1)] {
        s(x, y, side, &["..77.", "77w7.", ".7177", "77w7.", "..7.."]);
    }
    s(13, 26, 1, &["LT.", ".LL", "L..", "TL.", "..L"]);
    for side in [-1, 1] {
        s(20 + side * 8, 23, side, &[".TL", "LL.", "L.."]);
        s(20 + side * 10, 28, side, &[".LL", "LT."]);
    }
    s(
        21,
        26,
        1,
        &["..L.TL", "T.LLL.", ".LL.TL", ".L.LL.", "L...T."],
    );
    s(20, 25, 1, &["P", "1", "P", "P", "1", "P", "P"]);
}
