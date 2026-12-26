use crate::pet::{Frame, Id};
use crate::state::{Data, Mood};
struct Column {
    id: usize,
    height: usize,
}
impl Column {
    fn decode(&self, output: &mut [u16]) {
        let mut remaining = output;
        for &word in &RUNS[OFFSETS[self.id] as usize..] {
            let color = PALETTE[(word & 2047) as usize];
            if word < 2048 {
                remaining[0] = color;
                remaining = &mut remaining[1..];
            } else {
                let len = (1 + (word >> 11) as usize).min(remaining.len());
                let (out, next) = remaining.split_at_mut(len);
                let (blocks, tail) = out.as_chunks_mut::<8>();
                for block in blocks {
                    *block = [color; 8];
                }
                tail.fill(color);
                remaining = next;
            }
            if remaining.is_empty() {
                return;
            }
        }
        unreachable!()
    }
}
#[derive(Copy, Clone)]
struct Asset {
    start: usize,
    w: usize,
    h: usize,
}
include!(concat!(env!("OUT_DIR"), "/assets.rs"));
#[derive(Copy, Clone)]
struct SpritePart {
    start: usize,
    h: usize,
}

impl SpritePart {
    fn band(self, day: bool, sprite: usize) -> &'static [u16; 48] {
        let i = day as usize * (PART_IDS.len() / 2) + self.start + sprite;
        &PARTS[PART_IDS[i] as usize]
    }

    fn column(self, day: bool, sprite: usize, x: usize) -> Column {
        Column {
            id: self.band(day, sprite)[x] as usize,
            height: self.h,
        }
    }
}

