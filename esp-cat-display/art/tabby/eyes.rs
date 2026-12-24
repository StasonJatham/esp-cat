use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    let look = pose.gaze;
    if pose.eyes == Eyes::Suspicious {
        p.stamp(x - 8, y + 9, 1, &["###....", "..#####", "..1w##."]);
        p.stamp(x + 4, y + 9, 1, &["....###", "#####..", ".1w##.."]);
        return;
    }
    for s in [-1, 1] {
        if pose.blink >= 2 && pose.eyes != Eyes::Closed {
            p.stamp(x + s * 4, y + 11, s, &["....#", "####."]);
            continue;
        }
        if pose.blink == 1 && matches!(pose.eyes, Eyes::Open | Eyes::Wide | Eyes::Sad | Eyes::Angry)
        {
            p.stamp(x + s * 4, y + 10, s, &["#####", ".###."]);
            continue;
        }
        if pose.eyes == Eyes::Money {
            p.stamp(
                x + s * 6 - 2,
                y + 7,
                1,
                &[
                    "..#..", ".####", "#.#..", ".###.", "..#.#", "####.", "..#..",
                ],
            );
            continue;
        }
        if pose.eyes == Eyes::Happy {
            p.stamp(x + s * 4, y + 10, s, &[".###.", "#...#"]);
            continue;
        }
        if pose.eyes == Eyes::Cold {
            p.stamp(x + s * 4, y + 10, s, &["#....", ".###.", "....#"]);
            continue;
        }
        match pose.eyes {
            Eyes::Closed => p.stamp(x + s * 4, y + 11, s, &["....#", "####."]),
            Eyes::Half => p.stamp(x + s * 4, y + 10, s, &["#####", ".###."]),
            Eyes::Sad => p.stamp(x + s * 4, y + 10, s, &["#....", ".#...", "..###"]),
            Eyes::Angry => p.stamp(x + s * 4, y + 9, s, &["#####", ".####", "..###"]),
            Eyes::Wide => p.stamp(x + s * 4, y + 8, s, &["####", "#ww#", "#ww#", "####"]),
            _ => {
                let gaze = pose.gaze_y;
                p.stamp(
                    x + s * 5 + look,
                    y + 9 + gaze,
                    s,
                    &["###", "###", "###", "###"],
                );
            }
        }
    }
}
