use super::*;
pub const SPEC: Clip = Clip {
    priority: 255,
    trigger: |c, _| c.meeting,
    pause: 750,
    play: |r, _| {
        micro(
            r,
            if r % 10 <= 6 {
                &[(6, 110), (7, 120), (8, 180), (9, 110), (6, 135)]
            } else {
                &[(11, 140), (10, 155), (11, 120), (10, 180), (11, 135)]
            },
        )
    },
    ..DAILY
};
pub fn pose(f: usize) -> Pose {
    let mut p = sitting(f);
    p.look.hat = Hat::Headset;
    p.y += bend(f);
    p.mouth = match f {
        10 => 2,
        11 => 1,
        _ => 0,
    };
    p
}
