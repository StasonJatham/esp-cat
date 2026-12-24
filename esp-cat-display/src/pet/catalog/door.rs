use super::*;

pub const SPEC: Clip = Clip {
    priority: 110,
    trigger: |c, _| c.door,
    play: cold_pause,
    pause: 7000,
    ..ALERT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        x: 17,
        head_dx: [0, -1, 0, 1][f],
        gaze: if f == 3 { 2 } else { 0 },
        eyes: if f == 3 { Eyes::Open } else { Eyes::Cold },
        twitch: f == 1,
        tail: [0, 0, 0, 2][f],
        prop: Prop::Door,
        look: CatLook {
            neck: Neck::Scarf,
            tail: TailStyle::Short,
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    }
}
