use super::{Canvas, Color};
use crate::pet::art::*;

mod arms;
mod body;
pub mod bubble;
mod effects;
mod eyes;
mod face;
mod glasses;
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

pub(super) const PAW: &[&str] = &[
    "..####..", ".#wwww#.", "#wwwwww#", "#wtwwtw#", ".#tyyt#.", "..####..",
];

pub(super) struct Painter {
    pub b: Canvas,
    pub look: CatLook,
    pub paper: Color,
}

impl Painter {
    fn color(&self, ch: u8) -> Option<Color> {
        if ch == b'.' {
            return None;
        }
        if ch == b'#' {
            return Some(outline_color(self.look.outline));
        }
        if let Some(c) = fur_color(self.look.fur, ch) {
            return Some(c);
        }
        Some(match ch {
            b'p' => 0xfa8876,
            b'P' => 0xba4754,
            b'a' => 0x5ca7ed,
            b'b' => 0xa7ddff,
            b'c' => 0x264f96,
            b'v' => 0x78838a,
            b'V' => 0x394147,
            b'l' => 0xcbd3d9,
            b'W' => {
                if self.paper > 0x900000 {
                    0x764130
                } else {
                    0xb47c59
                }
            }
            b'z' => {
                if self.paper > 0x900000 {
                    0x555555
                } else {
                    0xdddddd
                }
            }
            b'1' => 0xffd34d,
            b'2' => 0xd99a1a,
            b'3' => 0x7a4a00,
            b'4' => 0xc98a4a,
            b'5' => 0x8a5a2b,
            b'6' => 0x4a2c14,
            b'7' => 0xf5f5f5,
            b'8' => 0xe23b3b,
            b'G' => 0x569b54,
            b'N' => 0x172538,
            b'D' => 0x23506a,
            b'T' => 0x42c7bd,
            b'L' => 0x14776e,
            b'R' => 0xea5052,
            _ => panic!("invalid sprite colour"),
        })
    }

    pub(super) fn stamp(&mut self, x: i32, y: i32, side: i32, rows: &[&str]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                let Some(rgb) = self.color(ch) else {
                    continue;
                };
                let (u, v) = (x + side * i as i32, y + j as i32);
                if (0..48).contains(&u) && (0..40).contains(&v) {
                    self.b.p[v as usize * 48 + u as usize] = rgb;
                }
            }
        }
    }
}

fn thicken_outline(b: &mut Canvas, outline: Color, paper: Color) {
    let src = b.p.clone();
    for y in 0..40i32 {
        for x in 0..48i32 {
            if src[y as usize * 48 + x as usize] != outline {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (u, v) = (x + dx, y + dy);
                if !(0..48).contains(&u) || !(0..40).contains(&v) {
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

fn paint_custom(painter: &mut Painter, pose: &Pose, f: usize) {
    let paint = pose.paint;
    let mut stamp = |x: i32, y: i32, side: i32, rows: &[&str]| painter.stamp(x, y, side, rows);
    paint(&mut stamp, f);
}

fn paint_layer(painter: &mut Painter, pose: &Pose, f: usize, layer: Layer) {
    let work = pose.prop == Prop::Laptop;
    let meal = pose.prop == Prop::Bowl;
    let sleep = pose.curl.is_some();
    let motion = if sleep { bend(f) } else { pose.stretch };
    match layer {
        Layer::Tail => {
            if !sleep {
                tail::draw(painter, pose);
            }
        }
        Layer::Body => body::draw(painter, pose, sleep, motion),
        Layer::Arms => arms::draw(painter, pose, work, meal),
        Layer::Head => head::draw(painter, pose),
        Layer::Face => face::draw(painter, pose),
        Layer::Eyes => eyes::draw(painter, pose),
        Layer::Mouth => mouth::draw(painter, pose),
        Layer::Glasses => glasses::draw(painter, pose),
        Layer::Hat => hats::draw(painter, pose),
        Layer::Neck => neck::draw(painter, pose, f),
        Layer::Item => item::draw(painter, pose, f),
        Layer::FrontProp => props::draw(painter, pose, f, work, meal),
        Layer::Effects => {
            effects::draw(painter, pose, f);
            paint_custom(painter, pose, f);
        }
        Layer::Bubble => {}
    }
}

fn compose_small(
    pose: &Pose,
    f: usize,
    paper: Color,
    layers: LayerSet,
    background: Color,
    thicken: bool,
) -> Canvas {
    let mut painter = Painter {
        b: Canvas::new(48, 40, background),
        look: pose.look,
        paper,
    };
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
    compose_small(&p, f, paper, p.layers(), paper, true)
}

pub fn cat(p: Pose, f: usize, paper: Color, compact: bool) -> Canvas {
    let b = compose_small(&p, f, paper, p.layers(), paper, true);
    scale_out(&b, paper, compact)
}

pub fn layers(p: Pose, f: usize, layers: LayerSet, paper: Color, compact: bool) -> Canvas {
    let b = compose_small(&p, f, paper, layers, paper, true);
    scale_out(&b, paper, compact)
}

pub fn layer(p: Pose, f: usize, layer: Layer, compact: bool) -> Canvas {
    let b = compose_small(&p, f, 0xffffff, LayerSet::single(layer), TRANSPARENT, false);
    scale_out(&b, TRANSPARENT, compact)
}

pub fn layer_canvas(p: Pose, f: usize, layer: Layer) -> Canvas {
    compose_small(&p, f, 0xffffff, LayerSet::single(layer), TRANSPARENT, false)
}
