pub const SLOT_COUNT: usize = 9;
pub const MAX_SEGMENT_LEN: usize = 512;
pub const MAX_VALUE_LEN: usize = 16;
pub const MAX_UNIT_LEN: usize = 12;
pub const MAX_LABEL_LEN: usize = 8;
pub const MAX_ROOM_LEN: usize = 12;
pub const MAX_CALENDAR_LEN: usize = 16;
pub const MAX_VALUE: f32 = 100_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedText<const N: usize> {
    bytes: [u8; N],
    len: u8,
}

impl<const N: usize> FixedText<N> {
    pub const EMPTY: Self = Self {
        bytes: [0; N],
        len: 0,
    };
    pub const fn from_const(token: &str) -> Self {
        let b = token.as_bytes();
        if b.len() > N {
            return Self::EMPTY;
        }
        let mut out = [0u8; N];
        let mut i = 0;
        while i < b.len() {
            out[i] = b[i];
            i += 1;
        }
        Self {
            bytes: out,
            len: b.len() as u8,
        }
    }
    pub fn from_token(token: &str) -> Option<Self> {
        let b = token.as_bytes();
        if b.is_empty() || b.len() > N {
            return None;
        }
        let mut out = [0u8; N];
        out[..b.len()].copy_from_slice(b);
        Some(Self {
            bytes: out,
            len: b.len() as u8,
        })
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("")
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetKind {
    None,
    Clock,
    Calendar,
    RoomStatus,
    Pet,
    Meeting,
    Sensor,
}

impl WidgetKind {
    pub fn parse(token: &str) -> Option<Self> {
        Some(match token {
            "clock" => Self::Clock,
            "calendar" => Self::Calendar,
            "room_status" => Self::RoomStatus,
            "pet" => Self::Pet,
            "meeting" => Self::Meeting,
            "sensor" => Self::Sensor,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Clock => "clock",
            Self::Calendar => "calendar",
            Self::RoomStatus => "room_status",
            Self::Pet => "pet",
            Self::Meeting => "meeting",
            Self::Sensor => "sensor",
        }
    }
    pub const fn default_for_slot(slot: usize) -> Self {
        match slot {
            0 => Self::Clock,
            1 => Self::Calendar,
            2 => Self::RoomStatus,
            3 => Self::Pet,
            4 => Self::Meeting,
            5..=8 => Self::Sensor,
            _ => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorIcon {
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
    Generic,
}

impl SensorIcon {
    pub fn parse(token: &str) -> Option<Self> {
        Some(match token {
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
            "generic" => Self::Generic,
            _ => return None,
        })
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Thermo => "thermo",
            Self::Drop => "drop",
            Self::Down => "down",
            Self::Up => "up",
            Self::Power => "power",
            Self::Co2 => "co2",
            Self::Window => "window",
            Self::Wind => "wind",
            Self::Sun => "sun",
            Self::Bolt => "bolt",
            Self::Generic => "generic",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SensorWidget {
    pub value: Option<f32>,
    pub value_text: FixedText<MAX_VALUE_LEN>,
    pub unit: FixedText<MAX_UNIT_LEN>,
    pub icon: SensorIcon,
    pub label: FixedText<MAX_LABEL_LEN>,
    pub alert: bool,
}

impl Eq for SensorWidget {}

impl SensorWidget {
    pub const EMPTY: Self = Self {
        value: None,
        value_text: FixedText::EMPTY,
        unit: FixedText::EMPTY,
        icon: SensorIcon::Generic,
        label: FixedText::EMPTY,
        alert: false,
    };
    pub fn unit_str(&self) -> &str {
        self.unit.as_str()
    }
    pub fn label_str(&self) -> &str {
        self.label.as_str()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidgetSlot {
    pub kind: WidgetKind,
    pub present: bool,
    pub clock_hour: u8,
    pub clock_minute: u8,
    pub clock_valid: bool,
    pub text: FixedText<MAX_CALENDAR_LEN>,
    pub sensor: SensorWidget,
}

impl Eq for WidgetSlot {}

impl WidgetSlot {
    pub const EMPTY: Self = Self {
        kind: WidgetKind::None,
        present: false,
        clock_hour: 0,
        clock_minute: 0,
        clock_valid: false,
        text: FixedText::EMPTY,
        sensor: SensorWidget::EMPTY,
    };
    pub fn empty(kind: WidgetKind) -> Self {
        Self {
            kind,
            ..Self::EMPTY
        }
    }
    pub fn text_str(&self) -> &str {
        self.text.as_str()
    }
    pub fn clock(&self) -> Option<(u8, u8)> {
        if self.clock_valid {
            Some((self.clock_hour, self.clock_minute))
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidgetProfile {
    pub active: bool,
    pub slots: [WidgetSlot; SLOT_COUNT],
    pub supplied_mask: u16,
}

impl Eq for WidgetProfile {}

impl WidgetProfile {
    pub fn empty() -> Self {
        Self {
            active: false,
            slots: [WidgetSlot::EMPTY; SLOT_COUNT],
            supplied_mask: 0,
        }
    }
    pub fn default_profile() -> Self {
        DEFAULT_PROFILE
    }
    pub fn slot(&self, slot: usize) -> Option<&WidgetSlot> {
        if slot < SLOT_COUNT {
            Some(&self.slots[slot])
        } else {
            None
        }
    }
    pub fn has_alert(&self) -> bool {
        self.slots
            .iter()
            .any(|s| s.present && s.kind == WidgetKind::Sensor && s.sensor.alert)
    }
    pub fn screen_profile(&self) -> crate::screen::WidgetProfile {
        let mut out = crate::screen::WidgetProfile::new();
        if !self.active {
            return out;
        }
        for (i, slot) in self.slots.iter().enumerate() {
            let disabled = crate::screen::WidgetSlot {
                kind: crate::screen::WidgetKind::Unknown,
                enabled: false,
                value: crate::screen::WidgetText::EMPTY,
                unit: crate::screen::WidgetText::EMPTY,
                icon: crate::screen::WidgetIcon::Generic,
                label: crate::screen::WidgetText::EMPTY,
                alert: false,
                text: crate::screen::WidgetText::EMPTY,
            };
            if !slot.present {
                let _ = out.set(i, disabled);
                continue;
            }
            let mapped = match slot.kind {
                WidgetKind::Clock => {
                    let mut buf = [0u8; 4];
                    buf[0] = b'0' + slot.clock_hour / 10;
                    buf[1] = b'0' + slot.clock_hour % 10;
                    buf[2] = b'0' + slot.clock_minute / 10;
                    buf[3] = b'0' + slot.clock_minute % 10;
                    crate::screen::WidgetSlot {
                        kind: crate::screen::WidgetKind::Clock,
                        enabled: true,
                        text: crate::screen::WidgetText::new(&buf),
                        ..disabled
                    }
                }
                WidgetKind::Calendar => crate::screen::WidgetSlot {
                    kind: crate::screen::WidgetKind::Calendar,
                    enabled: true,
                    text: crate::screen::WidgetText::new(slot.text.as_str().as_bytes()),
                    ..disabled
                },
                WidgetKind::RoomStatus => crate::screen::WidgetSlot {
                    kind: crate::screen::WidgetKind::RoomStatus,
                    enabled: true,
                    text: crate::screen::WidgetText::new(slot.text.as_str().as_bytes()),
                    ..disabled
                },
                WidgetKind::Pet => crate::screen::WidgetSlot {
                    kind: crate::screen::WidgetKind::Pet,
                    enabled: true,
                    ..disabled
                },
                WidgetKind::Meeting => crate::screen::WidgetSlot {
                    kind: crate::screen::WidgetKind::Meeting,
                    enabled: true,
                    ..disabled
                },
                WidgetKind::Sensor => crate::screen::WidgetSlot::sensor(
                    slot.sensor.value_text.as_str().as_bytes(),
                    slot.sensor.unit_str(),
                    match slot.sensor.icon {
                        SensorIcon::Thermo => crate::screen::WidgetIcon::Thermo,
                        SensorIcon::Drop => crate::screen::WidgetIcon::Drop,
                        SensorIcon::Down => crate::screen::WidgetIcon::Down,
                        SensorIcon::Up => crate::screen::WidgetIcon::Up,
                        SensorIcon::Power => crate::screen::WidgetIcon::Power,
                        SensorIcon::Co2 => crate::screen::WidgetIcon::Co2,
                        SensorIcon::Window => crate::screen::WidgetIcon::Window,
                        SensorIcon::Wind => crate::screen::WidgetIcon::Wind,
                        SensorIcon::Sun => crate::screen::WidgetIcon::Sun,
                        SensorIcon::Bolt => crate::screen::WidgetIcon::Bolt,
                        SensorIcon::Generic => crate::screen::WidgetIcon::Generic,
                    },
                    slot.sensor.label_str().as_bytes(),
                    slot.sensor.alert,
                ),
                WidgetKind::None => disabled,
            };
            let _ = out.set(i, mapped);
        }
        out
    }
}

const fn default_sensor(slot: usize) -> SensorWidget {
    match slot {
        5 => SensorWidget {
            value: None,
            value_text: FixedText::EMPTY,
            unit: FixedText::from_const("C"),
            icon: SensorIcon::Thermo,
            label: FixedText::EMPTY,
            alert: false,
        },
        6 => SensorWidget {
            value: None,
            value_text: FixedText::EMPTY,
            unit: FixedText::from_const("pct"),
            icon: SensorIcon::Drop,
            label: FixedText::EMPTY,
            alert: false,
        },
        7 => SensorWidget {
            value: None,
            value_text: FixedText::EMPTY,
            unit: FixedText::from_const("mbit"),
            icon: SensorIcon::Down,
            label: FixedText::EMPTY,
            alert: false,
        },
        _ => SensorWidget {
            value: None,
            value_text: FixedText::EMPTY,
            unit: FixedText::from_const("mbit"),
            icon: SensorIcon::Up,
            label: FixedText::EMPTY,
            alert: false,
        },
    }
}

const fn default_slot(slot: usize) -> WidgetSlot {
    WidgetSlot {
        kind: WidgetKind::default_for_slot(slot),
        present: false,
        clock_hour: 0,
        clock_minute: 0,
        clock_valid: false,
        text: FixedText::EMPTY,
        sensor: default_sensor(slot),
    }
}

pub const DEFAULT_PROFILE: WidgetProfile = WidgetProfile {
    active: false,
    slots: [
        default_slot(0),
        default_slot(1),
        default_slot(2),
        default_slot(3),
        default_slot(4),
        default_slot(5),
        default_slot(6),
        default_slot(7),
        default_slot(8),
    ],
    supplied_mask: 0,
};

fn valid_token_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-')
}

fn token_bounded<const N: usize>(s: &str, max: usize) -> Option<FixedText<N>> {
    let b = s.as_bytes();
    if b.is_empty() || b.len() > max || b.len() > N {
        return None;
    }
    if !b.iter().all(|&c| valid_token_char(c)) {
        return None;
    }
    FixedText::from_token(s)
}

fn parse_value(token: &str) -> Option<Option<f32>> {
    if token == "-" {
        return Some(None);
    }
    let bytes = token.as_bytes();
    if bytes.is_empty() || bytes.len() > MAX_VALUE_LEN {
        return None;
    }
    let mut i = 0usize;
    if matches!(bytes[0], b'+' | b'-') {
        i = 1;
    }
    let whole = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == whole {
        return None;
    }
    if i < bytes.len() {
        if bytes[i] != b'.' {
            return None;
        }
        i += 1;
        let frac = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == frac || i != bytes.len() {
            return None;
        }
    }
    let number: f32 = token.parse().ok()?;
    if !number.is_finite() || number.abs() > MAX_VALUE {
        return None;
    }
    Some(Some(number))
}

fn parse_clock(payload: &str) -> Option<WidgetSlot> {
    let b = payload.as_bytes();
    if b.len() != 4 || !b.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let hour = (b[0] - b'0') * 10 + (b[1] - b'0');
    let minute = (b[2] - b'0') * 10 + (b[3] - b'0');
    if hour >= 24 || minute >= 60 {
        return None;
    }
    Some(WidgetSlot {
        kind: WidgetKind::Clock,
        present: true,
        clock_hour: hour,
        clock_minute: minute,
        clock_valid: true,
        ..WidgetSlot::EMPTY
    })
}

fn parse_calendar(payload: &str) -> Option<WidgetSlot> {
    let mut slot = WidgetSlot {
        kind: WidgetKind::Calendar,
        present: true,
        ..WidgetSlot::EMPTY
    };
    if payload == "-" {
        return Some(slot);
    }
    let b = payload.as_bytes();
    if b.is_empty() || b.len() > MAX_CALENDAR_LEN || !b.iter().all(|&c| valid_token_char(c)) {
        return None;
    }
    let mut text = FixedText::from_token(payload)?;
    for c in text.bytes.iter_mut() {
        if *c == b'_' {
            *c = b' ';
        }
    }
    slot.text = text;
    Some(slot)
}

fn parse_room(payload: &str) -> Option<WidgetSlot> {
    let mut slot = WidgetSlot {
        kind: WidgetKind::RoomStatus,
        present: true,
        ..WidgetSlot::EMPTY
    };
    if payload == "-" {
        return Some(slot);
    }
    let b = payload.as_bytes();
    if b.is_empty()
        || b.len() > MAX_ROOM_LEN
        || !b.iter().all(|&c| {
            c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, b'_' | b'.' | b'-')
        })
    {
        return None;
    }
    let mut text = FixedText::from_token(payload)?;
    for c in text.bytes.iter_mut() {
        if *c == b'_' {
            *c = b' ';
        }
    }
    slot.text = text;
    Some(slot)
}

fn parse_sensor(payload: &str) -> Option<WidgetSlot> {
    let mut parts = payload.split(':');
    let value = parts.next()?;
    let unit = parts.next()?;
    let icon = parts.next()?;
    let label = parts.next()?;
    let alert = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let value_text = if value == "-" {
        FixedText::EMPTY
    } else {
        FixedText::from_token(value)?
    };
    let value = parse_value(value)?;
    let unit = token_bounded::<MAX_UNIT_LEN>(unit, MAX_UNIT_LEN)?;
    let icon = SensorIcon::parse(icon)?;
    let label = if label.is_empty() {
        FixedText::EMPTY
    } else {
        let b = label.as_bytes();
        if b.len() > MAX_LABEL_LEN
            || !b
                .iter()
                .all(|&c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        {
            return None;
        }
        FixedText::from_token(label)?
    };
    let alert = match alert {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    Some(WidgetSlot {
        kind: WidgetKind::Sensor,
        present: true,
        sensor: SensorWidget {
            value,
            value_text,
            unit,
            icon,
            label,
            alert,
        },
        ..WidgetSlot::EMPTY
    })
}

pub fn parse_segment(segment: &str) -> Option<WidgetProfile> {
    let bytes = segment.as_bytes();
    if bytes.len() > MAX_SEGMENT_LEN {
        return None;
    }
    if !bytes
        .iter()
        .all(|&b| (0x20..=0x7e).contains(&b) && b != b'/' && b != b';')
    {
        return None;
    }
    if segment.is_empty() || segment == "-" {
        return Some(WidgetProfile::default_profile());
    }
    let mut profile = WidgetProfile {
        active: true,
        slots: [WidgetSlot::EMPTY; SLOT_COUNT],
        supplied_mask: 0,
    };
    for entry in segment.split(',') {
        if entry.is_empty() {
            return None;
        }
        let (slot_s, rest) = entry.split_once('=')?;
        let slot_bytes = slot_s.as_bytes();
        if slot_bytes.len() != 1 || !(b'0'..=b'8').contains(&slot_bytes[0]) {
            return None;
        }
        let slot_idx = (slot_bytes[0] - b'0') as usize;
        if profile.supplied_mask & (1u16 << slot_idx) != 0 {
            return None;
        }
        let (kind_s, payload) = rest.split_once(':')?;
        let kind = WidgetKind::parse(kind_s)?;
        let slot = match kind {
            WidgetKind::Clock => parse_clock(payload)?,
            WidgetKind::Calendar => parse_calendar(payload)?,
            WidgetKind::RoomStatus => parse_room(payload)?,
            WidgetKind::Pet | WidgetKind::Meeting => {
                if payload != "-" {
                    return None;
                }
                WidgetSlot {
                    kind,
                    present: true,
                    ..WidgetSlot::EMPTY
                }
            }
            WidgetKind::Sensor => parse_sensor(payload)?,
            WidgetKind::None => return None,
        };
        profile.slots[slot_idx] = slot;
        profile.supplied_mask |= 1u16 << slot_idx;
    }
    if profile.supplied_mask == 0 {
        return None;
    }
    Some(profile)
}
