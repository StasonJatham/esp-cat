use super::*;
pub const SPEC: Clip = Clip {
    trigger: |c, _| c.summer_outfit(Context::HOT),
    weight: |_| 10,
    play: |_, _| {
        &[
            (0, 220),
            (1, 210),
            (2, 220),
            (3, 210),
            (0, 220),
            (1, 210),
            (2, 220),
            (3, 720),
        ]
    },
    ..WEATHER
};
pub fn pose(f: usize) -> Pose {
    Pose {
        paint: fan,
        eyes: Eyes::Half,
        mouth: 2,
        twitch: f == 2,
        ..sitting(f)
    }
}
fn fan(s: &mut Stamp, f: usize) {
    s(
        30,
        18,
        1,
        &[
            "....#######",
            "..##lllllll##",
            ".#llVVVVVVVll#",
            "#llVVVVVVVVVll#",
            "#lVVVVVVVVVVVl#",
            "#lVVVVVVVVVVVl#",
            "#lVVVVVVVVVVVl#",
            "#lVVVVVVVVVVVl#",
            "#lVVVVVVVVVVVl#",
            "#llVVVVVVVVVll#",
            ".#llVVVVVVVll#",
            "..##lllllll##",
            "....#######",
            "......#l#",
            "......#l#",
            "......#l#",
            "...#########",
            "..#lllllllll#",
            "..###########",
        ],
    );
    for j in 0..4 {
        let a = (j + f) % 4;
        let shift = f as i32 % 2;
        let (x, y) = [(36, 20), (40, 23), (36, 26), (32, 23)][a];
        s(x + shift, y, 1, &["bb", "aaa", "aa"]);
    }
    s(36, 23, 1, &[".w.", "www", ".w."]);
    s(24 - f as i32, 23, 1, &["bbbbb", "..aaa"]);
}
