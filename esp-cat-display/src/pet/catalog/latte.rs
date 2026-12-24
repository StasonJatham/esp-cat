use super::*;

pub const SPEC: Clip = Clip {
    priority: 30,
    frames: 8,
    trigger: |c, _| c.has(Context::LATTE),
    pause: 1400,
    play: |r, _| coffee_steps(r),
    ..DEFAULT
};

pub fn pose(f: usize) -> Pose {
    coffee_pose(f, Item::Latte)
}
