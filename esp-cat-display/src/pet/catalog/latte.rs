use super::*;

pub const SPEC: Clip = Clip {
    priority: 30,
    frames: 8,
    trigger: |c, _| c.has(Context::LATTE),
    pause: 1400,
    play: |r, _| {
        if r.is_multiple_of(2) {
            &[
                (0, 660),
                (1, 180),
                (2, 260),
                (3, 420),
                (4, 230),
                (7, 1060),
                (4, 180),
                (5, 260),
                (6, 420),
                (4, 230),
                (7, 1250),
            ]
        } else {
            &[(0, 780), (1, 180), (2, 280), (3, 380), (4, 240), (7, 1340)]
        }
    },
    ..DEFAULT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        milk_foam: matches!(f, 4 | 7),
        ..coffee_pose(f, Item::Latte)
    }
}
