use super::Painter;
use crate::pet::art::*;

pub(super) fn draw(p: &mut Painter, pose: &Pose) {
    let (x, y) = pose.head_origin();
    match pose.brow {
        Brow::Neutral => {}
        Brow::Raised => {
            p.stamp(x - 8, y + 6, 1, &["###"]);
            p.stamp(x + 5, y + 6, 1, &["###"]);
        }
        Brow::Angry => {
            p.stamp(x - 8, y + 6, 1, &[".###", "###."]);
            p.stamp(x + 4, y + 6, 1, &["###.", ".###"]);
        }
        Brow::Sad => {
            p.stamp(x - 8, y + 6, 1, &["###.", ".###"]);
            p.stamp(x + 4, y + 6, 1, &[".###", "###."]);
        }
    }
    if pose.look.mouth == Mouth::Smile || pose.eyes == Eyes::Happy {
        p.stamp(x - 9, y + 14, 1, &["pp"]);
        p.stamp(x + 7, y + 14, 1, &["pp"]);
    }
}
