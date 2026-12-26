use super::{PAW, Painter};
#[path = "meals.rs"]
mod meals;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose, f: usize, work: bool, meal: bool) {
    let (x, y) = (pose.x, pose.y);
    if work {
        p.stamp(
            5,
            34,
            1,
            &[
                "###############################",
                "#lllllllllllllllllllllllllllll#",
                ".#vvvvvvvvvvvvvvvvvvvvvvvvvvv#.",
                "..###########################..",
            ],
        );
        for s in [-1, 1] {
            if s > 0 && pose.swat != 0 {
                super::arms::bat(p, pose.swat);
                continue;
            }
            let (ax, ay) = pose.paw_anchor(s);
            p.stamp(ax - 3, ay, 1, PAW);
        }
        p.stamp(
            11,
            25,
            1,
            &[
                ".#################.",
                "#lllllllllllllllll#",
                "#lvvvvvvvvvvvvvvvv#",
                "#lvvvvvvvvvvvvvvvv#",
                "#lvvvvvvwwwvvvvvvv#",
                "#lvvvvvwwwwwvvvvvv#",
                "#lvvvvvvwwwvvvvvvv#",
                "#lvvvvvvvwvvvvvvvv#",
                "#lvvvvvvvvvvvvvvvv#",
                "#VVVVVVVVVVVVVVVVV#",
                "###################",
            ],
        );
    }
    if let Prop::Meal(dish, phase) = pose.prop {
        meals::draw(p, pose, dish, phase);
    } else if meal {
        p.stamp(
            11,
            28,
            1,
            &[
                "......###.###",
                "...###ggr#rrg##",
                "..#ogrogggogroor#",
                "###################",
                "#lllllllllllllllll#",
                ".#vvvvvvvwvvvvvvv#.",
                ".#vvvvvvwwwvvvvvv#.",
                "..#vvvvvvwvvvvvv#..",
                "..#VVVVVVVVVVVVV#..",
                "...#############...",
            ],
        );
    }
    match pose.prop {
        Prop::Coins | Prop::Hearts => {
            p.stamp(x - 3, y + 15, 1, &["#.....#", ".#####.", "..ppp.."]);
            for (a, j) in [(2, 2), (34, 0)] {
                let z = 2 + ((f + j) % 4) as i32 * 2;
                if pose.prop == Prop::Coins {
                    p.stamp(a, z, 1, &[".+++.", "+ygy+", "+gog+", "+ygy+", ".+++."]);
                } else {
                    p.stamp(
                        a,
                        z,
                        1,
                        &[
                            ".PP.PP.", "PppPppP", "PpppppP", ".PpppP.", "..PpP..", "...P...",
                        ],
                    );
                }
            }
        }
        Prop::Butterfly => {
            let step = [0, 1, 2, 3, 2, 1][f % 6];
            p.stamp(
                37 + step,
                6 - step,
                1,
                &[
                    "a.....a", ".a...a.", "bbbcPPP", "abbcppP", ".aacPP.", "..c.c..",
                ],
            );
        }
        _ => {}
    }
}

pub(super) fn doorway(p: &mut Painter) {
    p.stamp(
        27,
        2,
        1,
        &[
            "###################.",
            "#lllllllllllllllll#.",
            "#vVVVVVVVVVVVVVVVv#.",
            "#v#aaaaaaaaaaa#VlV#.",
            "#v#abbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbb77bbbbb#VlV#.",
            "#v#bbb7777bbbb#VlV#.",
            "#v#bb7777777bb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbbb#VlV#.",
            "#v#bbbbbbbbbGG#VlV#.",
            "#v#bbbbGGbbGGG#VlV#.",
            "#v#bbbGGGGGGGG#VlV#.",
            "#v#bGGGGGGGGGG#VlV#.",
            "#v#GGGGGGGGGGG#VlV#.",
            "#v#GGGGGGGGGGG#VlV#.",
            "#v#ttttttttttt#VlV#.",
            "#v#yyyyyyyyyyy#VlV#.",
            "#v#ttttttttttt#VlV#.",
            "#v#ttttttttttt#VlV#.",
            "#v#yyyyyyyyyyy#VlV#.",
            "#v#ttttttttttt#VlV#.",
            "#v#ttttttttttt#VlV#.",
            "#v#############VlV#.",
            "#lllllllllllllllll#.",
            "###################.",
        ],
    );
    p.stamp(
        35,
        3,
        1,
        &[
            "..........##",
            "........##4#",
            "......##444#",
            "....##44455#",
            "..##4445545#",
            ".#444554445#",
            ".#454444645#",
            ".#454466545#",
            ".#454655545#",
            ".#454655545#",
            ".#454655545#",
            ".#454655545#",
            ".#454666645#",
            ".#454444445#",
            ".#4##444445#",
            ".##11#44445#",
            ".##12#44445#",
            ".#4##444445#",
            ".#454444445#",
            ".#454666645#",
            ".#454655545#",
            ".#454655545#",
            ".#454655545#",
            ".#454655545#",
            ".#454665545#",
            ".#454446645#",
            ".#455444445#",
            "..##5544445#",
            "....##55445#",
            "......##555#",
            "........##5#",
            "..........##",
        ],
    );
}
