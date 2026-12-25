use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    let sway = pose.tail.clamp(-2, 9);
    let (last, border_radius, fill_radius) = match pose.look.tail {
        TailStyle::Classic => (17, 4, 3),
        TailStyle::Fluffy => (17, 5, 4),
        TailStyle::Short => (9, 4, 3),
    };
    for border in [true, false] {
        for i in 0i32..=last {
            let bend = (i - (last - 4)).max(0) * pose.tail_curl.clamp(-2, 2) / 4;
            let v = 33 - (17 - sway) * i * i / 289 + bend;
            let arc = [
                30, 31, 32, 34, 35, 37, 38, 39, 40, 40, 41, 41, 41, 41, 41, 41, 40, 40,
            ][i as usize];
            let (x, y) = pose.head_origin();
            let clearance = x + 18 + border_radius - (v - border_radius - y - 19).max(0);
            let u = arc.max(clearance).min(47 - border_radius);
            let tuft: &[&str];
            let radius;
            if border {
                radius = border_radius;
                if pose.look.tail == TailStyle::Fluffy {
                    tuft = &[
                        "....###....",
                        "..#######..",
                        ".#########.",
                        "###########",
                        "###########",
                        "###########",
                        "###########",
                        "###########",
                        ".#########.",
                        "..#######..",
                        "....###....",
                    ];
                } else {
                    tuft = &[
                        "..#####..",
                        ".#######.",
                        "#########",
                        "#########",
                        "#########",
                        "#########",
                        "#########",
                        ".#######.",
                        "..#####..",
                    ];
                }
            } else {
                radius = fill_radius;
                if pose.look.tail == TailStyle::Fluffy {
                    tuft = match i {
                        16.. => &[
                            "...www...",
                            "..wwwww..",
                            ".wwwwwww.",
                            "wwwwwwwww",
                            "wwwwwwwww",
                            "yyyyyyyyy",
                            ".yyyyyyy.",
                            "..yyyyy..",
                            "...yyy...",
                        ],
                        5..=6 | 10..=11 | 14 => &[
                            "...rrr...",
                            "..rrrrr..",
                            ".rrrrrrr.",
                            "rrrrrrrrr",
                            "rrrrrrrrr",
                            "+++++++++",
                            ".+rrrrr+.",
                            "..rrrrr..",
                            "...+++...",
                        ],
                        _ => &[
                            "...ggg...",
                            "..ggggg..",
                            ".ggooooo.",
                            "ggooooooo",
                            "ooooooooo",
                            "ooooooorr",
                            "oooooorrr",
                            ".oorrrrr.",
                            "..rrrrr..",
                        ],
                    };
                } else {
                    tuft = match i {
                        16.. => &[
                            "..www..", ".wwwww.", "wwwwwww", "wwwwwww", "yyyyyyy", ".yyyyy.",
                            "..yyy..",
                        ],
                        5..=6 | 10..=11 | 14 => &[
                            "..rrr..", ".rrrrr.", "rrrrrrr", "rrrrrrr", "+++++++", "+rrr++.",
                            "..+++..",
                        ],
                        _ => &[
                            "..ggg..", ".ggggg.", "goooooo", "ooooooo", "oooooor", ".oorrr.",
                            "..rrr..",
                        ],
                    };
                }
            }
            p.stamp(u - radius, v - radius, 1, tuft);
        }
    }
}
