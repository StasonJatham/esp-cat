use super::*;

pub(super) fn header(day: bool, label: &[u8; 19], x: usize) -> Column {
    let title: &[u8] = if label[0] == 0 {
        b"AKTIE"
    } else {
        &label[..label.iter().position(|&b| b == 0).unwrap_or(label.len())]
    };
    let width = (214 / title.len()).min(16);
    let offset = x.wrapping_sub(120 - title.len() * width / 2);
    if offset >= title.len() * width {
        return QUOTE_TOP.column(day, 0, x);
    }
    let i = offset / width;
    let glyph = match title[i] {
        c @ b'A'..=b'Z' => usize::from(c - b'A'),
        c @ b'0'..=b'9' => 26 + usize::from(c - b'0'),
        b'.' => 36,
        b'-' => 37,
        b'&' => 38,
        b'~' => 40,
        b'!' => 41,
        _ => 39,
    };
    let atlas = if title[..i].contains(&b'~') {
        QUOTE_TICKER
    } else {
        QUOTE_NAME
    };
    atlas.column(day, glyph, offset % width * 16 / width)
}
