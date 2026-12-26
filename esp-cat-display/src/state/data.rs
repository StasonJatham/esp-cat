#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Data {
    pub speech: Option<super::Speech>,
    pub idle: Option<Idle>,
    pub room: Option<Room>,
    pub accessories: [u8; 3],
    pub day: bool,
    pub online: bool,
    pub internet_down: bool,
    pub meeting: u8,
    pub status: usize,
    pub active: bool,
    pub elapsed: u32,
    pub mood: Mood,
    pub signals: u32,
    pub range: [u8; 11],
    pub total: [u8; 5],
    pub last_date: [u8; 6],
    pub clock: [u8; 5],
    pub date: [u8; 10],
    pub climate: [[u8; 6]; 2],
    pub wan: [[u8; 6]; 2],
    pub holiday_mode: bool,
    pub bonus_seconds: u16,
    pub needs: Option<[u8; 5]>,
    pub weather_tick: u8,
    pub epoch_ms: u64,
    pub widgets: crate::widgets_v2::WidgetProfile,
}

pub const MISSING: [u8; 6] = *b" --,- ";

impl Data {
    pub const OFF: Self = Self {
        speech: None,
        idle: None,
        room: None,
        accessories: [0; 3],
        day: false,
        online: false,
        internet_down: false,
        meeting: 0,
        status: 0,
        active: false,
        elapsed: 0,
        mood: Mood::Normal,
        signals: 0,
        range: *b"     -     ",
        total: *b"--:--",
        last_date: *b"      ",
        clock: *b"--:--",
        date: *b"--.--.----",
        climate: [MISSING; 2],
        wan: [MISSING; 2],
        holiday_mode: false,
        bonus_seconds: 60,
        needs: None,
        weather_tick: 0,
        epoch_ms: 0,
        widgets: crate::widgets_v2::DEFAULT_PROFILE,
    };

    pub fn advance_seconds(&mut self, seconds: u64) {
        if self.epoch_ms == 0 || seconds == 0 {
            return;
        }
        let old = self.epoch_ms / 60000;
        self.epoch_ms = self.epoch_ms.saturating_add(seconds.saturating_mul(1000));
        let elapsed = self.epoch_ms / 60000 - old;
        if elapsed == 0 {
            return;
        }
        let ctx = self.context();
        let minutes = u64::from(ctx.hour) * 60 + u64::from(ctx.minute) + elapsed;
        let h = ((minutes / 60) % 24) as u8;
        let m = (minutes % 60) as u8;
        self.clock = [
            b'0' + h / 10,
            b'0' + h % 10,
            b':',
            b'0' + m / 10,
            b'0' + m % 10,
        ];
        let slot = &mut self.widgets.slots[0];
        if slot.clock_valid {
            slot.clock_hour = h;
            slot.clock_minute = m;
        }
        for _ in 0..(minutes / 1440).min(366) {
            self.next_date();
        }
    }

