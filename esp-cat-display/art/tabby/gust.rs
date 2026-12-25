use super::{Painter, TRANSPARENT};
use core::f64::consts::PI;

fn phase(frame: usize) -> f64 {
    frame.saturating_sub(3) as f64 / 36.0
}

fn ease(t: f64) -> f64 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn strength(t: f64) -> f64 {
    let u = (t - 0.09) * 1.12;
    ease(u * 4.0) * ease((1.0 - u) * 3.5)
}

pub(super) fn scarf(p: &mut Painter, frame: usize) {
    let t = phase(frame);
    let gust = strength(t);
    for outline in [true, false] {
        for j in 0..=18 {
            let a = f64::from(j) / 18.0;
            let x = 23.0 - a * (1.0 + 18.0 * gust);
            let y = 25.0
                + a * (5.5 - 2.0 * gust)
                + gust * (2.5 * (a * PI).sin() + a * 2.7 * (a * 6.0 - t * 14.0).sin());
            let (x, y) = (x.round() as i32, y.round() as i32);
            if outline {
                p.stamp(
                    x - 2,
                    y - 2,
                    1,
                    &[".###.", "#####", "#####", "#####", ".###."],
                );
            } else {
                let stripe = if (j * 5 / 18) % 2 == 0 { "aaa" } else { "bbb" };
                p.stamp(x - 1, y - 1, 1, &[stripe, stripe, "ccc"]);
            }
        }
    }
}

fn tint(pixel: &mut u32, color: u32, opacity: f64) {
    if *pixel == TRANSPARENT {
        if opacity >= 0.5 {
            *pixel = color;
        }
        return;
    }
    let mut rgb = 0;
    for shift in [0u32, 8, 16] {
        let from = f64::from((*pixel >> shift) & 255);
        let to = f64::from((color >> shift) & 255);
        rgb |= ((from + (to - from) * opacity).round() as u32) << shift;
    }
    *pixel = rgb;
}

fn wisp(p: &mut Painter, t: f64, y: f64, length: f64, offset: f64, power: f64) {
    if !(0.0..1.0).contains(&t) {
        return;
    }
    let head = 37.0 - (39.0 + length) * (0.35 * t + 0.65 * ease(t));
    for x in 0..40 {
        let a = (x as f64 - head) / length;
        if !(0.0..1.0).contains(&a) {
            continue;
        }
        let alpha = (PI * a).sin().sqrt() * power * ease((40 - x) as f64 / 6.0);
        let row =
            y + 2.2 * (x as f64 * 0.17 + t * 4.8 + offset).sin() + 1.3 * (t * 6.0 + offset).sin();
        let i = (row.round() as usize + p.b.h - 40) * p.b.w + x;
        let opacity = |value: f64| {
            if p.paper == TRANSPARENT {
                (value * 4.0).round() / 4.0
            } else {
                value
            }
        };
        tint(&mut p.b.p[i + p.b.w], 0x469dd8, opacity(alpha * 0.69));
        tint(&mut p.b.p[i], 0xe2fbff, opacity(alpha));
    }
}

pub(super) fn wind(p: &mut Painter, frame: usize) {
    let t = phase(frame);
    let gust = strength(t);
    if gust > 0.32 {
        let y = if gust > 0.9 && (frame - 3) % 8 < 4 {
            9
        } else {
            10
        };
        p.stamp(28, y, 1, &["o##", "orr#", "rr#"]);
    }
    wisp(p, t * 1.45, 22.0, 14.0, 0.5, 0.78);
    wisp(p, (t - 0.19) * 1.35, 30.0, 19.0, 0.0, 0.94);
}
