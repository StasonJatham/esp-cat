use super::*;

pub const SPEC: Clip = Clip {
    priority: REACTION_PRIORITY - 2,
    frames: 16,
    trigger: |c, _| c.guard,
    enter: &[(0, 620), (8, 120), (9, 720), (8, 140), (0, 850)],
    pause: 1650,
    play: |r, _| match r % 8 {
        0 => &[(1, 150), (3, 1350), (1, 170), (0, 520), (2, 100), (0, 320)],
        1 => &[(4, 140), (5, 1100), (6, 190), (5, 620), (4, 170), (0, 280)],
        2 => &[(1, 650), (0, 300), (4, 850), (0, 300)],
        3 => &[(7, 230), (0, 260), (2, 110), (0, 240)],
        4 => &[(8, 160), (9, 640), (8, 180), (0, 320)],
        5 => &[(4, 420), (6, 120), (5, 550), (0, 210), (1, 560), (0, 280)],
        6 => &[(2, 90), (0, 150), (2, 100), (7, 300), (0, 280)],
        _ => &[(2, 100), (0, 380)],
    },
    ..ALERT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        gaze: match f {
            1 | 3 => -2,
            4..=6 => 2,
            _ => 0,
        },
        head_dx: match f {
            3 => -1,
            5 | 6 => 1,
            _ => 0,
        },
        head_dy: match f {
            7 | 11 | 13 => 1,
            12 => 2,
            14 => -1,
            _ => 0,
        },
        paint: uniform,
        y: 5,
        eyes: match f {
            10 | 11 => Eyes::Half,
            2 | 12 | 13 => Eyes::Closed,
            14 => Eyes::Wide,
            _ => Eyes::Open,
        },
        mouth: i32::from(f == 14) * 2,
        ear_r: i32::from(f == 13),
        twitch: matches!(f, 6 | 15),
        tail: [0, 1, 0, 2, 1, 2, 4, 1, 2, 4, 1, 2, 2, 1, 4, 2][f],
        look: CatLook {
            hat: Hat::Cap,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    }
}

fn uniform(s: &mut Stamp, f: usize) {
    for side in [-1, 1] {
        s(
            20,
            25,
            side,
            &[
                "NN7777NNNNNNNN#",
                "N77lbNccN1111ac#",
                "NlbbNcccNNNNNcc#",
                "NNbNccccccNcccc#",
                "NNNcccccccNcaac#",
                "NNccccccccNa11a#",
                "NNNNNNNNNNNcccc#",
                "vvNNVVVNNNNNNNN#",
                "11NNNNNNNNNNNN#",
            ],
        );
    }
    s(
        12,
        22,
        1,
        &[
            "N", "N", "N", "NvNNN", "NNNNNNN", "NvVVVvN", "NbTTTbN", "NNNNNNN", "NlVlVlN",
            "NNNNNNN",
        ],
    );
    s(
        22,
        26,
        1,
        &[
            ".NN1NN.", "N17111N", "N11111N", "N12121N", ".N212N.", "..N1N..",
        ],
    );
    s(18, 31, 1, &["N111N", "N1N1N", "N111N"]);
    if matches!(f, 5 | 6) {
        let y = 25 - i32::from(f == 6);
        s(
            31,
            y,
            1,
            &[
                ".....NNNN....11.",
                "NNNNNaba1N.11...",
                "NvpvNcbb7N....11",
                "NVVVNccb7N.11...",
                "NNNNNNcc1N....11",
                ".....NNNN.11....",
            ],
        );
    }
    if f == 8 || f == 9 {
        let salute = f == 9;
        let y = if salute { 9 } else { 17 };
        s(
            29,
            y,
            1,
            &[
                ".####",
                "#wtyw##",
                "#wwwygg#",
                ".#gyggoo#",
                "..##ooro#",
                "....#rr+#",
                "....#NNNN#",
                "....#1111#",
                "....#aaac#",
                "....#accc#",
                "....#accN#",
            ],
        );
        if salute {
            s(
                32,
                20,
                1,
                &[
                    ".#accN#", ".#accN#", ".#accN#", ".#accN#", ".#cccN#", ".#cccN#", "..#ccN#",
                    "..#cN#", "...##",
                ],
            );
        }
    }
}
