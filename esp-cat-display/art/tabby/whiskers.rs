use super::{Canvas, Painter, TRANSPARENT, paint_layer};
use crate::pet::art::{Layer, Pose, Prop, bend};

const FAN: [&[i32]; 3] = [
    &[13, 13, 12, 12, 12, 11, 11],
    &[15; 7],
    &[17, 17, 18, 18, 18, 19, 19],
];
const CURLED: [&[i32]; 2] = [&[14, 14, 14, 13], &[16; 4]];

pub(super) fn draw(p: &mut Painter, pose: &Pose, f: usize) {
    let (x, y, root, rays) = if pose.curl.is_some_and(|v| v >= 3) {
        (12, pose.y + pose.breath + 2, 6, CURLED.as_slice())
    } else {
        let (x, y) = pose.head_origin();
        let lift = i32::from(pose.prop == Prop::Bowl && bend(f) == 3);
        (x, y - lift, 10, FAN.as_slice())
    };
    let obstacles = pose
        .layers()
        .without(Layer::Head)
        .without(Layer::Body)
        .without(Layer::Face);
    let mut mask = Painter {
        b: Canvas::new(48, 40, TRANSPARENT),
        look: pose.look,
        paper: p.paper,
    };
    for layer in Layer::ORDER {
        if obstacles.contains(layer) {
            paint_layer(&mut mask, pose, f, layer);
        }
    }
    for side in [-1, 1] {
        for ray in rays {
            let length = ray
                .iter()
                .enumerate()
                .take_while(|&(i, &dy)| {
                    let u = x + side * (root + i as i32);
                    let v = y + dy;
                    (0..40).contains(&v)
                        && [u, u + side].into_iter().all(|px| {
                            (0..48).contains(&px)
                                && mask.b.p[v as usize * 48 + px as usize] == TRANSPARENT
                        })
                })
                .count();
            if length < 3 {
                continue;
            }
            for (i, &dy) in ray[..length].iter().enumerate() {
                let ink = if i + 2 >= length { "W" } else { "5" };
                p.stamp(x + side * (root + i as i32), y + dy, 1, &[ink]);
            }
        }
    }
}
