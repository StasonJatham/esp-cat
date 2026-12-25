use super::{DirtyColumns, rgb565};
use crate::state::Weather;

pub(super) fn base(code: Weather) -> usize {
    match code {
        Weather::Clear => 0,
        Weather::PartlyCloudy => 1,
        Weather::Cloudy
        | Weather::Sleet
        | Weather::Hail
        | Weather::OvercastWind
        | Weather::Exceptional => 2,
        Weather::Rain | Weather::Downpour | Weather::Thunderstorm | Weather::DryLightning => 3,
        Weather::Snow => 4,
        Weather::Fog => 5,
        Weather::Wind => 6,
        Weather::Unknown => 7,
    }
}

fn lane(code: Weather, x: usize) -> bool {
    match code {
        Weather::Exceptional => false,
        Weather::DryLightning => (88..=111).contains(&x),
        Weather::Wind | Weather::OvercastWind | Weather::Fog | Weather::Downpour => true,
        Weather::Thunderstorm if (88..=111).contains(&x) => true,
        _ => x % 9 < 3,
    }
}

pub(super) fn invalidate(code: Weather, dirty: &mut DirtyColumns) {
    for x in 0..126 {
        if lane(code, x) {
            dirty.set(228 + x * 2);
            dirty.set(229 + x * 2);
        }
    }
}

pub(super) fn paint(code: Weather, tick: u8, x: usize, line: &mut [u16]) {
    if (61..65).contains(&x) || !lane(code, x) {
        return;
    }
    let t = usize::from(tick);
    let mut draw = |y: usize, color: u32| {
        if (24..114).contains(&y) && !(57..61).contains(&y) {
            line[line.len() - 1 - y] = rgb565(color);
        }
    };
    if matches!(code, Weather::Thunderstorm | Weather::DryLightning)
        && (88..=111).contains(&x)
        && t % 24 < 5
    {
        for y in 25..52 {
            let left = if y < 38 {
                105 - (y - 25)
            } else {
                101 - (y - 38)
            };
            if (left..left + 3).contains(&x) || y == 38 && (93..102).contains(&x) {
                draw(y, if t % 24 < 2 { 0xfff9cd } else { 0xc5caff });
            }
        }
    }
    if matches!(code, Weather::Wind | Weather::OvercastWind | Weather::Fog) {
        let fog = code == Weather::Fog;
        for i in 0..5 {
            let dx = (x + 160 - (t * if fog { 1 } else { 5 } + i * 37) % 160) % 160;
            if dx < if fog { 48 } else { 19 } {
                let y = 25 + i * 12 + usize::from(dx > 14);
                draw(y, if fog { 0xb3c2d0 } else { 0xd7f0fb });
                if fog {
                    draw(y + 1, 0xb3c2d0);
                }
            }
        }
        return;
    }
    if !matches!(
        code,
        Weather::Rain
            | Weather::Thunderstorm
            | Weather::Downpour
            | Weather::Hail
            | Weather::Snow
            | Weather::Sleet
    ) {
        return;
    }
    let width = if code == Weather::Downpour { 3 } else { 9 };
    let dx = x % width;
    if dx >= 3 {
        return;
    }
    let lane = x / width;
    for i in 0..3 {
        let seed = lane * 37 + i * 31 + lane * i * 7;
        let snow = code == Weather::Snow || code == Weather::Sleet && (lane + i).is_multiple_of(2);
        let speed = if snow {
            2
        } else if code == Weather::Downpour {
            10
        } else {
            6
        };
        let y = 19 + (seed + t * speed) % 96;
        if snow {
            draw(y, 0xf5fbff);
            if dx == 1 {
                draw(y - 1, 0xf5fbff);
                draw(y + 1, 0xf5fbff);
            }
        } else if code == Weather::Hail {
            draw(y, 0xfafcff);
            draw(y + 1, 0xb5e7ff);
            if dx == 1 {
                draw(y + 2, 0x679ccc);
            }
        } else {
            let y = y + (2 - dx) * 2;
            draw(y, 0x7daacb);
            draw(y + 1, 0xb4d7ed);
            if code == Weather::Downpour {
                draw(y + 2, 0x9ac4df);
            }
        }
    }
}
