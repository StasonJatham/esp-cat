use super::{Canvas, Painter, TRANSPARENT, paint_layer};
use crate::pet::art::{Layer, Pose, Prop, bend};

pub(super) fn draw(p: &mut Painter, pose: &Pose, f: usize) {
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
    draw_rays(p, pose, f, |x, y| mask.b.p[y * 48 + x] != TRANSPARENT);
}

include!("rays.rs");
