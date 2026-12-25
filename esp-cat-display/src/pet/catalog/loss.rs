use super::*;

pub const SPEC: Clip = Clip {
    trigger: |c, _| c.loss,
    ..gain::SPEC
};

pub fn pose(f: usize) -> Pose {
    Pose {
        eyes: if f == 2 { Eyes::Closed } else { Eyes::Sad },
        brow: Brow::Sad,
        head_dy: [0, 1, 2, 1][f],
        tail: 4,
        look: CatLook {
            ears: Ears::Folded,
            ..CatLook::DEFAULT
        },
        paint: |s, i| {
            let drop = [0, 1, 3, 2][i];
            s(26, 15 + drop, 1, &[".a.", "b7a", ".a."]);
            s(18, 17, 1, &["w###w", "#www#"]);
        },
        ..sitting(0)
    }
}
