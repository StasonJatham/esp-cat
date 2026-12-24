use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    match pose.look.glasses {
        Glasses::None => {}
        Glasses::Monocle => p.stamp(
            x + 2,
            y + 7,
            1,
            &[
                "..####...",
                ".#1112#..",
                "#17...2#.",
                "#1....2#.",
                "#2....2#.",
                ".#2222#..",
                "..####2..",
                ".......2.",
                ".......1.",
                "........2",
                "........1",
            ],
        ),
        Glasses::Aviator => p.stamp(
            x - 10,
            y + 8,
            1,
            &[
                ".###################.",
                "#bbavvvv#222#bbavvvv#",
                "#bavvvVV#####bavvvVV#",
                "#avvvVVV#...#avvvVVV#",
                ".#vvVVV#.....#vvVVV#.",
                "..#####.......#####..",
            ],
        ),
        Glasses::Hearts => p.stamp(
            x - 9,
            y + 8,
            1,
            &[
                ".##.##.......##.##.",
                "#p8#88#.....#p8#88#",
                "#p8888#######p8888#",
                ".#888#.......#888#.",
                "..#8#.........#8#..",
                "...#...........#...",
            ],
        ),
        Glasses::Round | Glasses::Nerd => {
            let rim: &[&str] = if pose.look.glasses == Glasses::Round {
                &[
                    "...#####...",
                    ".##.....##.",
                    ".#......7#.",
                    "#........7#",
                    "#.........#",
                    "#.........#",
                    "#.........#",
                    ".##.....##.",
                    "...#####...",
                ]
            } else {
                &[
                    ".#########.",
                    "#.........#",
                    "#.......77#",
                    "#........7#",
                    "#.........#",
                    "#.........#",
                    "#.........#",
                    "#.........#",
                    ".#########.",
                ]
            };
            for side in [-1, 1] {
                p.stamp(x + side, y + 6, side, rim);
                p.stamp(x + 11 * side, y + 10, side, &["###"]);
            }
            p.stamp(x, y + 10, 1, &["#"]);
        }
        Glasses::Shades => p.stamp(
            x - 11,
            y + 7,
            1,
            &[
                ".#########...#########.",
                "##DDbDNNN#####DDbDNNN##",
                "#1Db7DNDNN###NDb7DNDN1#",
                ".#b7DNDNN#...#b7DNDNN#.",
                ".#TDNDNND#...#TDNDNND#.",
                "..#DDDDD#.....#DDDDD#..",
                "..######.......######..",
            ],
        ),
    }
}
