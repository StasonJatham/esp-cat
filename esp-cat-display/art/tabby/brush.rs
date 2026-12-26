#[path = "profile.rs"]
mod profile;
#[path = "stance.rs"]
mod stance;
#[path = "torso.rs"]
mod torso;
pub(super) const PAW: &[&str] = &[
    "..####..", ".#wwww#.", "#wwwwww#", "#wtwwtw#", ".#tyyt#.", "..####..",
];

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
            _ => return None,
        })
    }
}

fn paint_custom(painter: &mut Painter, pose: &Pose, f: usize) {
    let paint = pose.paint;
    let mut stamp = |x: i32, y: i32, side: i32, rows: &[&str]| painter.stamp(x, y, side, rows);
    paint(&mut stamp, f);
}

fn paint_layer(painter: &mut Painter, pose: &Pose, f: usize, layer: Layer) {
    if pose.posture != Posture::Sit && stance::draw(painter, pose, layer) {
        return;
    }
    let work = pose.prop == Prop::Laptop;
    let meal = matches!(pose.prop, Prop::Bowl | Prop::Meal(..));
    let sleep = pose.curl.is_some();
    let motion = if sleep { bend(f) } else { pose.stretch };
    match layer {
        Layer::Tail => {
            if !sleep {
                tail::draw(painter, pose);
            }
        }
        Layer::Body => body::draw(painter, pose, sleep, motion),
        Layer::Arms => arms::draw(painter, pose),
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
            if pose.swat != 0 && pose.prop != Prop::Laptop {
                arms::bat(painter, pose.swat);
            }
        }
        Layer::Bubble => {}
    }
}
