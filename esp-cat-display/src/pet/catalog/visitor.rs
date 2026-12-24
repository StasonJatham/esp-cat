use super::*;

pub const SPEC: Clip = Clip {
    mode: Mode::Event,
    trigger: |_, _| false,
    ..ALERT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        gaze: 2,
        eyes: Eyes::Suspicious,
        head_dx: 2,
        ear_l: 1,
        ear_r: 1,
        head_dy: 1,
        breath: i32::from(f == 1),
        tail: [0, 1, 2, 1][f],
        ..sitting(0)
    }
}
