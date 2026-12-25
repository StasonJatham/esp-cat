use super::*;
use crate::state::visitor::Format;

pub const DOOR_WIDTH: usize = 240;
pub const DOOR_HEIGHT: usize = 216;
const PLANE: usize = DOOR_WIDTH * DOOR_HEIGHT;
pub type DoorFrame = [u8; PLANE + PLANE / 8];

const LEFT: usize = FRAME_COLUMNS - 12 - DOOR_WIDTH;
const RIGHT: usize = LEFT + DOOR_WIDTH;
const TOP: usize = SLOT_RECTS[4].y + (SLOT_RECTS[4].h - DOOR_HEIGHT) / 2;

fn pixel(luma: u8, chroma: [i32; 3]) -> u16 {
    let c = 298 * (i32::from(luma) - 16) + 128;
    let [red, green, blue] = chroma.map(|offset| ((c + offset) >> 8).clamp(0, 255) as u16);
    ((red >> 3) << 11 | (green >> 2) << 5 | (blue >> 3)).to_be()
}

impl ViewState {
    pub fn visitor<'a>(&mut self, frame: Option<&'a [u8]>) -> Option<&'a [u8]> {
        let frame = frame?;
        if !self.watch_door() {
            return None;
        }
        self.widgets.slots[4] = DEFAULT_WIDGET_PROFILE.slots[4];
        Some(frame)
    }

    pub fn watch_door(&mut self) -> bool {
        if self.data.active || !self.data.online || self.frame.id == Id::Meeting {
            return false;
        }
        if self.frame.id != Id::Doorbell {
            self.frame = Frame {
                id: Id::Visitor,
                index: self.frame.index % Id::Visitor.spec().frames,
            };
        }
        self.data.accessories = [0; 3];
        self.widgets.slots[3] = DEFAULT_WIDGET_PROFILE.slots[3];
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VideoLayout {
    Classic,
    Room,
    Office,
    Retreat,
    Sign,
}

impl ViewState {
    pub fn video_layout(&self) -> VideoLayout {
        match self.displayed_room().map(|r| r.theme) {
            Some(crate::state::Theme::Retreat) => VideoLayout::Retreat,
            Some(crate::state::Theme::Office) => VideoLayout::Office,
            Some(crate::state::Theme::Sign) => VideoLayout::Sign,
            Some(_) => VideoLayout::Room,
            None => VideoLayout::Classic,
        }
    }
}

impl VideoLayout {
    const WIDTH: usize = 216;
    const HEIGHT: usize = DOOR_HEIGHT * Self::WIDTH / DOOR_WIDTH;
    const BOTTOM: usize = FRAME_HEIGHT - (218 + Self::HEIGHT) / 2;
    fn span(self) -> core::ops::Range<usize> {
        match self {
            Self::Room | Self::Sign => 0..Self::WIDTH,
            Self::Retreat => 0..180,
            Self::Office => 258..474,
            Self::Classic => LEFT..RIGHT,
        }
    }

    pub fn column(
        self,
        frame: &[u8],
        format: Format,
        x: usize,
        output: &mut [u16],
        cache: &mut [usize; 12],
    ) {
        if self == Self::Classic {
            return video_column(frame, format, x, output, cache);
        }
        if !self.span().contains(&x) || frame.len() < format.bytes() {
            return;
        }
        let mut line = [room::PANEL; FRAME_HEIGHT];
        let width = self.span().len();
        let height = width * DOOR_HEIGHT / DOOR_WIDTH;
        let bottom = if self == Self::Retreat {
            111
        } else if self == Self::Room {
            Self::BOTTOM
        } else {
            Self::BOTTOM - 44
        };
        let src = LEFT + (2 * (x - self.span().start) + 1) * DOOR_WIDTH / (2 * width);
        video_column(frame, format, src, &mut line, cache);
        let src_bottom = FRAME_HEIGHT - TOP - DOOR_HEIGHT;
        for (i, p) in output[bottom..bottom + height].iter_mut().enumerate() {
            *p = line[src_bottom + ((2 * i + 1) * DOOR_HEIGHT) / (2 * height)];
        }
    }
}

impl DirtyColumns {
    pub fn dashboard(prev: &ViewState, next: &ViewState, full: bool, refresh: bool) -> Self {
        let mut dirty = Self::video_dirty(prev, next, full, refresh);
        if prev.quiet_bell != next.quiet_bell {
            for x in 0..12 {
                dirty.set(x);
            }
        }
        dirty
    }
    fn video_dirty(prev: &ViewState, next: &ViewState, full: bool, refresh: bool) -> Self {
        if (!prev.frame.id.is_visitor() && !next.frame.id.is_visitor())
            || (!refresh && prev.frame.id.is_visitor() && next.frame.id.is_visitor())
        {
            return Self::transfer(prev, next, full);
        }
        if full {
            return Self::all();
        }
        let mut dirty = Self::between_refs(prev, next);
        if prev.video_layout() != next.video_layout() {
            return Self::all();
        }
        for x in next.video_layout().span() {
            dirty.set(x);
        }
        dirty
    }
}

pub fn door_column(frame: &[u8], x: usize, output: &mut [u16], cache: &mut [usize; 12]) {
    video_column(frame, Format::Original, x, output, cache);
}

pub fn video_column(
    frame: &[u8],
    format: Format,
    x: usize,
    output: &mut [u16],
    cache: &mut [usize; 12],
) {
    if frame.len() < format.bytes() {
        return;
    }
    let (w, h) = format.dimensions();

    if !(LEFT..RIGHT).contains(&x) {
        return;
    }
    let cut = match (x - LEFT).min(RIGHT - 1 - x) {
        0 => 5,
        1 => 4,
        2 => 3,
        3..=4 => 2,
        5..=9 => 1,
        _ => 0,
    };
    let rows = match format {
        Format::Original => 4,
        Format::Compact | Format::DeltaLive => 6,
        Format::Replay | Format::DeltaReplay => 5,
    };
    let inset = (DOOR_HEIGHT - h / 4 * rows) / 2;
    let col = (x - LEFT) * w / DOOR_WIDTH;
    let plane = w * h;
    let bottom = FRAME_HEIGHT - TOP - DOOR_HEIGHT;
    let strip = &mut output[bottom..bottom + DOOR_HEIGHT];
    let corner = 2 * cut;
    if inset > corner {
        strip[corner..inset].fill(0);
        strip[DOOR_HEIGHT - inset..DOOR_HEIGHT - corner].fill(0);
    }
    for block in 0..h / 4 {
        let uv = plane + block * (w / 4) + col / 4;
        let u = i32::from(frame[uv]) - 128;
        let v = i32::from(frame[uv + plane / 16]) - 128;
        let chroma = [409 * v, -100 * u - 208 * v, 516 * u];
        let base = block * 4 * w + col;
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| pixel(frame[base + i * w], chroma));
        let end = DOOR_HEIGHT - inset - block * rows;
        let start = end - rows;
        let colors = match rows {
            4 => [d, c, b, a, 0, 0],
            5 => [d, c, b, a, a, 0],
            _ => [d, c, c, b, a, a],
        };
        let lo = start.max(corner);
        let hi = end.min(DOOR_HEIGHT - corner);
        if lo < hi {
            strip[lo..hi].copy_from_slice(&colors[lo - start..hi - start]);
        }
    }
    cache.fill(usize::MAX);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bell {
    Off,
    Still,
    Left,
    Right,
}

impl Bell {
    pub const DURATION: u64 = 30_000;

    pub fn at(remaining: u64) -> (Self, u64) {
        if remaining == 0 {
            return (Self::Off, u64::MAX);
        }
        let phase = Self::DURATION.saturating_sub(remaining) % 2400;
        let (pose, wait) = match phase {
            0..720 => {
                let pose = match (phase / 90) % 4 {
                    0 => Self::Left,
                    2 => Self::Right,
                    _ => Self::Still,
                };
                (pose, 90 - phase % 90)
            }
            _ => (Self::Still, 2400 - phase),
        };
        (pose, wait.min(remaining))
    }

    pub fn column(self, day: bool, x: usize, output: &mut [u16], cache: &mut [usize; 12]) {
        if x >= 12 {
            return;
        }
        let (rows, bit) = match self {
            Self::Off => return,
            Self::Still => (
                &[
                    96, 240, 504, 924, 924, 1020, 1020, 1020, 2046, 2046, 0, 240, 96,
                ],
                11 - x,
            ),
            Self::Left | Self::Right => (
                &[
                    0b000001100000,
                    0b000011110000,
                    0b000111111000,
                    0b001101111000,
                    0b001101111100,
                    0b011111111100,
                    0b011111111000,
                    0b111111111000,
                    0b111111111100,
                    0b000011111100,
                    0b000000001000,
                    0b000111000000,
                    0b000011000000,
                ],
                if self == Self::Left { 11 - x } else { x },
            ),
        };
        let ink = rgb565(if day { 0xa34b00 } else { 0xffcc48 });
        for (row, bits) in rows.iter().enumerate() {
            if bits & (1 << bit) != 0 {
                output[319 - (14 + row)] = ink;
            }
        }
        cache.fill(usize::MAX);
    }
}
