use super::*;

pub const SPEC: Clip = Clip {
    mode: Mode::Bonus,
    priority: 20,
    cooldown: 60_000,
    trigger: |c, f| (6..9).contains(&c.hour) && f.tired > 0,
    weight: |e| (e.tired / 8).max(1),
    play: |_, _| {
        &[
            (1, 180),
            (6, 160),
            (7, 160),
            (8, 480),
            (9, 170),
            (6, 150),
            (2, 270),
            (10, 550),
        ]
    },
    ..DAILY
};

pub fn pose(f: usize) -> Pose {
    let a = bend(f);
    Pose {
        stretch: a,
        y: 3 - a / 2 - (f == 10) as i32,
        eyes: if f == 2 || a >= 2 {
            Eyes::Closed
        } else if f == 10 {
            Eyes::Open
        } else {
            Eyes::Half
        },
        mouth: if a > 0 { a + 1 } else { 0 },
        ..sitting(f)
    }
}
