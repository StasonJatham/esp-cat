use super::*;
pub const SPEC: Clip = Clip {
    weight: |e| 2 + e.happy / 10,
    play: |_, _| POP,
    ..BONUS
};
pub fn pose(f: usize) -> Pose {
    Pose {
        prop: Prop::Hearts,
        eyes: Eyes::Happy,
        ..bob(f)
    }
}
