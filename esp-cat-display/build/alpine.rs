use super::{Canvas, GLASS_LEFT, GLASS_WIDTH, block};

pub(super) fn paint(c: &mut Canvas, phase: usize, weather: u8) {
    let (rock, shadow, snow, ice, forest, pine) = match phase {
        0 => (0xad7182, 0x64597e, 0xffefd6, 0xc3b3cf, 0x435674, 0x253851),
        3 => (0xaf5b6b, 0x544574, 0xffba93, 0xaa81a5, 0x3a355f, 0x202442),
        4 => (0x4b6498, 0x293d70, 0xb5d5fc, 0x728cc5, 0x20335a, 0x111f3d),
        _ => (0x8293ac, 0x4a6584, 0xfffaf0, 0xbcd9ee, 0x38716e, 0x19434c),
    };
    for (peak, top, width) in [(174usize, 42, 48), (224, 41, 41), (140, 30, 51)] {
        for x in GLASS_LEFT..GLASS_LEFT + GLASS_WIDTH {
            let dist = x.abs_diff(peak);
            if dist >= width {
                continue;
            }
            let y = top + dist * 5 / 4 + (dist * 7 / 4) % 3;
            let cap = (12 + x * 7 % 6).saturating_sub(dist / 2);
            let lit = (x <= peak) != (phase == 3);
            block(c, x, y, 1, 112 - y, if lit { rock } else { shadow });
            if cap > 0 {
                block(c, x, y, 1, cap, if lit { snow } else { ice });
            }
            if dist % 7 < 2 {
                block(
                    c,
                    x,
                    y + cap,
                    1,
                    (4 + dist % 6).min(112 - y - cap),
                    if lit { shadow } else { rock },
                );
            }
        }
    }
    for x in GLASS_LEFT..GLASS_LEFT + GLASS_WIDTH {
        let y = 76 + (x - GLASS_LEFT).min(239 - x) / 3;
        block(c, x, y, 1, 118 - y, forest);
    }
    for i in 0..19 {
        let x = 117usize + i * 6;
        let y = 66 + i * 13 % 15;
        for tier in 0..7 {
            let w = tier + 1;
            let left = x.saturating_sub(w).max(GLASS_LEFT);
            block(c, left, y + tier * 4, (x + w + 1).min(240) - left, 5, pine);
            if weather == b'N' {
                block(c, left, y + tier * 4, w + 1, 1, ice);
            }
        }
        block(c, x - 1, y + 27, 3, 4, pine);
        block(c, x - 3, y + 30, 7, 118 - y - 30, pine);
    }
}
