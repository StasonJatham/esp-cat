use super::*;

pub const SPEC: Clip = Clip {
    play: |_, _| &[(0, 640), (1, 520), (2, 150), (3, 480)],
    ..REACT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        breath: [0, -1, -1, 0][f],
        tail: [0, 0, 1, 2][f],
        twitch: f == 2,
        ..sitting(f)
    }
}
