use super::*;
pub const SPEC: Clip = Clip {
    mode: Mode::Tap,
    priority: 90,
    cooldown: 3000,
    bubble: Bubble::Text("Schnurr ..."),
    play: |_, _| &[(1, 170), (2, 240), (3, 160), (2, 260), (1, 180), (0, 600)],
    ..DEFAULT
};
pub fn pose(f: usize) -> Pose {
    Pose {
        tail: f as i32,
        twitch: f == 1,
        ..hearts::pose(f)
    }
}
