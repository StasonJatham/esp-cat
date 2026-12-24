use super::*;
use crate::state::visitor::Format;

pub const DOOR_WIDTH: usize = 240;
pub const DOOR_HEIGHT: usize = 216;
const PLANE: usize = DOOR_WIDTH * DOOR_HEIGHT;
pub type DoorFrame = [u8; PLANE + PLANE / 8];

const LEFT: usize = FRAME_COLUMNS - 12 - DOOR_WIDTH;
const RIGHT: usize = LEFT + DOOR_WIDTH;
const TOP: usize = SLOT_RECTS[4].y + (SLOT_RECTS[4].h - DOOR_HEIGHT) / 2;

fn pixel(frame: &[u8], x: usize, y: usize, width: usize, height: usize) -> u16 {
    let plane = width * height;
    let c = 298 * (i32::from(frame[y * width + x]) - 16);
    let uv = plane + (y / 4) * (width / 4) + x / 4;
    let u = i32::from(frame[uv]) - 128;
    let v = i32::from(frame[uv + plane / 16]) - 128;
    let channel = |value: i32| ((value + 128) >> 8).clamp(0, 255) as u16;
    let red = channel(c + 409 * v);
    let green = channel(c - 100 * u - 208 * v);
    let blue = channel(c + 516 * u);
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
        self.frame = Frame {
            id: Id::Visitor,
            index: self.frame.index % Id::Visitor.spec().frames,
        };
        self.data.accessories = [0; 3];
        self.widgets.slots[3] = DEFAULT_WIDGET_PROFILE.slots[3];
        true
    }
}

impl DirtyColumns {
    pub fn dashboard(prev: &ViewState, next: &ViewState, full: bool) -> Self {
        if prev.frame.id != Id::Visitor && next.frame.id != Id::Visitor {
            return Self::transfer(prev, next, full);
        }
        if full {
            return Self::all();
        }
        let mut dirty = Self::between_refs(prev, next);
        for x in LEFT..RIGHT {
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
    let height = if matches!(format, Format::Replay | Format::DeltaReplay) {
        DOOR_WIDTH * h / w
    } else {
        DOOR_HEIGHT
    };
    let inset = (DOOR_HEIGHT - height) / 2;
    for y in 2 * cut..DOOR_HEIGHT - 2 * cut {
        if !(inset..inset + height).contains(&y) {
            output[FRAME_HEIGHT - TOP - 1 - y] = 0;
            continue;
        }
        output[FRAME_HEIGHT - TOP - 1 - y] = pixel(
            frame,
            (x - LEFT) * w / DOOR_WIDTH,
            (y - inset) * h / height,
            w,
            h,
        );
    }
    cache.fill(usize::MAX);
}
