use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    let curl = pose.curl.unwrap_or(0);
    let nose = x + if pose.eyes == Eyes::Suspicious {
        1
    } else {
        pose.gaze / 2
    } - curl;
    p.stamp(nose - 1, y + 13, 1, &["+++", "pPp", ".#."]);
    if pose.milk_foam && pose.look.item == Item::Latte && pose.mouth == 0 {
        p.stamp(
            nose - 5,
            y + 15,
            1,
            &["..t77#77t..", ".t7777777t.", "t77ll#ll77t", ".tt##.##tt."],
        );
    } else if pose.eyes == Eyes::Suspicious {
        p.stamp(x - 2, y + 15, 1, &["...#....", "..#.###.", "##.....#"]);
    } else if pose.mouth > 0 {
        p.stamp(
            x - 2,
            y + 15,
            1,
            match pose.mouth {
                4 => &[".###.", "#####", "#####", "#ppp#", ".###."],
                2 | 3 => &[".###.", ".###.", ".#p#."],
                _ => &[".###.", ".#p#."],
            },
        );
    } else {
        match pose.look.mouth {
            Mouth::Neutral => p.stamp(nose - 2, y + 15, 1, &["..#..", "##.##"]),
            Mouth::Smile => p.stamp(nose - 2, y + 15, 1, &["#...#", ".#.#.", "..#.."]),
            Mouth::Open => p.stamp(nose - 2, y + 15, 1, &[".###.", "#ppp#", ".###."]),
            Mouth::Chew => p.stamp(nose - 2, y + 15, 1, &[".#.#.", "#p#p#", ".#.#."]),
            Mouth::Sip => p.stamp(nose - 2, y + 15, 1, &["..#..", ".#p#.", "..#.."]),
        }
    }
}
