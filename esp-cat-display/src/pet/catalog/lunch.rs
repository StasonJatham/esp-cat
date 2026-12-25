use super::*;
pub const SPEC: Clip = Clip {
    priority: 5,
    trigger: |c, _| c.hour == 12 && c.minute < 30,
    play: |r, e| {
        if r % 120 < 20 + e.hungry as u32 {
            &[
                (6, 140), (7, 180), (8, 220), (9, 190), (10, 230), (11, 180),
                (12, 210), (13, 180), (14, 180), (15, 320), (0, 360),
            ]
        } else {
            micro(r, SWISH)
        }
    },
    frames: 16,
    ..DAILY
};
pub fn pose(f: usize) -> Pose {
    let mut p = sitting(f);
    Dish::Spaghetti.serve(&mut p, f);
    p
}
