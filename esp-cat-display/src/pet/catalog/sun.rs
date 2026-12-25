use super::*;

pub const SPEC: Clip = Clip {
    trigger: |c, _| c.summer_outfit(Context::SUN),
    ..WEATHER
};

pub fn pose(f: usize) -> Pose {
    Pose {
        paint: sunshine,
        eyes: Eyes::Happy,
        head_dy: [0, -1, 0, 0][f],
        look: CatLook {
            glasses: Glasses::Aviator,
            mouth: Mouth::Smile,
            ..CatLook::DEFAULT
        },
        tail: [0, 1, 3, 1][f],
        ..sitting(0)
    }
}

fn sunshine(s: &mut Stamp, f: usize) {
    small_sun(s, f);
    aloha(s);
}
