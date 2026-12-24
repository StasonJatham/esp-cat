use super::*;

pub const SPEC: Clip = Clip {
    play: |_, _| &[(0, 320), (1, 140), (2, 720), (3, 280)],
    ..REACT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        head_dy: [0, -1, -2, -1][f],
        tail: [0, 1, 3, 2][f],
        ..sitting(f)
    }
}
