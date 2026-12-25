use super::*;
pub const SPEC: Clip = Clip {
    priority: 60,
    trigger: |c, _| c.is_night() && !c.has(Context::PRESENT),
    enter: &[(10, 350), (11, 230), (1, 180), (2, 250)],
    pause: 1050,
    play: |r, _| {
        if r % 10 == 0 {
            FLICK
        } else {
            &[(6, 500), (7, 620), (8, 760), (9, 480), (6, 430)]
        }
    },
    ..DAILY
};
pub fn pose(f: usize) -> Pose {
    let n = match f {
        10 => 0,
        11 => 1,
        1 => 2,
        2 => 3,
        _ => 4,
    };
    Pose {
        curl: Some(n),
        x: 20 - n,
        y: 4 + 2 * n,
        eyes: Eyes::Half,
        ..sitting(f)
    }
}
