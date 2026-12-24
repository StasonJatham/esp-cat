#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Data {
    pub accessories: [u8; 3],
    pub day: bool,
    pub online: bool,
    pub internet_down: bool,
    pub meeting: u8,
    pub status: usize,
    pub active: bool,
    pub elapsed: u32,
    pub mood: Mood,
    pub signals: u16,
    pub range: [u8; 11],
    pub total: [u8; 5],
    pub last_date: [u8; 6],
    pub clock: [u8; 5],
    pub date: [u8; 10],
    pub climate: [[u8; 6]; 2],
    pub wan: [[u8; 6]; 2],
    pub holiday_mode: bool,
    pub bonus_seconds: u16,
    pub epoch_ms: u64,
    pub widgets: crate::widgets_v2::WidgetProfile,
}

pub const MISSING: [u8; 6] = *b" --,- ";

impl Data {
    pub const OFF: Self = Self {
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
        if self.online && !self.active {
            signals |= crate::pet::Context::PRESENT;
        }
        crate::pet::Context {
            online: self.online && !self.internet_down,
            meeting: self.active,
            door: self.mood == Mood::Door,
            guard: self.mood == Mood::Guard,
            cold: self.mood == Mood::Cold,
            gain: matches!(self.mood, Mood::Gain { .. }),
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
    Gain {
        symbol: usize,
        price: [u8; 7],
        change: [u8; 7],
    },
}

impl Mood {
    pub(super) fn parse(s: &str) -> Self {
        match s {
            "c" => Self::Cold,
            "g" => Self::Guard,
            "d" => Self::Door,
            _ => {
                let Some(rest) = s.strip_prefix('q') else {
                    return Self::Normal;
                };
                let mut parts = rest.split('-');
                let (Some(id), Some(cents)) = (parts.next(), parts.next()) else {
                    return Self::Normal;
                };
                let pct = match parts.next() {
                    Some(v) => match v.parse::<u32>() {
                        Ok(n) if n <= 9999 => n,
                        _ => return Self::Normal,
                    },
                    None => 0,
                };
                if parts.next().is_some() {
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
                let mut change = [b' '; 7];
                change[0] = b'+';
                let mut whole = pct / 10;
                let mut digits = [b'0'; 4];
                let mut len = 0;
                if whole == 0 {
                    len = 1;
                } else {
                    while whole > 0 {
                        digits[len] = b'0' + (whole % 10) as u8;
                        whole /= 10;
                        len += 1;
                    }
                }
                let mut i = 1;
                for j in (0..len).rev() {
                    change[i] = digits[j];
                    i += 1;
                }
                change[i] = b',';
                change[i + 1] = b'0' + (pct % 10) as u8;
                change[i + 2] = b'%';
                Self::Gain {
                    symbol,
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
