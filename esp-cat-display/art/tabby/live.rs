use crate::pet::art::*;
use crate::screen::rgb565;
type Color = u32;
#[path = "arms.rs"]
mod arms;
#[path = "body.rs"]
mod body;
#[path = "effects.rs"]
mod effects;
#[path = "eyes.rs"]
mod eyes;
#[path = "face.rs"]
mod face;
#[path = "glasses.rs"]
mod glasses;
#[path = "hats.rs"]
mod hats;
#[path = "head.rs"]
mod head;
#[path = "item.rs"]
mod item;
#[path = "mouth.rs"]
mod mouth;
#[path = "neck.rs"]
mod neck;
#[path = "palette.rs"]
mod palette;
#[path = "props.rs"]
mod props;
#[path = "tail.rs"]
mod tail;

use palette::{fur_color, outline_color};
include!("brush.rs");
include!("rays.rs");

mod gust {
    use super::Painter;
    pub(super) fn scarf(p: &mut Painter, f: usize) {
        p.stamp(
            9,
            26 + (f % 2) as i32,
            1,
            &["#bbbbbbbbbb#", "#aaaaaaaaaa#", "############"],
        );
    }
    pub(super) fn wind(p: &mut Painter, f: usize) {
        p.stamp(38, 9 + (f % 5) as i32, 1, &["...bbbb", "bbbbbb"]);
    }
}

pub struct Painter {
    pixels: [[[u8; 40]; 48]; 2],
    front: usize,
    palette: [u16; 128],
    mask: [u64; 40],
    obstacle: bool,
    look: CatLook,
    paper: Color,
}

impl Painter {
    pub const EMPTY: Self = Self {
        pixels: [[[0; 40]; 48]; 2],
        front: 0,
        palette: [0; 128],
        mask: [0; 40],
        obstacle: false,
        look: CatLook::DEFAULT,
        paper: 0,
    };
    #[inline(never)]
    fn stamp(&mut self, x: i32, y: i32, side: i32, rows: &[&str]) {
        for (dy, row) in rows.iter().enumerate() {
            let v = (y + dy as i32) as usize;
            if v >= 40 {
                continue;
            }
            for (dx, ch) in row.bytes().enumerate() {
                let u = (x + side * dx as i32) as usize;
                if u >= 48 {
                    continue;
                }
                if ch != b'.' && ch.is_ascii() {
                    self.pixels[self.front][u][v] = ch;
                    if self.obstacle {
                        self.mask[v] |= 1 << u;
                    }
                }
            }
        }
    }

    pub fn column(&self, x: usize) -> &[u8; 40] {
        &self.pixels[self.front][x]
    }
    pub fn pixel(&self, ch: u8) -> u16 {
        self.palette[usize::from(ch)]
    }

    pub fn draw(&mut self, pose: &Pose, f: usize, day: bool) -> u64 {
        self.draw_with(pose, f, day, None)
    }
    pub(crate) fn draw_with(
        &mut self,
        pose: &Pose,
        f: usize,
        day: bool,
        target: Option<(i32, i32, &[&str])>,
    ) -> u64 {
        self.look = pose.look;
        self.paper = if day { 0xffffff } else { 0 };
        self.front ^= 1;
        self.pixels[self.front].fill([0; 40]);
        let mut changed = 0;
        for i in 0..128 {
            let color = rgb565(self.color(i as u8).unwrap_or(self.paper));
            if self.palette[i] != color {
                changed = u64::MAX;
                self.palette[i] = color;
            }
        }
        self.mask.fill(0);
        let layers = pose.layers();
        if pose.prop == Prop::Door {
            self.obstacle = false;
            props::doorway(self);
        }
        for layer in Layer::ORDER {
            if layers.contains(layer) {
                self.obstacle = !matches!(layer, Layer::Head | Layer::Body | Layer::Face);
                paint_layer(self, pose, f, layer);
            }
        }
        if let Some((x, y, rows)) = target {
            self.obstacle = true;
            self.stamp(x, y, 1, rows);
        }
        if pose.whiskers {
            let mask = self.mask;
            draw_rays(self, pose, f, |x, y| mask[y] & (1 << x) != 0);
        }
        for x in 0..48 {
            if self.pixels[0][x] != self.pixels[1][x] {
                changed |= 1 << x;
            }
        }
        changed
    }
}
