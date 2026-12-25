use super::{PAW, Painter};
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose, work: bool, meal: bool) {
    let (x, y) = pose.head_origin();
    if matches!(pose.look.item, Item::Mug | Item::Espresso | Item::Latte)
        && pose.look.arms == Arms::Hold
    {
        return;
    }
    if pose.stretch > 0 {
        for s in [-1, 1] {
            for j in 0..=6 {
                p.stamp(
                    20 + s * (4 + j * pose.stretch / 2),
                    29 - j * pose.stretch / 2,
                    s,
                    &["#ygggor#", "#yggoor#", "#yggoor#"],
                );
            }
            p.stamp(
                20 + s * (4 + 3 * pose.stretch),
                26 - 3 * pose.stretch,
                s,
                &[
                    "..####..", ".#wwww#.", "#wpwwpw#", "#wwwwww#", "#wwppww#", ".#tyyt#.",
                    "..#yy#..",
                ],
            );
        }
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
        let lift = if s < 0 {
            pose.paw_l.max(0)
        } else {
            pose.paw_r.max(0)
        }
        .clamp(0, 6);
        if pose.look.arms == Arms::Hold {
            continue;
        }
        let raised = if s < 0 {
            pose.paw_l > 0
        } else {
            pose.look.arms == Arms::Wave || pose.paw_r > 0
        };
        if raised {
            if s > 0 && pose.prop == Prop::Butterfly {
                swat(p, lift);
                continue;
            }
            let wrist = 20 + s * (9 + lift / 2);
            let top = 22 - lift / 3;
            let length = 28 - top;
            p.stamp(20 + s * 6, 30, s, &["#ygggor#", ".#goor#.", "..####.."]);
            for step in (0..=length).rev() {
                let dx = (wrist - 20).abs() - step * (3 + lift / 2) / length;
                p.stamp(20 + s * dx, top + 4 + step, s, &["#ygggor#"]);
            }
            p.stamp(
                wrist,
                top,
                s,
                &[
                    "..####..", ".#wwww#.", "#wpwwpw#", "#wwwwww#", "#wwppww#", "#wppppw#",
                    ".#tyyt#.",
                ],
            );
            continue;
        }
        if work || pose.stretch > 0 {
            continue;
        }
        p.stamp(20, 26 - lift / 2, s, &arm);
        if s > 0 && matches!(pose.prop, Prop::Meal(d, 6..=15) if d.held()) {
            continue;
        }
        p.stamp(20 + (if meal { 9 } else { 2 }) * s, 32 - lift, s, PAW);
    }
    if pose.look.arms == Arms::Hold {
        p.stamp(x - 9, y + 22 - pose.paw_l.clamp(0, 4), 1, PAW);
        p.stamp(x + 3, y + 22 - pose.paw_r.clamp(0, 4), 1, PAW);
    }
}

fn swat(p: &mut Painter, lift: i32) {
    let (x, y, sleeve): (i32, i32, &[&str]) = match lift {
        1 => (
            22,
            29,
            &[
                "....#####",
                "...#gggoo#",
                "..#ygggor#",
                ".#ygggoor#",
                "#yyggoorr#",
                "#yggorrr#",
                ".#goorr#",
                "..#####",
            ],
        ),
        2 => (
            27,
            26,
            &[
                "....######",
                "...#gggoor#",
                "..#ygggoor#",
                "..#ygggoor#",
                "..#ygggoor#",
                "...#ygoorr#",
                "....#rrrr#",
                ".....####",
            ],
        ),
        3 => (
            32,
            23,
            &[
                "......######",
                ".....#ygggor#",
                "....#ygggoor#",
                "...#ygggooor#",
                "..#yygggoorr#",
                "..#gggooorr#",
                "...#orrrr##",
                "....#####",
            ],
        ),
        4 => (
            34,
            20,
            &[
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
        ),
        _ => (
            30,
            23,
            &[
                ".....#ygggor#",
                ".....#ygggor#",
                "....#ygggoor#",
                "...#yygggoor#",
                "..#yyggoorr#",
                "..#ggoorr##",
                "...######",
            ],
        ),
    };
    p.stamp(24, if lift == 4 { 23 } else { 26 }, 1, sleeve);
    let pads = &[
        "..####..", ".#wwww#.", "#wpwwpw#", "#wwwwww#", "#wwppww#", ".#tyyt#.", "..####..",
    ];
    p.stamp(x, y, 1, if matches!(lift, 3 | 4) { pads } else { PAW });
}
