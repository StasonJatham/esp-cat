use super::*;

pub const SPEC: Clip = Clip {
    priority: 5,
    trigger: |c, f| (6..9).contains(&c.hour) && f.tired > 0 && !c.at_desk(),
    play: |r, _| micro(r, SWISH),
    ..DAILY
};

pub fn pose(f: usize) -> Pose {
    Pose {
        eyes: Eyes::Half,
        ..sitting(f)
    }
}
