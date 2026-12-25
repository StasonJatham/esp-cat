use super::*;

pub const SPEC: Clip = visitor::SPEC;

pub fn pose(f: usize) -> Pose {
    Pose {
        eyes: if f == 2 { Eyes::Suspicious } else { Eyes::Open },
        head_dy: [0,-1,0,1][f],
        ear_l: 0,
        paint: |s, i| {
            let dx = [0,2,0,-2][i];
            let x = 14 + dx;
            s(x, 23, 1, &[
                "....###....",
                "....#2#....",
                "..##111##..",
                ".#1711112#.",
                ".#7111112#.",
                ".#1111122#.",
                "#211112222#",
                "#111111112#",
                "###########",
            ]);
            s(x+4-dx,32,1,&["#2#","###"]);
            if dx != 0 {
                for side in [-1,1] {
                    s(x+5+side*6,25,side,&[".1","..1","..1",".1"]);
                }
            }
        },
        ..visitor::pose(f)
    }
}