impl Asset {
    fn column(self, day: bool, item: usize, x: usize) -> Column {
        let pos = day as usize * (INDEX.len() / 2) + self.start + self.w * item + x;
        Column {
            id: INDEX[pos] as usize,
            height: self.h,
        }
    }
    fn text(self, day: bool, text: &[u8], x: usize, quote: bool) -> Column {
        let i = match text[x / self.w] {
            c @ b'0'..=b'9' => (c - b'0') as usize,
            b'-' => 10,
            b',' => 11,
            b':' => 12,
            b'.' => 13,
            b' ' => 14,
            b'/' if !quote => 15,
            b'+' if quote => 15,
            b'%' if quote => 16,
            _ => 14,
        };
        self.column(day, i, x % self.w)
    }
}
pub const FRAME_COLUMNS: usize = 480;
pub const FRAME_HEIGHT: usize = 320;
pub const STRIP_COLUMNS: usize = 6;
pub const FRAME_STRIPS: usize = FRAME_COLUMNS / STRIP_COLUMNS;
pub const PIXEL_BYTES: usize = 2;
pub const STRIP_BYTES: usize = FRAME_HEIGHT * STRIP_COLUMNS * PIXEL_BYTES;
pub const FRAME_BYTES: usize = FRAME_STRIPS * STRIP_BYTES;
const _: () = assert!(FRAME_BYTES == FRAME_COLUMNS * FRAME_HEIGHT * PIXEL_BYTES);
pub const WIDGET_SLOTS: usize = 9;
pub const MAX_WIDGET_TEXT: usize = 16;
pub const MAX_WIDGET_LABEL: usize = 8;
pub const MAX_WIDGET_ROOM: usize = 12;
pub const MAX_WIDGET_UNIT: usize = 12;
pub const MAX_WIDGET_VALUE: usize = 16;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WidgetText {
    bytes: [u8; MAX_WIDGET_TEXT],
    len: u8,
}
impl WidgetText {
    pub const EMPTY: Self = Self {
        bytes: [0; MAX_WIDGET_TEXT],
        len: 0,
    };
    pub fn new(bytes: &[u8]) -> Self {
        let mut out = [0u8; MAX_WIDGET_TEXT];
        let len = bytes.len().min(MAX_WIDGET_TEXT);
        for (dst, &src) in out.iter_mut().zip(&bytes[..len]) {
            *dst = if (0x20..=0x7e).contains(&src) {
                src
            } else {
                b'?'
            };
        }
        Self {
            bytes: out,
            len: len as u8,
        }
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WidgetKind {
    Clock,
    Calendar,
    RoomStatus,
    Pet,
    Meeting,
    Sensor,
    Unknown,
}
impl WidgetKind {
    pub fn from_token(token: &str) -> Self {
        match token {
            "clock" => Self::Clock,
            "calendar" => Self::Calendar,
            "room_status" => Self::RoomStatus,
            "pet" => Self::Pet,
            "meeting" => Self::Meeting,
            "sensor" => Self::Sensor,
            _ => Self::Unknown,
        }
    }
    pub fn token(self) -> &'static str {
        match self {
            Self::Clock => "clock",
            Self::Calendar => "calendar",
            Self::RoomStatus => "room_status",
            Self::Pet => "pet",
            Self::Meeting => "meeting",
            Self::Sensor => "sensor",
            Self::Unknown => "unknown",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WidgetIcon {
    Generic,
    Thermo,
    Drop,
    Down,
    Up,
    Power,
    Co2,
    Window,
    Wind,
    Sun,
    Bolt,
}
impl WidgetIcon {
    pub fn from_token(token: &str) -> Self {
        match token {
            "thermo" => Self::Thermo,
            "drop" => Self::Drop,
            "down" => Self::Down,
            "up" => Self::Up,
            "power" => Self::Power,
            "co2" => Self::Co2,
            "window" => Self::Window,
            "wind" => Self::Wind,
            "sun" => Self::Sun,
            "bolt" => Self::Bolt,
            _ => Self::Generic,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WidgetSlot {
    pub kind: WidgetKind,
    pub enabled: bool,
    pub value: WidgetText,
    pub unit: WidgetText,
    pub icon: WidgetIcon,
    pub label: WidgetText,
    pub alert: bool,
    pub text: WidgetText,
}
impl WidgetSlot {
    pub const fn enabled(kind: WidgetKind) -> Self {
        Self {
            kind,
            enabled: true,
            value: WidgetText::EMPTY,
            unit: WidgetText::EMPTY,
            icon: WidgetIcon::Generic,
            label: WidgetText::EMPTY,
            alert: false,
            text: WidgetText::EMPTY,
        }
    }
    pub fn sensor(value: &[u8], unit: &str, icon: WidgetIcon, label: &[u8], alert: bool) -> Self {
        Self {
            kind: WidgetKind::Sensor,
            enabled: true,
            value: WidgetText::new(value),
            unit: WidgetText::new(unit.as_bytes()),
            icon,
            label: WidgetText::new(label),
            alert,
            text: WidgetText::EMPTY,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WidgetProfile {
    pub slots: [WidgetSlot; WIDGET_SLOTS],
}
impl WidgetProfile {
    pub const fn new() -> Self {
        Self {
            slots: [
                WidgetSlot::enabled(WidgetKind::Clock),
                WidgetSlot::enabled(WidgetKind::Calendar),
                WidgetSlot::enabled(WidgetKind::RoomStatus),
                WidgetSlot::enabled(WidgetKind::Pet),
                WidgetSlot::enabled(WidgetKind::Meeting),
                WidgetSlot::enabled(WidgetKind::Sensor),
                WidgetSlot::enabled(WidgetKind::Sensor),
                WidgetSlot::enabled(WidgetKind::Sensor),
                WidgetSlot::enabled(WidgetKind::Sensor),
            ],
        }
    }
    pub fn slot(&self, index: usize) -> Option<&WidgetSlot> {
        self.slots.get(index)
    }
    pub fn set(&mut self, index: usize, slot: WidgetSlot) -> bool {
        if let Some(dst) = self.slots.get_mut(index) {
            *dst = slot;
            true
        } else {
            false
        }
    }
}
impl Default for WidgetProfile {
    fn default() -> Self {
        Self::new()
    }
}
pub const DEFAULT_WIDGET_PROFILE: WidgetProfile = WidgetProfile::new();
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotRect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}
impl SlotRect {
    pub fn x_end(self) -> usize {
        self.x + self.w
    }
    pub fn y_end(self) -> usize {
        self.y + self.h
    }
    pub fn contains(self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.x_end() && y >= self.y && y < self.y_end()
    }
}
pub const SLOT_RECTS: [SlotRect; WIDGET_SLOTS] = [
    SlotRect {
        x: 0,
        y: 0,
        w: 206,
        h: 40,
    },
    SlotRect {
        x: 206,
        y: 0,
        w: 194,
        h: 40,
    },
    SlotRect {
        x: 400,
        y: 0,
        w: 80,
        h: 40,
    },
    SlotRect {
        x: 32,
        y: 40,
        w: 240,
        h: 224,
    },
    SlotRect {
        x: 272,
        y: 40,
        w: 208,
        h: 224,
    },
    SlotRect {
        x: 0,
        y: 276,
        w: 120,
        h: 32,
    },
    SlotRect {
        x: 120,
        y: 276,
        w: 112,
        h: 32,
    },
    SlotRect {
        x: 232,
        y: 276,
        w: 92,
        h: 32,
    },
    SlotRect {
        x: 324,
        y: 276,
        w: 156,
        h: 32,
    },
];
pub(crate) const fn rgb565(rgb: u32) -> u16 {
    ((((rgb >> 8) & 0xf800) | ((rgb >> 5) & 0x7e0) | ((rgb >> 3) & 31)) as u16).to_be()
}
const DAY_BG: u16 = rgb565(0xf1f1f1);
const DAY_CARD: u16 = rgb565(0xffffff);
const DAY_FG: u16 = rgb565(0x101010);
const DAY_SUB: u16 = rgb565(0x505050);
const DAY_SOFT: u16 = rgb565(0xffffff);
const DAY_BLUE: u16 = rgb565(0x20668f);
const DAY_ALERT: u16 = rgb565(0xb3261e);
const NIGHT_BG: u16 = rgb565(0x000000);
const NIGHT_CARD: u16 = rgb565(0x191919);
const NIGHT_FG: u16 = rgb565(0xf5f5f5);
const NIGHT_SUB: u16 = rgb565(0xc1c1c1);
const NIGHT_SOFT: u16 = rgb565(0x000000);
const NIGHT_BLUE: u16 = rgb565(0x95d5fa);
const NIGHT_ALERT: u16 = rgb565(0xff8a80);
fn theme(day: bool) -> (u16, u16, u16, u16, u16, u16, u16) {
    if day {
        (
            DAY_BG, DAY_CARD, DAY_FG, DAY_SUB, DAY_SOFT, DAY_BLUE, DAY_ALERT,
        )
    } else {
        (
            NIGHT_BG,
            NIGHT_CARD,
            NIGHT_FG,
            NIGHT_SUB,
            NIGHT_SOFT,
            NIGHT_BLUE,
            NIGHT_ALERT,
        )
    }
}

#[cfg(any(feature = "firmware", test))]
pub mod activity;
mod bulletin;
mod composed;
mod gestures;
pub use gestures::{Gestures, PageTurn};
mod encounter;
mod idle;
mod pollen;
mod room;
mod scenes;
mod sky;
mod storm;
mod weather;
#[path = "screen/widgets.rs"]
mod widgets;
pub use composed::LivePet;
use widgets::*;

#[path = "screen/columns.rs"]
mod columns;
mod quote;
pub use columns::*;

#[path = "screen/visitor.rs"]
mod visitor;
pub use visitor::*;

#[test]
fn sprite_dictionary_covers_both_themes_and_saves_flash() {
    let frames: usize = crate::pet::ALL
        .iter()
        .map(|id| usize::from(id.spec().frames))
        .sum();
    assert_eq!(PART_IDS.len(), 2 * 6 * frames);
    let compressed = size_of_val(PART_IDS) + size_of_val(PARTS);
    assert!(compressed < PART_IDS.len() * size_of::<[u16; 48]>());
}

mod notice;
pub use notice::{UPDATE_LEFT, notice_column, update_column};

impl ViewState {
    pub fn stable_room(&self, prev: &Self) -> bool {
        self.data.online
            && prev.data.online
            && !self.data.active
            && !prev.data.active
            && self.day == prev.day
            && self.displayed_room().is_some()
            && self.displayed_room() == prev.displayed_room()
    }
}
