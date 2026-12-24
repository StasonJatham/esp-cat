use super::*;

pub const SPEC: Clip = Clip {
    priority: 254,
    trigger: |c, _| !c.online,
    play: |r, _| match r % 4 {
        0 => &[(2, 120), (0, 360)],
        1 => &[(1, 150), (3, 230), (0, 400)],
        _ => &[(1, 180), (0, 350)],
    },
    pause: 3200,
    ..ALERT
};

pub fn pose(f: usize) -> Pose {
    Pose {
        paint: tears,
        eyes: if f == 2 { Eyes::Closed } else { Eyes::Open },
        look: CatLook {
            ears: Ears::Folded,
            ..CatLook::DEFAULT
        },
        tail: 4,
        ..sitting(0)
    }
}

fn tears(s: &mut Stamp, f: usize) {
    for side in [-1, 1] {
        s(20, 8, side, &["...##", ".....##"]);
        if f != 2 {
            s(20, 11, side, &[".....#7#"]);
        }
        let drop = if side == 1 { [0, 1, 0, 3][f] } else { 0 };
        s(20 + side * 6, 15 + drop, side, &[".a.", "b7a", ".a."]);
    }
    s(18, 17, 1, &["w###w", "#www#"]);
}
