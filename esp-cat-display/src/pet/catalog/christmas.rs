use super::*;
pub const SPEC: Clip = Clip {
    trigger: |c, _| c.holiday('A'),
    cooldown: 600_000,
    weight: |_| 12,
    play: |_, _| &[(0, 1200), (1, 250), (2, 160), (3, 1500)],
    ..BONUS
};
pub fn pose(f: usize) -> Pose {
    Pose {
        paint: hat,
        y: 5,
        ..bob(f)
    }
}
fn hat(s: &mut Stamp, f: usize) {
    s(
        9,
        0,
        1,
        &[
            "...........#########",
            ".........##PPPPPPPPP##",
            ".......##PPPPPPPPPPPPp##",
            "......#pppPPPPPPPPPPPPpp#",
            "....##ppPPPPPPPPPPPPP##pp#",
            "...#pppPPPPPPPPPPPPP#..#pp#",
            "..#ppPPPPPPPPPPPPPPPP#..#p#",
            ".######################..##",
            "#wwwwwwwwwwwwwwwwwwwwww#",
            "#wwwwwwwwwwwwwwwwwwwwww#",
            ".######################",
        ],
    );
    s(
        32,
        6 + (f % 2) as i32,
        1,
        &[".###.", "#www#", "#www#", ".###."],
    );
}
