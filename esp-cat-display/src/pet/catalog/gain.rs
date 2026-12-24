use super::*;
pub const SPEC: Clip = Clip {
    bubble: Bubble::Quote,
    trigger: |c, _| c.gain,
    weight: |_| 8,
    cooldown: 60000,
    play: |_, _| {
        &[
            (0, 540),
            (1, 250),
            (2, 300),
            (3, 260),
            (0, 1700),
            (1, 270),
            (0, 1200),
        ]
    },
    ..BONUS
};
pub fn pose(f: usize) -> Pose {
    Pose {
        prop: Prop::Coins,
        eyes: Eyes::Money,
        ..bob(f)
    }
}
