use super::*;

pub const SPEC: Clip = Clip {
    trigger: |c, _| c.summer_outfit(Context::WARM),
    ..WEATHER
};

pub fn pose(f: usize) -> Pose {
    Pose {
        paint: sunny_drink,
        look: CatLook {
            glasses: Glasses::Shades,
            ..CatLook::DEFAULT
        },
        tail: [2, 1, 0, 1][f],
        ..sitting(0)
    }
}

fn sunny_drink(s: &mut Stamp, f: usize) {
    small_sun(s, f);
    aloha(s);
    let lift = [0, 1, 2, 1][f];
    s(
        20,
        19 - lift,
        1,
        &[
            "88.......",
            "..8..GGG.",
            "..8.GGG..",
            "###8###1#",
            "#7b1111a#",
            "#b11112a#",
            ".#1222a#.",
            ".#2222a#.",
            ".#bbbbb#.",
            "..#####..",
        ],
    );
    s(27, 24 - lift, 1, &[".###.", "#www#", "#wyt#", ".###."]);
}
