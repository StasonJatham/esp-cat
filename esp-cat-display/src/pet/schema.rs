use super::Id;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context {
    pub online: bool,
    pub meeting: bool,
    pub door: bool,
    pub guard: bool,
    pub cold: bool,
    pub gain: bool,
    pub loss: bool,
    pub hour: u8,
    pub minute: u8,
    pub signals: u32,
}
impl Context {
    pub const VACUUM: u32 = 1 << 16;
    pub const RAIN: u32 = 1;
    pub const HOT: u32 = 2;
    pub const PARCEL: u32 = 4;
    pub const PRESENT: u32 = 8;
    pub const COFFEE: u32 = 16;
    pub const ESPRESSO: u32 = 32;
    pub const LATTE: u32 = 64;
    pub const SNOW: u32 = 1 << 7;
    pub const SUN: u32 = 1 << 8;
    pub const OVERCAST: u32 = 1 << 9;
    pub const WARM: u32 = 1 << 10;
    pub const FROST: u32 = 1 << 11;
    pub fn is_night(self) -> bool {
        self.hour < 6 || self.hour >= 21
    }

    pub fn at_desk(self) -> bool {
        self.online
            && !self.meeting
            && !self.guard
            && self.has(Self::PRESENT)
            && (6..18).contains(&self.hour)
    }

    pub fn holiday(self, code: char) -> bool {
        Self::signal_from_char(code) == Some(self.signals & 0xf000)
    }

    pub(super) fn summer_outfit(self, signal: u32) -> bool {
        self.has(signal)
            && !self.has(Self::SNOW | Self::FROST)
            && (signal == Self::HOT || !self.has(Self::RAIN | Self::OVERCAST))
    }

    pub fn has(self, signal: u32) -> bool {
        self.signals & signal != 0
    }

    pub fn signal_from_char(c: char) -> Option<u32> {
        match c {
            'v' => Some(Self::VACUUM),
            'A'..='L' => Some((c as u32 - 'A' as u32 + 1) << 12),
            'i' => Some(Self::PRESENT),
            'r' => Some(Self::RAIN),
            's' => Some(Self::SNOW),
            'u' => Some(Self::SUN),
            'o' => Some(Self::OVERCAST),
            'w' => Some(Self::WARM),
            'f' => Some(Self::FROST),
            'p' => Some(Self::PARCEL),
            'h' => Some(Self::HOT),
            'k' => Some(Self::COFFEE),
            'e' => Some(Self::ESPRESSO),
            'l' => Some(Self::LATTE),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Feelings {
    pub tired: u8,
    pub hungry: u8,
    pub happy: u8,
    pub curious: u8,
    pub bored: u8,
    pub work_minutes: u16,
    pub coffee_today: bool,
}
pub type Steps = &'static [(u8, u16)];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bubble {
    None,
    Text(&'static str),
    Quote,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Base,
    Bonus,
    Tap,
    Event,
    React,
}
#[derive(Clone, Copy)]
pub struct Clip {
    pub mode: Mode,
    pub priority: u8,
    pub frames: u8,
    pub trigger: fn(Context, Feelings) -> bool,
    pub weight: fn(Feelings) -> u8,
    pub cooldown: u32,
    pub enter: Steps,
    pub play: fn(u32, Feelings) -> Steps,
    pub pause: u16,
    pub bubble: Bubble,
}
pub const DEFAULT: Clip = Clip {
    mode: Mode::Base,
    priority: 1,
    frames: 4,
    trigger: |_, _| true,
    weight: |_| 1,
    cooldown: 0,
    enter: &[],
    play: |_, _| &[(1, 220), (2, 240), (3, 220)],
    pause: 1600,
    bubble: Bubble::None,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub id: Id,
    pub index: u8,
}
impl Frame {
    pub fn sprite(self) -> usize {
        self.id.offset() + self.index as usize
    }
}
pub const REACTION_PRIORITY: u8 = 85;
pub const MIN_DURATION_MS: u32 = 100;
pub const MAX_DURATION_MS: u32 = 600_000;
