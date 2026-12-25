use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose, f: usize) {
    if pose.look.neck != Neck::Scarf {
        return;
    }
    let (x, _) = pose.head_origin();
    let br = pose.breath;
    p.stamp(
        x - 12,
        22 + br,
        1,
        &[
            "#########################",
            "#bbbbaaacccbbbbaaacccbbb#",
            "#aaaacccbbbbaaacccbbbaaa#",
            ".#######################.",
        ],
    );
    if pose.prop == Prop::Door {
        super::gust::scarf(p, f);
        return;
    }
    p.stamp(
        x - 12 + pose.tail_curl.clamp(-1, 1),
        26 + br,
        1,
        &[
            ".................#abb#",
            ".................#caa#",
            ".................#bbc#",
            ".................#aab#",
            ".................#c#c#",
        ],
    );
    for u in [1, 37] {
        p.stamp(
            u,
            5 + br + f as i32 * 2,
            1,
            &["..a..", "b.b.b", ".bbb.", "b.b.b", "..a.."],
        );
    }
}
