use super::*;

const BREATH: u8 = 40;
const BLINK: u8 = 41;
const EAR: u8 = 42;
const TAIL: u8 = 43;
const GUST: [(u8, u16); 45] = {
    let mut frames = [(0, 0); 45];
    let mut i = 0;
    while i < 36 {
        frames[i] = (4 + i as u8, 60);
        i += 1;
    }
    let rest = [
        (0, 1180),
        (BLINK, 180),
        (0, 1420),
        (BREATH, 1300),
        (0, 1820),
        (EAR, 160),
        (0, 860),
        (BREATH, 1160),
        (0, 920),
    ];
    while i < frames.len() {
        frames[i] = rest[i - 36];
        i += 1;
    }
    frames
};

pub const SPEC: Clip = Clip {
    priority: REACTION_PRIORITY - 1,
    frames: 44,
    trigger: |c, _| c.door,
    play: |random, _| match random % 4 {
        0 => &[
            (1, 150),
            (2, 170),
            (0, 1320),
            (BREATH, 1180),
            (0, 1900),
            (EAR, 170),
            (0, 1230),
            (3, 910),
            (BLINK, 160),
            (0, 1730),
            (BREATH, 1280),
            (0, 1850),
            (TAIL, 380),
            (0, 1670),
            (BREATH, 1220),
            (0, 1240),
            (BLINK, 160),
            (0, 1600),
        ],
        1 => &[
            (3, 840),
            (BLINK, 150),
            (0, 1570),
            (BREATH, 1250),
            (0, 1820),
            (TAIL, 450),
            (0, 1960),
        ],
        2 => &GUST,
        _ => &[
            (BREATH, 1150),
            (0, 1240),
            (EAR, 150),
            (0, 1390),
            (BLINK, 170),
            (0, 1150),
            (BREATH, 850),
            (0, 300),
        ],
    },
    pause: 0,
    ..ALERT
};

pub fn pose(f: usize) -> Pose {
    let idle = f as u8;
    Pose {
        breath: -i32::from(idle == BREATH),
        blink: if idle == BLINK { 2 } else { 0 },
        x: 17,
        head_dx: match f {
            1 | 11..=32 => -1,
            3 => 1,
            _ => 0,
        },
        gaze: if f == 3 { 2 } else { 0 },
        eyes: if f == 3 { Eyes::Open } else { Eyes::Cold },
        twitch: idle == EAR || matches!(f, 1 | 12..=14 | 27..=28),
        tail: if idle == TAIL {
            5
        } else if matches!(f, 3 | 15..=24) {
            2
        } else {
            0
        },
        prop: Prop::Door,
        look: CatLook {
            neck: Neck::Scarf,
            tail: TailStyle::Short,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    }
}
