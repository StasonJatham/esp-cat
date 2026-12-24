use super::*;
pub const SPEC: Clip = Clip {
    priority: 5,
    trigger: |c, _| c.hour == 12 && c.minute < 30,
    play: |r, e| {
        if r % 120 < 20 + e.hungry as u32 {
            &[
                (6, 170),
                (7, 170),
                (8, 280),
                (9, 165),
                (8, 260),
                (7, 180),
                (6, 210),
                (10, 390),
            ]
        } else {
            micro(r, SWISH)
        }
    },
    ..DAILY
};
pub fn pose(f: usize) -> Pose {
    let a = bend(f);
    let mut p = sitting(f);
    p.prop = Prop::Bowl;
    p.y += 2 * a;
    if a >= 2 {
        p.eyes = Eyes::Closed;
    }
    if f != 10 {
        p.gaze_y = 1;
    }
    p.mouth = (f == 6) as i32;
    p
}
