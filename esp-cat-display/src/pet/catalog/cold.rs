use super::*;
pub const SPEC: Clip = Clip {
    trigger: |c, _| c.cold,
    bubble: Bubble::Text("Brrr ... kalt!"),
    play: cold_pause,
    pause: 7000,
    ..ALERT
};
pub fn pose(f: usize) -> Pose {
    Pose {
        head_dx: [0, -1, 0, 0][f],
        eyes: Eyes::Cold,
        look: CatLook {
            neck: Neck::Scarf,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    }
}
