use super::*;

pub const SPEC: Clip = Clip {
    play: |_, _| &[(0, 280), (1, 160), (2, 620), (3, 220)],
    ..REACT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        head_dy: [0, 1, 2, 1][f],
        paw_l: [0, 2, 4, 2][f],
        paw_r: [0, 1, 4, 3][f],
        gaze: [-1, -1, 0, 1][f],
        ..sitting(f)
    }
}
