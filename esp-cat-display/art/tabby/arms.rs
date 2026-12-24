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
                    "..####..", ".#wwww#.", "#wpwwpw#", "#wwppww#", "#wppppw#", ".#tyyt#.",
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
            let ax = if s < 0 { 29 } else { 31 };
            p.stamp(ax, (16 - lift).max(2), s, &arm);
            let px = if s < 0 { 28 } else { 32 };
            p.stamp(px, (9 - lift).max(0), s, PAW);
            continue;
        }
        if work || pose.stretch > 0 {
            continue;
        }
        p.stamp(20, 26 - lift / 2, s, &arm);
        p.stamp(20 + (if meal { 9 } else { 2 }) * s, 32 - lift, s, PAW);
    }
    if pose.look.arms == Arms::Hold {
        p.stamp(x - 9, y + 22 - pose.paw_l.clamp(0, 4), 1, PAW);
        p.stamp(x + 3, y + 22 - pose.paw_r.clamp(0, 4), 1, PAW);
    }
}
