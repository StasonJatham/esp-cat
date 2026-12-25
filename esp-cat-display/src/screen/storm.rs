use super::room::PANEL;
use super::*;
use crate::state::Weather;

pub(super) fn shake(level: u8, tick: u8, x: usize) -> usize {
    if level == 3 && (230..478).contains(&x) {
        return match tick % 32 {
            8 | 10 => x + 2,
            9 => x - 2,
            _ => x,
        };
    }
    x
}

pub(super) fn gust(room: crate::state::Room, tick: u8, x: usize, line: &mut [u16]) {
    if (61..65).contains(&x) {
        return;
    }
    let t = usize::from(tick);
    let level = room.warning;
    let strength = usize::from(level.min(3));
    let speed = 4 + strength * 3 + usize::from(t % 32 < 10) * strength;
    let travel = t * (4 + strength * 3) + (t / 32 * 10 + (t % 32).min(10)) * strength;
    if strength >= 2 {
        let flash = matches!(t % 32, 8 | 23);
        let glow = match room.phase {
            0 => 0xd79792,
            1 => 0x9199c7,
            2 => 0x93798e,
            3 => 0xbc5746,
            _ => 0x262147,
        };
        let light = if flash { 0xe3deff } else { glow };
        for pixel in &mut line[56..121] {
            let a = u16::from_be(*pixel);
            let b = u16::from_be(rgb565(light));
            let mix = ((a & 0xf7de) >> 1) + ((b & 0xf7de) >> 1);
            *pixel = if flash {
                mix
            } else {
                ((mix & 0xf7de) >> 1) + ((a & 0xf7de) >> 1)
            }
            .to_be();
        }
        clouds(x, travel, true, room.theme.alpine(), line);
        let precipitation = if strength == 3 {
            Weather::Downpour
        } else {
            Weather::Rain
        };
        weather::paint(precipitation, tick, x, line);
        let phase = t % 32;
        let (start, age) = if phase < 18 {
            (94, phase)
        } else {
            (35, phase - 15)
        };
        if (8..=12).contains(&age) {
            for y in 27..65 {
                let left = match y {
                    18..=32 => start + 32 - y,
                    33..=45 => start + 40 - y,
                    _ => start + 47 - y,
                };
                let branch = y > 37 && y < 53 && x == left + 2 * (y - 37);
                if (left..left + if age == 8 { 4 } else { 2 }).contains(&x)
                    || (y == 33 && (start - 1..=start + 8).contains(&x))
                    || (y == 46 && (start - 5..=start + 2).contains(&x))
                    || branch
                {
                    line[139 - y] = rgb565(if age <= 9 { 0xfffce5 } else { 0xaeb5ea });
                }
            }
        }
    }
    for i in 0..strength * 4 {
        let dx = (x + travel + i * 39 + i * i * 3) % 160;
        let y = 26 + i * 23 % 50 + dx / 6;
        if dx < 9 + speed + i % 5 {
            line[139 - y] = rgb565(if i % 2 == 0 { 0xcbd6e5 } else { 0x96a2bc });
            if dx < 6 {
                line[138 - y] = rgb565(0x99a6bc);
            }
        }
        let leaf = (dx + 42 + i * 7) % 160;
        if leaf < 6 {
            let y = 26 + i * 19 % 46 + ((t + i * 7) % 16).abs_diff(8) + leaf / 2;
            line[139 - y] = rgb565(0xf6ad44);
            if (1..5).contains(&leaf) && (t + i) % 4 != 0 {
                line[138 - y] = rgb565(0xae542d);
            }
        }
    }
}

pub(super) fn bright(tick: u8) -> bool {
    tick % 10 < 6
}

