use super::*;

pub const SPEC: Clip = Clip {
    frames: 8,
    trigger: |c, _| c.has(Context::FROST),
    ..WEATHER
};

pub fn pose(f: usize) -> Pose {
    let seasonal = f >= 4;
    let f = f % 4;
    Pose {
        paint: frost,
        eyes: if f == 1 { Eyes::Closed } else { Eyes::Half },
        head_dx: if f == 1 { -1 } else { 0 },
        look: CatLook {
            hat: if seasonal { Hat::None } else { Hat::Beanie },
            ..CatLook::DEFAULT
        },
        ..sitting(0)
    }
}

fn frost(s: &mut Stamp, f: usize) {
    let f = f % 4;
    jacket(s, "G", "V");
    s(
        8,
        22,
        1,
        &[
            "#########################",
            "#88pp888pp888pp888pp888p#",
            "#PP88PPP88PPP88PPP88PPP8#",
            ".#######################.",
        ],
    );
    s(24, 26, 1, &["#p8P#", "#p8P#", "#ppp#", "#88P#", ".p.p."]);
    if f > 0 {
        s(
            26 + f as i32 * 2,
            16 - f as i32 * 2,
            1,
            &["..ll..", ".l77l.", "l7777l", ".llll."],
        );
    }
}
