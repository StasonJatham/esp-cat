use super::*;

pub const SPEC: Clip = Clip {
    frames: 8,
    trigger: |c, _| c.has(Context::SNOW),
    ..WEATHER
};

pub fn pose(f: usize) -> Pose {
    let f = f % 4;
    Pose {
        paint: ski,
        head_dx: [0, 1, 0, -1][f],
        tail: [0, 1, 3, 2][f],
        ..sitting(0)
    }
}

fn ski(s: &mut Stamp, f: usize) {
    let seasonal = f >= 4;
    let f = f % 4;
    jacket(s, "8", "P");
    for side in [-1, 1] {
        s(
            20 + 2 * side,
            25,
            side,
            &["77777777777", ".7777777777", ".....PPPPPP"],
        );
        s(20 + 3 * side, 29, side, &["PPP"]);
    }
    let x = 20 + [0, 1, 0, -1][f];
    for side in [-1, 1] {
        if !seasonal {
            s(
                x,
                0,
                side,
                &[
                    "77#",
                    "77#",
                    "88888##",
                    "8P88P888##",
                    "8P88P88P88#",
                    "77777777777#",
                    "############",
                ],
            );
        }
        s(
            x,
            9,
            side,
            &[
                "##############",
                "VV#bb7aaaa#VV#",
                "VV#b7aaaac#VV#",
                "###7aaaacc####",
                "..#aaaccc#",
                "...######",
            ],
        );
    }
    for (x, y) in [(0, 0), (37, 5), (42, 18), (3, 19)] {
        s(
            x,
            (y + f as i32 * 3) % 32,
            1,
            &["..a..", "b.b.b", ".b7b.", "b.b.b", "..a.."],
        );
    }
}
