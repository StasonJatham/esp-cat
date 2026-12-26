use super::{Actor, Depth, Object, SlotRect};
use crate::screen::rgb565;

const SHELL: [&[u8; 20]; 8] = [
    b".....vvvvvvvvvv.....",
    b"..vvvVVVKKKKVVVvvv..",
    b".vVvvVNNKbbKNNVVVVv.",
    b"vVVVVVVVVVVVVVVVVVVv",
    b"NvvvvvvvvvvvvvvvvvvN",
    b"NNNNNNKKKaaKKKNNNNNN",
    b".KKKKKKKKKKKKKKKKKK.",
    b"...VVVVVVVVVVVVVV...",
];
const BRUSH: [[u8; 3]; 3] = [[9, 6, 9], [4, 7, 4], [2, 14, 1]];
pub(super) const WIDTH: usize = 72;

pub(super) fn sample(rect: SlotRect, tick: u64) -> Actor {
    let lap = tick / 128;
    let phase = (tick % 128) as u8;
    let selected = ((lap / 2) as u32).wrapping_mul(0x9e37_79b9).rotate_left(13) & 1;
    let swat = if lap % 2 == u64::from(selected) && (44..=55).contains(&phase) {
        phase - 43
    } else {
        0
    };
    let floor = rect.y_end().min(280).saturating_sub(24);
    let reach = (rect.x + rect.w * 51 / 100).min(480 - WIDTH);
    let left = rect.x.saturating_sub(48).min(reach);
    let right = (rect.x_end() + 8).min(480 - WIDTH);
    let far = if lap % 3 == 1 { left / 2 } else { 0 };
    let (x, mut y, depth) = match phase {
        0..=43 => (
            far + (reach - far) * usize::from(phase) / 44,
            floor,
            Depth::Foreground,
        ),
        44..=55 => (
            reach + (right - reach) * usize::from(phase - 44) / 12,
            floor,
            Depth::Foreground,
        ),
        56..=63 => (
            right,
            floor.saturating_sub(usize::from(phase - 56) * 4),
            Depth::Foreground,
        ),
        64..=95 => (
            right - (right - left) * usize::from(phase - 64) / 32,
            floor.saturating_sub(32),
            Depth::Behind,
        ),
        96..=103 => (
            left,
            floor.saturating_sub(usize::from(104 - phase) * 4),
            Depth::Behind,
        ),
        _ => {
            let end = if lap.is_multiple_of(3) { left / 2 } else { 0 };
            (
                left - (left - end) * usize::from(phase - 104) / 24,
                floor,
                Depth::Foreground,
            )
        }
    };
    if (41..=55).contains(&phase) {
        y = y.saturating_sub(usize::from(7 - phase.abs_diff(48)) * 2);
    }
    Actor {
        object: Object::Vacuum,
        x: x as u16,
        y: y as u16,
        phase,
        depth,
        swat,
    }
}

pub(super) fn column(actor: Actor, x: usize, out: &mut [u16]) {
    let u = x.wrapping_sub(usize::from(actor.x)) / 3;
    if u >= 24 {
        return;
    }
    let top = usize::from(actor.y);
    for (row, pixels) in SHELL.iter().enumerate() {
        let mut ch = pixels.get(u.wrapping_sub(2)).copied().unwrap_or(b'.');
        if ch == b'.'
            && row >= 5
            && !(4..20).contains(&u)
            && BRUSH[usize::from(actor.phase % 3)][row - 5] & (1 << (u % 4)) != 0
        {
            ch = b'v';
        }
        let color = match ch {
            b'v' => 0x87969f,
            b'V' => 0x394147,
            b'N' => 0x202633,
            b'K' => 0x0c0e14,
            b'b' => 0x9ae3ff,
            b'a' => 0x3eaeff,
            _ => continue,
        };
        let end = 320 - top - row * 3;
        out[end - 3..end].fill(rgb565(color));
    }
}
