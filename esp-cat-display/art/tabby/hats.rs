use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    let top = y - pose.look.hat.headroom();
    match pose.look.hat {
        Hat::None => {}
        Hat::Santa => {
            p.stamp(
                x - 9,
                top,
                1,
                &[
                    ".........#######",
                    ".......##ppPPPPP##",
                    ".....##ppPPPPPPPpp##",
                    "....#ppPPPPPPPPP##pp#",
                    "...#pPPPPPPPPPPPP#.##",
                    "..#################",
                    ".#wwwwwwwwwwwwwwww#",
                    ".#wwwwwwwwwwwwwwww#",
                    "..################",
                ],
            );
            let lag = i32::from(pose.head_dx < 0);
            p.stamp(
                x + 9 + lag,
                top + 4 - lag,
                1,
                &[".###.", "#www#", "#www#", "####."],
            );
        }
        Hat::Wizard => p.stamp(
            x - 11,
            top,
            1,
            &[
                ".........#######.......",
                "........#aaccc##.......",
                ".......#aacc##.........",
                "......#a1ccc#..........",
                ".....#a111ccc#.........",
                "....#acc1ccc1c#........",
                "...#ccccc1ccccc#.......",
                "..##222211122222###....",
                ".#aaaccccccaaaaaaaa##..",
                "#####################..",
            ],
        ),
        Hat::Beret => p.stamp(
            x - 11,
            top,
            1,
            &[
                "...........###.........",
                "..........#P8#.........",
                "......######P#####.....",
                "...###pp8888888888##...",
                ".##p88888888888888PP#..",
                "#p88888888888888PPPPP#.",
                "#888888888888PPPPPP##..",
                ".##PPPPPPPPPPPP###.....",
                "...#VVVVVVVVVVVV#......",
                "....############.......",
            ],
        ),
        Hat::Chef => p.stamp(
            x - 10,
            top,
            1,
            &[
                "...####.#####.####...",
                "..#7777#77777#7777#..",
                ".#77777777777777777#.",
                "#777777777777777777l#",
                "#7l7777l77777l7777ll#",
                ".##l777l77777l777l##.",
                "...#lllllllllllll#...",
                "...#777777777777l#...",
                "...#888888888888P#...",
                "...###############...",
            ],
        ),
        Hat::Headset => {
            p.stamp(
                x - 9,
                y,
                1,
                &[
                    "...#############..",
                    ".##lllllllllllll##",
                    "##VVVVVVVVVVVVVVV##",
                ],
            );
            for s in [-1, 1] {
                p.stamp(
                    x + 12 * s,
                    y + 2,
                    s,
                    &[
                        ".#V#", ".#l#", ".#l#", ".#l#", ".#l#", "#####", "#llvV#", "#lvvV#",
                        "#lvvV#", "#vvvV#", "#vvvV#", "#vvVV#", "#####",
                    ],
                );
            }
            p.stamp(
                x + 3,
                y + 15,
                1,
                &[
                    "...........##",
                    "..........##.",
                    "####....###",
                    "#ll######",
                    "####",
                ],
            );
        }
        Hat::Cap => {
            p.stamp(
                x - 11,
                top,
                1,
                &[
                    "........#######........",
                    ".....###aaaaaaa###.....",
                    "..###aaacccccccaaa###..",
                    ".#aaaccccccccccccccaa#.",
                    "#aaccccccygggyccccccca#",
                    "#ccccccccggwggcccccccc#",
                    ".#cccccccgggggccccccc#.",
                    "..#VVVVVVVgggVVVVVVV#..",
                    "..#yyyyyyyygyyyyyyyy#..",
                    "...#################...",
                    "....#VVVVVVVVVVVVV#....",
                    "......###########......",
                ],
            );
        }
        Hat::Beanie => {
            p.stamp(
                x - 10,
                top,
                1,
                &[
                    ".........###.........",
                    ".......##aaa##.......",
                    ".....##aaaaaaa##.....",
                    "...##aaaaaaaaaaa##...",
                    "..#aaaaaaaaaaaaaaa#..",
                    ".#aaacccccccccccaaa#.",
                    ".#ccccccccccccccccc#.",
                    ".###################.",
                    "#bbbbbbbbbbbbbbbbbbb#",
                    "#aaaaaaaaaaaaaaaaaaa#",
                    ".###################.",
                ],
            );
        }
        Hat::Crown => {
            p.stamp(
                x - 6,
                top,
                1,
                &[
                    "##...###...##",
                    "#1#..#1#..#1#",
                    "#11##171##11#",
                    "#21111111112#",
                    "#11711811711#",
                    "#22222222222#",
                    "#############",
                ],
            );
        }
        Hat::Party => {
            p.stamp(
                x - 6,
                top,
                1,
                &[
                    "......p......",
                    ".....###.....",
                    "....#PPP#....",
                    "...#PPbPP#...",
                    "..#PPPbbbP#..",
                    ".#bbbbPPPPP#.",
                    "#############",
                ],
            );
        }
    }
}
