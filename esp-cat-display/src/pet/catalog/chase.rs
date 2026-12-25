use super::*;
pub const SPEC: Clip = Clip {
    weight: |e| 2 + e.curious / 15 + e.bored / 20,
    play: |_, _| {
        &[
            (0, 420),
            (1, 190),
            (2, 150),
            (3, 110),
            (4, 140),
            (5, 170),
            (2, 150),
            (1, 180),
            (0, 420),
        ]
    },
    frames: 6,
    ..BONUS
};
pub fn pose(f: usize) -> Pose {
    Pose {
        prop: Prop::Butterfly,
        gaze: 1,
        gaze_y: -1,
        paw_r: f as i32,
        ..bob([0, 3, 2, 0, 1, 2][f])
    }
}
