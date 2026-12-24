use super::*;

pub const SPEC: Clip = Clip {
    trigger: |c, _| c.has(Context::OVERCAST),
    ..WEATHER
};

pub fn pose(f: usize) -> Pose {
    Pose {
        paint: cloudy,
        gaze: [0, 1, 1, 0][f],
        gaze_y: if f == 1 { -1 } else { 0 },
        eyes: if f == 2 { Eyes::Closed } else { Eyes::Open },
        tail: [0, 1, 2, 1][f],
        ..sitting(0)
    }
}

fn cloudy(s: &mut Stamp, f: usize) {
    jacket(s, "a", "c");
    s(
        13,
        26,
        1,
        &[
            "bbbbbbbbbbbbbbb",
            "b7bbb7bbb7bbb7b",
            "7b7b7b7b7b7b7b7",
            "bbb7bbb7bbb7bbb",
        ],
    );
    s(
        34 - f as i32,
        3,
        1,
        &[
            ".....vvvv.....",
            "....v7777v....",
            "..vv777777vv..",
            ".v7777777777v.",
            "v777777777777v",
            "v7lllllllllllv",
            ".vvvvvvvvvvvv.",
        ],
    );
    s(
        35,
        11 - (f % 2) as i32,
        1,
        &["...ll..", "llll.l.", "......l", "..llll."],
    );
}
