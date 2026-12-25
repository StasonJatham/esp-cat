use super::*;

pub const SPEC: Clip = visitor::SPEC;

pub fn pose(f: usize) -> Pose {
    Pose {
        eyes: if f == 2 { Eyes::Closed } else { Eyes::Open },
        brow: Brow::Raised,
        look: CatLook {
            ears: Ears::Folded,
            mouth: Mouth::Open,
            ..CatLook::DEFAULT
        },
        tail: [4, 3, 1, 2][f],
        twitch: f == 1,
        paint: |s, i| {
            if i != 2 {
                for side in [-1, 1] {
                    s(
                        20,
                        10,
                        side,
                        &[
                            ".....###",
                            "....#ww##",
                            "....#w###",
                            "....#####",
                            ".....###",
                        ],
                    );
                }
            }
        },
        ..sitting(0)
    }
}
