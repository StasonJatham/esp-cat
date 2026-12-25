use super::*;

pub(super) fn drift(x: usize, tick: u8, level: u8, line: &mut [u16]) {
    if (61..65).contains(&x) {
        return;
    }
    let t = usize::from(tick);
    for seed in 0..usize::from(level.min(3)) * 6 {
        let dx = (x + seed * 37 + t * (1 + seed % 3)) % 128;
        if dx > 2 {
            continue;
        }
        let y = 28 + seed * 23 % 46 + ((t + seed * 7) % 16).abs_diff(8) / 2;
        let center = 139 - y;
        if dx == 1 {
            line[center] = rgb565(0xfffbab);
            if seed % 3 == 0 {
                line[center - 1] = rgb565(0xd79c3c);
                line[center + 1] = rgb565(0xffdf61);
            }
        } else if seed % 3 == 0 || dx == 0 {
            line[center] = rgb565(0xffcf48);
        }
    }
}

pub(super) fn pose(level: u8, tick: u8, frame: Frame) -> Frame {
    if level < 2 || !frame.id.allows_idle() {
        return frame;
    }
    let stage = if level == 3 && tick >= 137 {
        tick - 137
    } else {
        tick
    };
    let index = match stage {
        0..=3 => 0,
        4..=6 => 1,
        7..=8 => 2,
        9 => 3,
        10..=11 => 4,
        12..=13 | 16..=17 => 5,
        14..=15 | 18..=19 => 6,
        20..=22 => 7,
        _ => return frame,
    };
    Frame {
        id: Id::HayFever,
        index,
    }
}

#[test]
fn hay_fever_is_brief_and_never_replaces_a_meeting() {
    for tick in 0..=u8::MAX {
        for id in [
            Id::Guard,
            Id::Meeting,
            Id::Sleep,
            Id::Doorbell,
            Id::Visitor,
            Id::Disconnected,
        ] {
            assert_eq!(pose(3, tick, id.rest()), id.rest());
        }
    }
    for (level, expected) in [(0, 0), (1, 0), (2, 23), (3, 46)] {
        let count = (0..=u8::MAX)
            .filter(|&t| pose(level, t, Id::Work.rest()).id == Id::HayFever)
            .count();
        assert_eq!(count, expected);
    }
}