pub(super) fn badge(level: u8, tick: u8, widget: &WidgetSlot, x: usize, out: &mut [u16]) {
    if !(8..208).contains(&x) {
        return;
    }
    let ink = rgb565(match level {
        1 => 0xffdc46,
        2 => 0xff942e,
        _ => 0xff434d,
    });
    let edge = if bright(tick) { ink } else { rgb565(0x813738) };
    out[60..102].fill(edge);
    if !(11..205).contains(&x) {
        return;
    }
    out[63..99].fill(PANEL);
    let d = x.abs_diff(32);
    if d <= 14 {
        for y in 0..=26 {
            if y + 2 >= d * 2 {
                let mark = d <= 1 && matches!(y,8..=16|20..=22);
                out[93 - y] = if mark { PANEL } else { ink };
            }
        }
    }
    if (48..204).contains(&x) {
        let mut text = widget.text;
        if text.as_bytes().starts_with(b"WX") {
            let width = (32 + text.as_bytes().len().saturating_sub(1) * 10).clamp(156, 190);
            if text.bytes[2] == b'T' {
                text.bytes[2] = b'C';
            }
            weather_column(
                out,
                (x - 48) * width / 156 + (190 - width) / 2,
                false,
                text.as_bytes(),
                SlotRect {
                    x: 0,
                    y: 221,
                    w: 190,
                    h: 36,
                },
                PANEL,
            );
        }
    }
}

pub(super) fn pose(level: u8, tick: u8, frame: Frame) -> Frame {
    match level {
        1 => Frame {
            id: Id::Work,
            index: if tick % 20 == 14 { 1 } else { 0 },
        },
        2 | 3 => Frame {
            id: Id::Fright,
            index: match tick % 32 {
                9 | 24 => 2,
                8 | 23 => 1,
                10..=11 => 3,
                _ => 0,
            },
        },
        _ => frame,
    }
}

pub(super) fn drop(level: u8, tick: u8) -> usize {
    match level {
        2 => match tick % 32 {
            8 => 0,
            9..=11 => 16,
            _ => 8,
        },
        3 => [
            12, 12, 8, 4, 0, 0, 0, 4, 20, 44, 68, 84, 92, 96, 96, 96, 96, 96, 96, 96, 88, 80, 68,
            60, 56, 56, 60, 52, 40, 28, 20, 16,
        ][usize::from(tick % 32)],
        _ => 0,
    }
}

pub(super) fn laptop(x: usize, out: &mut [u16]) {
    let col = x.abs_diff(338) / 4;
    if col <= 18 {
        out[48..60].fill(rgb565(0x2d1f2c));
        if col <= 17 {
            out[52..56].fill(rgb565(0xc8d3dd));
        }
    }
    if col <= 15 {
        out[60..124].fill(rgb565(0x2d1f2c));
        if col <= 14 {
            out[64..120].fill(rgb565(0x75818f));
            out[116..120].fill(rgb565(0xb6c4ce));
            for (i, w) in [1, 2, 3, 3, 1].into_iter().enumerate() {
                if col <= w {
                    out[80 + i * 4..84 + i * 4].fill(rgb565(0xffedc2));
                }
            }
        }
    }
}

fn sag(x: usize, swing: i32) -> usize {
    let height = (x * (63 - x) + 50) / 100;
    4 + (height as i32 + height as i32 * swing / 10) as usize
}

pub(super) fn draft(frame: Frame) -> i32 {
    if frame.id != Id::Door {
        return 0;
    }
    match frame.index {
        8..=11 | 17..=19 => -1,
        12..=16 => -2,
        21..=25 => 1,
        28..=30 => -1,
        _ => 0,
    }
}

