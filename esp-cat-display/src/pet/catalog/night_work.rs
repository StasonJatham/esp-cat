use super::*;

const WAKE: Steps = &[
    (6, 330), (7, 240), (8, 230), (9, 420), (10, 190),
    (11, 680), (10, 210), (9, 520), (3, 380), (0, 620),
];

pub const SPEC: Clip = Clip {
    priority: 60,
    enter: WAKE,
    trigger: |c, _| c.is_night() && c.has(Context::PRESENT),
    pause: 1250,
    play: |r, _| match r % 6 {
        0 => &[(3, 370), (4, 570), (3, 240), (5, 420)],
        1 => &[(5, 690), (3, 260)],
        _ => &[(1, 260), (2, 290), (0, 350), (1, 280), (2, 310), (3, 220)],
    },
    ..DAILY
};

pub fn pose(f: usize) -> Pose {
    match f {
        6..=8 => super::sleep::pose([1, 11, 10][f - 6]),
        9..=11 => super::yawn::pose([0, 6, 8][f - 9]),
        _ => Pose {
            eyes: match f {
                3 | 4 => Eyes::Closed,
                5 => Eyes::Open,
                _ => Eyes::Half,
            },
            y: 2,
            head_dy: i32::from(f == 4) - i32::from(f == 5),
            ..super::work::pose([0, 6, 7, 2, 9, 10][f])
        },
    }
}
