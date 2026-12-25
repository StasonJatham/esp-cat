use super::{Canvas, Color};
use crate::pet::art::*;

mod arms;
mod body;
pub mod bubble;
mod effects;
mod eyes;
mod face;
mod glasses;
mod gust;
mod hats;
mod head;
mod item;
mod mouth;
mod neck;
mod palette;
mod props;
mod tail;
mod whiskers;
use palette::{fur_color, outline_color};

pub const TRANSPARENT: Color = u32::MAX;

pub(super) struct Painter {
    pub b: Canvas,
    pub look: CatLook,
    pub paper: Color,
}

impl Painter {
    pub(super) fn stamp(&mut self, x: i32, y: i32, side: i32, rows: &[&str]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                let Some(rgb) = self.color(ch) else {
                    assert_eq!(ch, b'.', "invalid sprite colour");
                    continue;
                };
                let (u, v) = (x + side * i as i32, y + j as i32);
                let v = v + self.b.h as i32 - 40;
                if (0..48).contains(&u) && (0..self.b.h as i32).contains(&v) {
                    self.b.p[v as usize * 48 + u as usize] = rgb;
                }
            }
        }
    }
}

fn thicken_outline(b: &mut Canvas, outline: Color, paper: Color) {
    let src = b.p.clone();
    for y in 0..b.h as i32 {
        for x in 0..48i32 {
            if src[y as usize * 48 + x as usize] != outline {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (u, v) = (x + dx, y + dy);
                if !(0..48).contains(&u) || !(0..b.h as i32).contains(&v) {
                    continue;
                }
                let k = v as usize * 48 + u as usize;
                if src[k] != paper && src[k] != outline && src[k] != TRANSPARENT {
                    b.p[k] = outline;
                }
            }
        }
    }
}

include!("brush.rs");

fn compose_small<const HEIGHT: usize>(
    pose: &Pose,
    f: usize,
    paper: Color,
    layers: LayerSet,
    background: Color,
    thicken: bool,
) -> Canvas {
    let mut painter = Painter {
        b: Canvas::new(48, HEIGHT, background),
        look: pose.look,
        paper,
    };
    let layers = LayerSet(layers.0 & pose.layers().0);
    if pose.prop == Prop::Door && layers.contains(Layer::FrontProp) {
        props::doorway(&mut painter);
    }
    for layer in Layer::ORDER {
        if layers.contains(layer) {
            paint_layer(&mut painter, pose, f, layer);
        }
    }
    let owner = if pose.curl.is_some_and(|n| n >= 3) {
        Layer::Body
    } else {
        Layer::Face
    };
    if pose.whiskers && layers.contains(owner) {
        whiskers::draw(&mut painter, pose, f);
    }
    if thicken && pose.look.outline == Outline::Bold {
        let outline = outline_color(pose.look.outline);
        thicken_outline(&mut painter.b, outline, background);
    }
    painter.b
}

fn scale_out(b: &Canvas, bg: Color, compact: bool) -> Canvas {
    let mut out = Canvas::new(48, 224, bg);
    if compact {
        for j in 0..160 {
            out.p[(64 + j) * 48..(65 + j) * 48].copy_from_slice(&b.p[j / 4 * 48..(j / 4 + 1) * 48]);
        }
        return out;
    }
    for j in 0..200 {
        out.p[(12 + j) * 48..(13 + j) * 48].copy_from_slice(&b.p[j / 5 * 48..(j / 5 + 1) * 48]);
    }
    out
}

pub fn small(p: Pose, f: usize, paper: Color) -> Canvas {
    small_with_padding::<40>(p, f, paper)
}

pub fn small_with_padding<const HEIGHT: usize>(p: Pose, f: usize, paper: Color) -> Canvas {
    compose_small::<HEIGHT>(&p, f, paper, p.layers(), paper, true)
}

pub fn cat(p: Pose, f: usize, paper: Color, compact: bool) -> Canvas {
    let b = compose_small::<40>(&p, f, paper, p.layers(), paper, true);
    scale_out(&b, paper, compact)
}

pub fn layers(p: Pose, f: usize, layers: LayerSet, paper: Color, compact: bool) -> Canvas {
    let b = compose_small::<40>(&p, f, paper, layers, paper, true);
    scale_out(&b, paper, compact)
}

pub fn layer(p: Pose, f: usize, layer: Layer, compact: bool) -> Canvas {
    let b = compose_small::<40>(&p, f, 0xffffff, LayerSet::single(layer), TRANSPARENT, false);
    scale_out(&b, TRANSPARENT, compact)
}

pub fn layer_canvas(p: Pose, f: usize, layer: Layer) -> Canvas {
    compose_small::<40>(&p, f, 0xffffff, LayerSet::single(layer), TRANSPARENT, false)
}
