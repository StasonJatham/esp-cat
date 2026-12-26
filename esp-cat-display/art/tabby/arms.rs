use super::{PAW, Painter};
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    if pose.prop == Prop::Laptop
        || (matches!(pose.look.item, Item::Mug | Item::Espresso | Item::Latte)
            && pose.look.arms == Arms::Hold)
    {
        return;
    }
    let arm = [
        "wwwwwwwyy+",
        "wwwwwyygo+",
        "wwwwwwygor+",
        "wwwyygorrr+",
        "ywy+goooor+",
        "ty+gooorrr+",
        "to+wwwwwyt+",
    ];
    for s in [-1, 1] {
        let (x, y) = pose.paw_anchor(s);
        let lift = pose.paw_lift(s);
        if s > 0 && pose.swat != 0 {
            continue;
        } else if pose.look.arms == Arms::Hold {
            p.stamp(x - 3, y, 1, PAW);
        } else if s > 0 && pose.prop == Prop::Butterfly && lift > 0 {
            swat(p, lift, x - 3, y);
        } else if s > 0 && pose.meal_grip(s).is_some() {
            p.stamp(20, 26, s, &arm);
        } else if pose.stretch > 0 || lift > 0 {
            let wrist = (x - 20).abs() - 3;
            let elbow = (wrist + 2).min(11);
            p.stamp(
                20 + s * 6,
                29,
                s,
                &["#ygggoor#", "#yggoorr#", ".#goorr#.", "..#####.."],
            );
            for row in (y + 4..=30).rev() {
                let dx = if row >= 28 {
                    elbow - (row - 28)
                } else {
                    wrist + (row - y - 4).min(elbow - wrist)
                };
                p.stamp(20 + s * dx, row, s, &["#ygggor#"]);
            }
            p.stamp(
                x - 3 * s,
                y,
                s,
                &[
                    "..####..", ".#wwww#.", "#wpwwpw#", "#wwwwww#", "#wwppww#", ".#tyyt#.",
                    "..#yy#..",
                ],
            );
        } else {
            p.stamp(20, 26, s, &arm);
            p.stamp(x - 3 * s, y, s, PAW);
        }
    }
}

fn swat(p: &mut Painter, lift: i32, x: i32, y: i32) {
    let sleeve: &[&str] = match lift {
        1 => &[
            "....#####",
            "...#gggoo#",
            "..#ygggor#",
            ".#ygggoor#",
            "#yyggoorr#",
            "#yggorrr#",
            ".#goorr#",
            "..#####",
        ],
        2 => &[
            "....######",
            "...#gggoor#",
            "..#ygggoor#",
            "..#ygggoor#",
            "..#ygggoor#",
            "...#ygoorr#",
            "....#rrrr#",
            ".....####",
        ],
        3 => &[
            "......######",
            ".....#ygggor#",
            "....#ygggoor#",
            "...#ygggooor#",
            "..#yygggoorr#",
            "..#gggooorr#",
            "...#orrrr##",
            "....#####",
        ],
        4 => &[
            "..........#ygor#",
            ".........#yggor#",
            ".........#yggor#",
            ".......##ygggor#",
            "....###yygggoor#",
            "...#yyygggooor#",
            "..#yygggoorrr#",
            "..#gooorrr###",
            "...#######",
        ],
        _ => &[
            ".....#ygggor#",
            ".....#ygggor#",
            "....#ygggoor#",
            "...#yygggoor#",
            "..#yyggoorr#",
            "..#ggoorr##",
            "...######",
        ],
    };
    p.stamp(24, if lift == 4 { 23 } else { 26 }, 1, sleeve);
    let pads = &[
        "..####..", ".#wwww#.", "#wpwwpw#", "#wwwwww#", "#wwppww#", ".#tyyt#.", "..####..",
    ];
    p.stamp(x, y, 1, if matches!(lift, 3 | 4) { pads } else { PAW });
}

pub(super) fn bat(p: &mut Painter, phase: u8) {
    let (x, y) = [(26, 27), (28, 24), (29, 21), (31, 30)][usize::from(phase - 1)];
    p.stamp(
        25,
        26,
        1,
        &[
            ".######", "#ygoorr#", "#yggoor#", "#ygoorr#", ".#gorr#", "..####",
        ],
    );
    p.stamp(x, y, 1, PAW);
}