pub(super) fn lights(room: crate::state::Room, tick: u8, x: usize, line: &mut [u16], draft: i32) {
    let t = usize::from(tick);
    let wave = [
        0, 0, 0, 0, -1, -2, -3, -3, -2, 0, 1, 2, 1, 0, -1, 0, 0, 0, 0, 0, 0, -1, -2, -2, -1, 0, 1,
        0, 0, 0, 0, 0,
    ];
    let sway = draft + wave[(t + x / 63 * 30) % 32] * i32::from(room.warning) / 3;
    let u = x % 63;
    let wire = sag(u, sway);
    line[139 - wire] = rgb565(0x0d152c);
    let anchor = u / 10 * 10 + 5;
    if anchor > 60 {
        return;
    }
    let y = sag(anchor, sway);
    let dx = u as i32 - anchor as i32;
    if dx == 0 || dx == sway / 2 {
        line[138 - y] = rgb565(0x151932);
    }
    let distance = (dx - sway / 2).unsigned_abs();
    if distance > 2 {
        return;
    }
    let lit = room.phase >= 3 || room.warning >= 2;
    let flicker =
        room.warning == 3 && matches!(t % 32, 7 | 9 | 16) && !(x / 63 + anchor).is_multiple_of(3);
    for row in 2..=6 {
        if distance == 2 && (row == 2 || row == 6) {
            continue;
        }
        let color = if flicker {
            0x714539
        } else if !lit {
            0xffe6a3
        } else if row == 4 && distance == 0 {
            0xfffefa
        } else if distance < 2 && (3..=5).contains(&row) {
            0xffed97
        } else {
            0xed9355
        };
        line[139 - y - row] = rgb565(color);
    }
}

#[test]
fn lamps_stay_above_the_storm() {
    let mut heights = std::collections::BTreeSet::new();
    for warning in 1..=3 {
        let scene = crate::state::Room {
            theme: crate::state::Theme::City,
            pollen: 0,
            phase: 4,
            weather: Weather::Thunderstorm,
            warning,
        };
        for tick in 0..32 {
            for x in 0..126 {
                let mut line = [0; 140];
                lights(scene, tick, x, &mut line, 0);
                assert!(line[..117].iter().all(|&p| p == 0));
                if x == 35 {
                    heights.insert(line);
                }
                line.fill(0);
                weather::paint(Weather::Thunderstorm, tick, x, &mut line);
                assert!(line[116..].iter().all(|&p| p == 0));
                gust(scene, tick, x, &mut line);
                assert!(line[116..].iter().all(|&p| p != rgb565(0xfffce5)));
            }
        }
    }
    assert!(heights.len() > 3);
}

pub(super) fn clouds(x: usize, travel: usize, storm: bool, mountains: bool, line: &mut [u16]) {
    if (61..65).contains(&x) {
        return;
    }
    let shades = if storm {
        [0x544d70, 0x92768a, 0x292840, 0x484465]
    } else {
        [0x969fb6, 0xc0c7d7, 0x526388, 0x7183a3]
    };
    for (offset, shift, period, base) in [(0, travel / 2, 87, 38), (2, travel, 67, 30)] {
        let dx = (x + shift) % period;
        let lift = match dx {
            0..=4 => 2,
            5..=11 => 5,
            12..=16 => 8,
            17..=29 => 11,
            30..=35 => 8,
            36..=42 => 6,
            43..=49 => 3,
            50..=53 => 2,
            _ => continue,
        };
        let bottom = base + usize::from((14..32).contains(&dx)) * 2;
        for y in base - lift..=bottom {
            if !mountains
                && ((12..=14).contains(&x) && y >= 21 || (109..=115).contains(&x) && y >= 35)
            {
                continue;
            }
            line[139 - y] = rgb565(shades[offset + usize::from(y + 1 >= bottom)]);
        }
    }
}

#[test]
fn cloud_shapes_travel_across_the_sky() {
    for storm in [false, true] {
        let mut previous = [0; 126];
        for t in 0..32 {
            let mut current = [0; 126];
            for (x, color) in current.iter_mut().enumerate() {
                let mut line = [0; 140];
                clouds(x, t * if storm { 13 } else { 6 }, storm, false, &mut line);
                *color = line[139 - 28];
            }
            assert!(
                current
                    .iter()
                    .zip(previous)
                    .filter(|(a, b)| **a != *b)
                    .count()
                    > 8
            );
            previous = current;
        }
    }
}
