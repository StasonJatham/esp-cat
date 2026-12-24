use super::*;
pub const SPEC: Clip = Clip {
    weight: |e| 2 + e.curious / 15 + e.bored / 20,
    play: |_, _| {
        &[
            (0, 420),
            (1, 220),
            (2, 180),
            (3, 300),
            (2, 210),
            (1, 220),
            (0, 420),
        ]
    },
    ..BONUS
};
pub fn pose(f: usize) -> Pose {
    Pose {
        prop: Prop::Butterfly,
        gaze: 1,
        ..bob(f)
    }
}
