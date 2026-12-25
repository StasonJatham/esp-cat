use super::*;
pub const SPEC: Clip = Clip {
    frames: 8,
    trigger: |c, _| c.has(Context::RAIN),
    play: |_, _| {
        &[
            (0, 440),
            (1, 240),
            (2, 270),
            (3, 310),
            (0, 320),
            (1, 260),
            (2, 240),
            (3, 750),
        ]
    },
    ..WEATHER
};
pub fn pose(f: usize) -> Pose {
    let seasonal = f >= 4;
    let f = f % 4;
    Pose {
        paint: if seasonal { raincoat } else { umbrella },
        y: 3,
        eyes: if f == 2 { Eyes::Closed } else { Eyes::Open },
        ..sitting(f)
    }
}
fn umbrella(s: &mut Stamp, f: usize) {
    s(
        6,
        0,
        1,
        &[
            "..............##",
            ".........#####bb#####",
            "......###aabbbbbbaaaa###",
            "....##aaabbbbbbbbbaaaaac##",
            "..##aaaabbbbbbbbbbaaaaaacc##",
            ".#aaaaaabbbbbbbbbbaaaaaaaccc#",
            "#aaaaaaabbbbbbbbbbaaaaaaaaccc#",
            "##ccccc##ccccccccc##cccccccc##",
            "..#####..#########..########",
        ],
    );
    s(
        34,
        8,
        1,
        &[
            "#", "#", "#", "#", "#", "#", "#", "#", "#", "#", "#", "#", "#", "#", "#", "#", "#",
            "#", "#", "#", "#", "#", "#....#", ".####",
        ],
    );
    raincoat(s, f);
    s(32, 25, 1, &[".###.", "#www#", "#wyt#", ".###."]);
}
fn raincoat(s: &mut Stamp, f: usize) {
    let f = f % 4;
    jacket(s, "1", "2");
    for side in [-1, 1] {
        s(20 + 3 * side, 27, side, &["2222", "2112", ".22."]);
    }
    for (x, y) in [(2, 1), (39, 7), (44, 0), (4, 16)] {
        s(x, y + 3 * f as i32, 1, &[".a", "ab", "b."]);
    }
}
