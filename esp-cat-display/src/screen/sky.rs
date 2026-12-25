use super::rgb565;
use crate::state::{Room, Weather};

const BIRD: [u8; 7] = [1, 1, 2, 4, 2, 1, 1];
const STAR: [u8; 3] = [2, 7, 2];

pub(super) fn paint(room: Room, date: &[u8; 10], x: usize, line: &mut [u16]) {
    if room.warning != 0
        || !matches!(room.weather, Weather::Clear | Weather::PartlyCloudy)
        || !(9..60).contains(&x)
    {
        return;
    }
    let night = room.phase == 4;
    let tile: &[u8] = if night { &STAR } else { &BIRD };
    let seed = usize::from(date[0]) * 31
        + usize::from(date[1]) * 17
        + usize::from(date[4]) * 13
        + usize::from(date[9]);
    let color = if night {
        rgb565(0xffedb5)
    } else {
        rgb565(0x364060)
    };
    let start = 9 + seed % 14;
    let altitude = 16 + (seed / 7) % 8;
    for (offset, dy) in [(0, 0), (11, 5), (21, 1)] {
        let Some(&bits) = tile.get(x.wrapping_sub(start + offset)) else {
            continue;
        };
        for row in 0..3 {
            if bits & (1 << row) != 0 {
                line[139 - altitude - dy - row] = color;
            }
        }
    }
}

#[test]
fn daily_tiles_respect_forecasts() {
    let scene = |date, weather, phase, warning| {
        let room = Room {
            theme: crate::state::Theme::City,
            weather,
            phase,
            warning,
            pollen: 0,
        };
        (0..126)
            .map(|x| {
                let mut line = [0; 140];
                paint(room, date, x, &mut line);
                line
            })
            .collect::<std::vec::Vec<_>>()
    };
    let date = b"23.12.2026";
    let birds = scene(date, Weather::Clear, 1, 0);
    assert_eq!(birds, scene(date, Weather::Clear, 1, 0));
    assert_ne!(birds, scene(b"24.12.2026", Weather::Clear, 1, 0));
    assert_ne!(birds, scene(date, Weather::Clear, 4, 0));
    for (weather, warning) in [(Weather::Rain, 0), (Weather::Clear, 2), (Weather::Snow, 0)] {
        assert!(
            scene(date, weather, 1, warning)
                .iter()
                .all(|c| *c == [0; 140])
        );
    }
}
