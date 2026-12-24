use super::Painter;
use crate::pet::art::*;

const GRIP: &[&str] = &[".###.", "#www#", "#www#", "#tyt#", ".###."];

fn sprite(item: Item) -> &'static [&'static str] {
    match item {
        Item::None => &[],
        Item::Cookie => &[
            "..####..", ".#1144#.", "#146514#", "#414446#", "#461641#", ".#4555#.", "..####..",
        ],
        Item::Fish => &[
            "..#####..#.",
            ".#bbbb###a#",
            "#b#7aaccca#",
            ".#aaac###a#",
            "..#####..#.",
        ],
        Item::Straw => &[
            ".....###.",
            "....#87#.",
            "....#7#..",
            ".####8##.",
            "#7bbbbba#",
            "#bappppa#",
            ".#p8p8a#.",
            ".#8p8pa#.",
            "..#####..",
        ],
        Item::Croissant => &[
            "...######...",
            "..#144114#..",
            ".#14145154#.",
            "#4154454154#",
            "#14#5555#45#",
            "#45.####.45#",
            ".##......##.",
        ],
        Item::Donut => &[
            "..#####..",
            ".#pp7pp#.",
            "#p1pppaP#",
            "#pp###pP#",
            "#7p###1P#",
            "#4PppPp4#",
            ".#45554#.",
            "..#####..",
        ],
        Item::Strawberry => &[
            "...#G#...",
            ".##GGG##.",
            ".#8G8G8#.",
            "#p88888P#",
            "#818181P#",
            ".#8888P#.",
            "..#18P#..",
            "...#P#...",
            "....#....",
        ],
        Item::Mug => &[
            ".########...",
            "#77544557#..",
            "#76666667##.",
            "#7bbbbbaa7a#",
            "#7b8b8ba#7a#",
            "#7b888ba###.",
            "#7bb8bba#...",
            ".#aaaaa#....",
            "..#####.....",
        ],
        Item::Espresso => &[
            ".######...",
            "#714447##.",
            "#756657#7#",
            ".#777l###.",
            "..#ll#....",
            "##77777##.",
            ".#######..",
        ],
        Item::Latte => &[
            "..#####..",
            ".#77777#.",
            "#77ww777#",
            "#744444a#",
            "#756665a#",
            ".#7555a#.",
            ".#7444a#.",
            ".#7wwwa#.",
            ".#7777a#.",
            ".#bbbbb#.",
            "..#####..",
        ],
    }
}

pub(super) fn draw(p: &mut Painter, pose: &Pose, f: usize) {
    let (x, y) = pose.head_origin();
    let item = pose.look.item;
    let drink = matches!(item, Item::Mug | Item::Espresso | Item::Latte);
    if item != Item::None {
        let rows = sprite(item);
        let width = rows[0].len() as i32;
        let ix = x - width / 2 + i32::from(matches!(item, Item::Mug | Item::Espresso));
        let iy = if drink && pose.mouth == 0 {
            y + 32 - rows.len() as i32 - if matches!(f, 1 | 4) { 3 } else { 0 }
        } else {
            y + 16
        };
        if drink && iy >= y + 22 {
            let drift = (f % 3) as i32;
            p.stamp(x - 3 + drift, iy - 5, 1, &[".v..", "v..l", ".l..", "..v."]);
        }
        p.stamp(ix, iy, 1, rows);
        if drink {
            let gy = iy + rows.len() as i32 - 5;
            if pose.look.arms == Arms::Hold {
                for (ax, side) in [(ix - 1, -1), (ix + width - 1, 1)] {
                    for j in gy + 2..y + 29 {
                        p.stamp(ax + side * ((j - gy) / 3), j, side, &["ygo#"]);
                    }
                }
            }
            p.stamp(ix - 4, gy, 1, GRIP);
            p.stamp(ix + width - 1, gy, 1, GRIP);
        }
    }
    for (side, held) in [(-1, pose.paw_item_l), (1, pose.paw_item_r)] {
        if held == Item::None || drink && held == item {
            continue;
        }
        let (ax, ay) = pose.paw_anchor(side);
        let rows = sprite(held);
        p.stamp(
            ax - rows[0].len() as i32 / 2,
            ay - rows.len() as i32 + 2,
            1,
            rows,
        );
    }
}