    fn next_date(&mut self) {
        let number = |bytes: &[u8]| {
            bytes.iter().fold(0u16, |n, b| {
                n * 10 + u16::from(b.saturating_sub(b'0').min(9))
            })
        };
        let mut day = number(&self.date[..2]) + 1;
        let mut month = number(&self.date[3..5]);
        let mut year = number(&self.date[6..]);
        let last = match month {
            2 if year.is_multiple_of(400)
                || year.is_multiple_of(4) && !year.is_multiple_of(100) =>
            {
                29
            }
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        if day > last {
            day = 1;
            month += 1;
        }
        if month > 12 {
            month = 1;
            year += 1;
        }
        for (start, n) in [(0, day), (3, month), (6, year / 100), (8, year % 100)] {
            self.date[start] = b'0' + (n / 10 % 10) as u8;
            self.date[start + 1] = b'0' + (n % 10) as u8;
        }
    }

    pub fn wall_ms(&self) -> Option<u64> {
        if self.epoch_ms != 0 {
            return Some(self.epoch_ms);
        }
        let d = |b: u8| -> Option<u64> {
            if b.is_ascii_digit() {
                Some((b - b'0') as u64)
            } else {
                None
            }
        };
        let date = &self.date;
        let clock = &self.clock;
        let day = d(date[0])? * 10 + d(date[1])?;
        let month = d(date[3])? * 10 + d(date[4])?;
        let year = d(date[6])? * 1000 + d(date[7])? * 100 + d(date[8])? * 10 + d(date[9])?;
        let hour = d(clock[0])? * 10 + d(clock[1])?;
        let minute = d(clock[3])? * 10 + d(clock[4])?;
        if !(2000..=2200).contains(&year)
            || !(1..=12).contains(&month)
            || !(1..=31).contains(&day)
            || hour > 23
            || minute > 59
        {
            return None;
        }
        let days = days_from_civil(year as i64, month as i64, day as i64);
        let minutes = days * 1440 + (hour * 60 + minute) as i64;
        Some(minutes.max(0) as u64 * 60_000)
    }

    pub fn context(&self) -> crate::pet::Context {
        let digit = |i: usize| {
            if self.clock[i].is_ascii_digit() {
                self.clock[i] - b'0'
            } else {
                0
            }
        };
        let mut signals = self.signals;
        if !self.online || self.active || self.internet_down {
            signals &= !crate::pet::Context::PRESENT;
        }
        crate::pet::Context {
            online: self.online && !self.internet_down,
            meeting: self.active,
            door: self.mood == Mood::Door,
            guard: self.mood == Mood::Guard,
            cold: self.mood == Mood::Cold,
            gain: matches!(
                self.mood,
                Mood::Quote {
                    change: [b'+', ..],
                    ..
                }
            ),
            loss: matches!(
                self.mood,
                Mood::Quote {
                    change: [b'-', ..],
                    ..
                }
            ),
            hour: digit(0) * 10 + digit(1),
            minute: digit(3) * 10 + digit(4),
            signals,
        }
    }
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = year - (month <= 2) as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Normal,
    Cold,
    Guard,
    Door,
    Quote {
        symbol: usize,
        label: [u8; 19],
        price: [u8; 7],
        change: [u8; 8],
    },
}

impl Mood {
    pub(super) fn parse(s: &str) -> Self {
        match s {
            "c" => Self::Cold,
            "g" => Self::Guard,
            "d" => Self::Door,
            _ => {
                let (sign, rest) = match s.as_bytes().first() {
                    Some(b'q' | b'Q') => (b'+', &s[1..]),
                    Some(b'l' | b'L') => (b'-', &s[1..]),
                    _ => return Self::Normal,
                };
                let (rest, title) = rest.split_once('~').unwrap_or((rest, ""));
                let mut label = [0; 19];
                if title.len() > label.len()
                    || !title.bytes().all(|c| {
                        c.is_ascii_uppercase() || c.is_ascii_digit() || b"&.-_~!".contains(&c)
                    })
                    || title.matches('~').count() > 1
                {
                    return Self::Normal;
                }
                label[..title.len()].copy_from_slice(title.as_bytes());
                let mut parts = rest.split('-');
                let (Some(id), Some(cents)) = (parts.next(), parts.next()) else {
                    return Self::Normal;
                };
                let precise = s.as_bytes()[0].is_ascii_uppercase();
                let pct = match parts.next() {
                    Some(v) => match v.parse::<u32>() {
                        Ok(n @ 1..=99999) if precise => n,
                        Ok(n) if !precise && n <= 9999 => n * 10,
                        _ => return Self::Normal,
                    },
                    None => 0,
                };
                if parts.next().is_some() || ((precise || sign == b'-') && pct == 0) {
                    return Self::Normal;
                }
                let (Ok(symbol), Ok(cents)) = (id.parse::<usize>(), cents.parse::<u32>()) else {
                    return Self::Normal;
                };
                if symbol >= 4 || !(1..=999999).contains(&cents) {
                    return Self::Normal;
                }
                let mut price = *b"    ,00";
                let mut n = cents;
                for i in [6, 5, 3, 2, 1, 0] {
                    price[i] = b'0' + (n % 10) as u8;
                    n /= 10;
                    if n == 0 && i <= 3 {
                        break;
                    }
                }
                let mut change = [b' '; 8];
                change[0] = sign;
                let mut whole = pct / 100;
                let i = if whole >= 100 {
                    4
                } else if whole >= 10 {
                    3
                } else {
                    2
                };
                for digit in change[1..i].iter_mut().rev() {
                    *digit = b'0' + (whole % 10) as u8;
                    whole /= 10;
                }
                change[i..i + 4].copy_from_slice(&[
                    b',',
                    b'0' + (pct / 10 % 10) as u8,
                    b'0' + (pct % 10) as u8,
                    b'%',
                ]);
                Self::Quote {
                    symbol,
                    label,
                    price,
                    change,
                }
            }
        }
    }
}

#[test]
fn clock_rollover() {
    for (date, expected) in [
        (b"28.02.2028", b"29.02.2028"),
        (b"31.12.2026", b"01.01.2027"),
        (b"28.02.2100", b"01.03.2100"),
    ] {
        let mut data = Data {
            clock: *b"23:59",
            date: *date,
            epoch_ms: 59000,
            ..Data::OFF
        };
        data.advance_seconds(2);
        assert_eq!(data.epoch_ms, 61000);
        assert_eq!(&data.clock, b"00:00");
        assert_eq!(&data.date, expected);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    City,
    Mountains,
    Retreat,
    Office,
    Sign,
}
impl Theme {
    pub const fn alpine(self) -> bool {
        matches!(self, Self::Mountains | Self::Retreat)
    }
    pub const fn custom(self) -> bool {
        matches!(self, Self::Retreat | Self::Office | Self::Sign)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub theme: Theme,
    pub phase: u8,
    pub weather: Weather,
    pub warning: u8,
    pub pollen: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Weather {
    Clear = b'S',
    PartlyCloudy = b'P',
    Cloudy = b'C',
    Rain = b'R',
    Snow = b'N',
    Fog = b'F',
    Thunderstorm = b'L',
    Wind = b'W',
    Unknown = b'T',
    Sleet = b'M',
    Hail = b'H',
    Downpour = b'D',
    DryLightning = b'B',
    OvercastWind = b'V',
    Exceptional = b'E',
}
impl Weather {
    pub fn parse(code: u8) -> Option<Self> {
        [
            Self::Clear,
            Self::PartlyCloudy,
            Self::Cloudy,
            Self::Rain,
            Self::Snow,
            Self::Fog,
            Self::Thunderstorm,
            Self::Wind,
            Self::Unknown,
            Self::Sleet,
            Self::Hail,
            Self::Downpour,
            Self::DryLightning,
            Self::OvercastWind,
            Self::Exceptional,
        ]
        .into_iter()
        .find(|condition| *condition as u8 == code)
    }
    pub const fn windy(self) -> bool {
        matches!(
            self,
            Self::Wind
                | Self::OvercastWind
                | Self::Thunderstorm
                | Self::DryLightning
                | Self::Downpour
        )
    }
}

impl Room {
    pub fn animated(self) -> bool {
        self.theme != Theme::Sign
            && (self.pollen != 0
                || self.warning != 0
                || !matches!(
                    self.weather,
                    Weather::Clear | Weather::PartlyCloudy | Weather::Cloudy | Weather::Unknown
                ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Idle {
    pub kind: u8,
    pub level: u8,
    pub main: [u8; 11],
    pub detail: [u8; 22],
}
impl Idle {
    fn extended(input: &str) -> Option<(Self, &str)> {
        let (hex, rest) = input.split_once(',')?;
        let (bytes, n) = crate::notice::decode_hex::<121>(hex)?;
        let [level, styles, page, pages, graph, tail @ ..] = &bytes[..n] else {
            return None;
        };
        if level & 3 == 3
            || (level >> 2) & 3 == 3
            || *styles >= 64
            || page >= pages
            || !matches!(*graph, 0..=101 | 255)
        {
            return None;
        }
        let mut cells = [0u8; 33];
        cells[..4].copy_from_slice(&[*styles, *page, *pages, *graph]);
        let (capacity, body) = if *graph == 255 {
            let (&len, tail) = tail.split_first()?;
            if !(2..=12).contains(&len) {
                return None;
            }
            let (bins, body) = tail.split_at_checked(usize::from(len))?;
            if bins.iter().any(|&v| v > 26) {
                return None;
            }
            cells[20] = len;
            cells[21..21 + bins.len()].copy_from_slice(bins);
            (20, body)
        } else {
            (33, tail)
        };
        let mut width = 0;
        let mut lines = 1;
        for (i, c) in core::str::from_utf8(body).ok()?.chars().enumerate() {
            *cells[4..capacity].get_mut(i)? = if c == '\n' {
                if width == 0 || lines == 3 || *graph == 255 || (*graph > 0 && lines == 2) {
                    return None;
                }
                lines += 1;
                width = 0;
                10
            } else {
                width += 1;
                if width > 16 {
                    return None;
                }
                crate::notice::glyph_id(c)?
            };
        }
        if width == 0 {
            return None;
        }
        Some((
            Self {
                kind: b'Z',
                level: *level,
                main: cells[..11].try_into().ok()?,
                detail: cells[11..].try_into().ok()?,
            },
            rest,
        ))
    }
    pub fn parse(input: &str) -> Option<(Self, &str)> {
        fn field<const N: usize>(s: &str, bulletin: bool) -> Option<[u8; N]> {
            if s.is_empty()
                || s.len() > N
                || !s.bytes().all(|c| {
                    c.is_ascii_alphanumeric()
                        || b"_.:-!~@".contains(&c)
                        || (bulletin && b"=+$".contains(&c))
                })
            {
                return None;
            }
            let mut dst = [0; N];
            dst[..s.len()].copy_from_slice(s.as_bytes());
            Some(dst)
        }
        if let Some(raw) = input.strip_prefix('Z') {
            return Self::extended(raw);
        }
        if let Some(raw) = input.strip_prefix('Y') {
            let (flags, rest) = raw.split_once(',')?;
            let [level @ b'0'..=b'7'] = *flags.as_bytes() else {
                return None;
            };
            let (hex, rest) = rest.split_once(',')?;
            let (bytes, len) = crate::notice::decode_hex::<132>(hex)?;
            let value = core::str::from_utf8(&bytes[..len]).ok()?;
            let mut cells = [0; 33];
            let mut width = 0;
            let mut lines = 1;
            for (i, c) in value.chars().enumerate() {
                *cells.get_mut(i)? = if c == '\n' {
                    if width == 0 || lines == 3 {
                        return None;
                    }
                    lines += 1;
                    width = 0;
                    10
                } else {
                    width += 1;
                    if width > 16 {
                        return None;
                    }
                    crate::notice::glyph_id(c)?
                };
            }
            if width == 0 {
                return None;
            }
            return Some((
                Self {
                    kind: b'Y',
                    level: level - b'0',
                    main: cells[..11].try_into().ok()?,
                    detail: cells[11..].try_into().ok()?,
                },
                rest,
            ));
        }
        let (key, rest) = input.split_once(',')?;
        let [
            kind @ (b'W' | b'B' | b'P' | b'S' | b'N' | b'C' | b'E' | b'F' | b'R' | b'U' | b'H'
            | b'A' | b'T' | b'X'),
            level @ b'0'..=b'9',
        ] = *key.as_bytes()
        else {
            return None;
        };
        let (main, rest) = rest.split_once(',')?;
        let (detail, rest) = rest.split_once(',')?;
        if kind == b'X' && (level > b'7' || (main.len() < 11 && detail != "_")) {
            return None;
        }
        Some((
            Self {
                kind,
                level: level - b'0',
                main: field(main, kind == b'X')?,
                detail: field(detail, kind == b'X')?,
            },
            rest,
        ))
    }
}
