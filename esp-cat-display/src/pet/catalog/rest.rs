use super::*;
pub const SPEC: Clip = Clip {
    mode: Mode::Event,
    priority: 45,
    trigger: |c, _| c.at_desk(),
    weight: |e| u8::from(e.work_minutes >= 90),
    bubble: Bubble::Text("Zeit für eine Pause?"),
    cooldown: 5400000,
    play: |_, _| &[(0, 900), (1, 450), (2, 500), (3, 1500), (0, 1800)],
    ..DEFAULT
};
pub fn pose(f: usize) -> Pose {
    Pose {
        stretch: [0, 1, 2, 1][f],
        eyes: Eyes::Closed,
        mouth: 1,
        ..bob(f)
    }
}
