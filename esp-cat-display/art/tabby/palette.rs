use crate::Color;
use crate::pet::art::{Fur, Outline};

pub(super) fn outline_color(o: Outline) -> Color {
    match o {
        Outline::Normal => 0x35202a,
        Outline::Bold => 0x120a10,
        Outline::Soft => 0x6b5560,
    }
}

pub(super) fn fur_color(fur: Fur, ch: u8) -> Option<Color> {
    let (plus, r, o, g, y, w, t) = match fur {
        Fur::Orange => (
            0x9c4022, 0xd95d1d, 0xff8d29, 0xffb74f, 0xffdb94, 0xfff1d6, 0xeaa36c,
        ),
        Fur::Gray => (
            0x4b5057, 0x6e757d, 0x929aa2, 0xb3bac1, 0xd6dbe0, 0xf4f6f8, 0x7d858d,
        ),
        Fur::Black => (
            0x15171a, 0x23272d, 0x343a42, 0x4a525c, 0x6d7681, 0xcfd5db, 0x4f5761,
        ),
        Fur::Cream => (
            0xb39268, 0xd2b384, 0xead0a4, 0xf5e2c0, 0xfff2da, 0xfffcf5, 0xdcc39a,
        ),
    };
    Some(match ch {
        b'+' => plus,
        b'r' => r,
        b'o' => o,
        b'g' => g,
        b'y' => y,
        b'w' => w,
        b't' => t,
        _ => return None,
    })
}
