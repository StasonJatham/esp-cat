mod glyph;
pub(crate) use glyph::glyph_id;

pub(crate) fn decode_hex<const N: usize>(s: &str) -> Option<([u8; N], usize)> {
    if !s.len().is_multiple_of(2) || s.len() > N * 2 {
        return None;
    }
    let mut bytes = [0; N];
    for (i, pair) in s.as_bytes().chunks_exact(2).enumerate() {
        let hi = char::from(pair[0]).to_digit(16)?;
        let lo = char::from(pair[1]).to_digit(16)?;
        bytes[i] = (hi * 16 + lo) as u8;
    }
    Some((bytes, s.len() / 2))
}

pub const WIDTH: usize = 21;
pub const ROWS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Notice {
    pub lines: [[u8; WIDTH]; ROWS],
    pub rows: u8,
    pub require_ack: bool,
    pub page: u8,
    pub total: u8,
    pub emphasis: u8,
    pub secondary: u8,
    pub snooze: bool,
    pub navigate: bool,
    pub turning: bool,
    pub indicator: bool,
    duration_ms: u32,
}

impl Notice {
    fn parse(body: &str) -> Option<Self> {
        let mut parts = body.splitn(3, '|');
        let millis = parts.next()?;
        if !millis.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let millis = millis.parse::<u32>().ok()?;
        if !(1..=86_400_000).contains(&millis) {
            return None;
        }
        let mode = parts.next()?;
        let mut notice = Self {
            lines: [[b' '; WIDTH]; ROWS],
            rows: 0,
            require_ack: mode == "1",
            duration_ms: millis,
            page: 0,
            total: 0,
            emphasis: 0,
            secondary: 0,
            snooze: true,
            navigate: false,
            turning: false,
            indicator: false,
        };
        if let Some(fields) = mode.strip_prefix('p') {
            let mut fields = fields.split(':');
            let flags = fields.next()?.parse::<u8>().ok()?;
            notice.page = fields.next()?.parse().ok()?;
            notice.total = fields.next()?.parse().ok()?;
            notice.emphasis = fields.next()?.parse().ok()?;
            notice.secondary = fields.next()?.parse().ok()?;
            if fields.next().is_some()
                || flags > 15
                || !(1..=notice.total).contains(&notice.page)
                || notice.emphasis & notice.secondary != 0
            {
                return None;
            }
            notice.require_ack = flags & 1 != 0;
            notice.snooze = flags & 2 != 0;
            notice.navigate = flags & 4 != 0;
            notice.indicator = flags & 8 != 0;
            for (i, s) in parts.next()?.split('\n').enumerate() {
                if i >= 6 || s.trim().is_empty() {
                    return None;
                }
                for (j, c) in s.chars().enumerate() {
                    *notice.lines[i].get_mut(j)? = glyph_id(c)?;
                }
                notice.rows += 1;
            }
            return ((notice.emphasis | notice.secondary) >> notice.rows == 0).then_some(notice);
        }
        match mode {
            "0" | "1" => (),
            _ => return None,
        };
        let mut text = [0; 150];
        let mut len = 0;
        for c in parts.next()?.chars() {
            *text.get_mut(len)? = glyph_id(c)?;
            len += 1;
        }
        let mut rest = text[..len].trim_ascii();
        if rest.is_empty() {
            return None;
        }
        for (i, line) in notice.lines.iter_mut().enumerate() {
            let mut end = rest.len().min(WIDTH);
            if rest.len() > WIDTH
                && rest[WIDTH] != b' '
                && let Some(split) = rest[..WIDTH].iter().rposition(|c| *c == b' ')
                && rest.len() - split - 1 <= (ROWS - i - 1) * WIDTH
            {
                end = split;
            }
            line[..end].copy_from_slice(&rest[..end]);
            notice.rows += 1;
            rest = rest[end..].trim_ascii_start();
            if rest.is_empty() {
                return Some(notice);
            }
        }
        None
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Overlay {
    pub id: u32,
    pub count: u8,
    pub message: Option<Notice>,
}

impl Overlay {
    pub fn stamp(&self) -> (u32, u8, bool, bool, u8) {
        (
            self.id,
            self.count,
            self.message.is_some(),
            self.message.is_some_and(|m| m.turning),
            self.message.map_or(0, |m| m.page),
        )
    }

    pub const EMPTY: Self = Self {
        id: 0,
        count: 0,
        message: None,
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Empty,
    Showing,
    Blocked,
    Ready,
    Badge,
    Open,
    Later,
    Next,
    Prev,
    Read,
    Expired,
}

impl Phase {
    fn name(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Showing => "showing",
            Self::Blocked => "blocked",
            Self::Ready => "ready",
            Self::Badge => "badge",
            Self::Open => "open",
            Self::Later => "later",
            Self::Next => "next",
            Self::Prev => "prev",
            Self::Read => "read",
            Self::Expired => "expired",
        }
    }
}

pub struct Status {
    pub cached: usize,
    pub page: u8,
    pub id: u32,
    pub status: &'static str,
    pub remaining_ms: u32,
}

#[derive(Default)]
pub struct Touch {
    held: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Contact {
    Down(u16, u16),
    Move(u16, u16),
    Up,
    Cancel,
}

impl Touch {
    pub fn needs_poll(&self) -> bool {
        self.held
    }

    pub fn sample(&mut self, data: [u8; 8]) -> Contact {
        if data[1] == 0 || data[2] >> 6 == 1 {
            self.held = false;
            return Contact::Up;
        }
        let axis = |a: u8, b: u8| u16::from_be_bytes([a & 15, b]);
        let (x, y) = (axis(data[2], data[3]), axis(data[4], data[5]));
        if data[1] != 1 || data[2] >> 6 == 3 || x >= 320 || y >= 480 {
            self.held = true;
            return Contact::Cancel;
        }
        if core::mem::replace(&mut self.held, true) {
            Contact::Move(x, y)
        } else {
            Contact::Down(x, y)
        }
    }
}

pub struct Presentation {
    cache: [Option<Notice>; 2],
    page: u8,
    view: Overlay,
    phase: Phase,
    blocked: bool,
    reopen: bool,
    remaining: u32,
    since: u64,
}

impl Default for Presentation {
    fn default() -> Self {
        Self::new()
    }
}

impl Presentation {
    pub const fn new() -> Self {
        Self {
            cache: [None; 2],
            page: 0,
            view: Overlay::EMPTY,
            phase: Phase::Empty,
            blocked: false,
            reopen: false,
            remaining: 0,
            since: 0,
        }
    }

    fn hide(&mut self, phase: Phase) {
        self.cache = [None; 2];
        self.view.message = None;
        self.phase = phase;
    }

    pub fn wait_ms(&self, now: u64) -> u64 {
        if self.showing() {
            u64::from(self.remaining).saturating_sub(now.saturating_sub(self.since))
        } else {
            u64::MAX
        }
    }

    fn tick(&mut self, now: u64) {
        if self.showing() {
            self.remaining = self.wait_ms(now) as u32;
            self.since = now;
            if self.remaining == 0 {
                if !self.view.message.is_some_and(|m| m.require_ack) {
                    self.view.count = self.view.count.saturating_sub(1);
                }
                self.hide(Phase::Expired);
            }
        }
    }

    pub fn command(&mut self, body: &str, now: u64) -> Option<Status> {
        self.tick(now);
        match body {
            "?" => {}
            prefetch if prefetch.starts_with('+') => {
                let (id, rest) = prefetch[1..].split_once('|')?;
                if id.parse::<u32>().ok()? == self.view.id
                    && self.phase == Phase::Showing
                    && let Some(current) = self.view.message
                    && current.navigate
                {
                    let page = Notice::parse(rest)?;
                    if page.page.abs_diff(current.page) == 1
                        && page.total == current.total
                        && page.require_ack == current.require_ack
                        && page.navigate
                        && page.snooze == current.snooze
                        && page.indicator == current.indicator
                        && !self.cache.iter().flatten().any(|v| v.page == page.page)
                        && let Some(slot) = self
                            .cache
                            .iter_mut()
                            .find(|s| s.is_none_or(|v| v.page.abs_diff(current.page) != 1))
                    {
                        *slot = Some(page);
                    }
                }
            }
            "0" => {
                self.cache = [None; 2];
                self.page = 0;
                self.reopen = false;
                self.view = Overlay::EMPTY;
                self.remaining = 0;
                self.phase = Phase::Empty;
            }
            _ => {
                let mut fields = body.splitn(3, '|');
                let id = fields.next()?.parse::<u32>().ok()?;
                let count = fields.next()?.parse::<u8>().ok()?;
                let rest = fields.next()?;
                if id == 0 || !(1..=4).contains(&count) {
                    return None;
                }
                let item = if rest == "0|0|" {
                    None
                } else {
                    Some(Notice::parse(rest)?)
                };
                if id != self.view.id || self.phase == Phase::Ready {
                    let resume = id == self.view.id;
                    self.cache = [None; 2];
                    self.page = item.map_or(0, |v| v.page);
                    self.view = Overlay {
                        id,
                        count,
                        message: None,
                    };
                    let reopen = core::mem::take(&mut self.reopen);
                    if let Some(item) = item {
                        self.remaining = if resume {
                            self.remaining.min(item.duration_ms)
                        } else {
                            item.duration_ms
                        };
                        if self.blocked {
                            self.phase = Phase::Blocked;
                        } else {
                            self.view.message = Some(item);
                            self.phase = Phase::Showing;
                            self.since = now;
                        }
                    } else {
                        self.phase = if reopen { Phase::Open } else { Phase::Badge };
                        self.remaining = 0;
                    }
                } else if matches!(self.phase, Phase::Showing | Phase::Badge | Phase::Blocked) {
                    self.view.count = count;
                }
            }
        }
        Some(Status {
            cached: self
                .cache
                .iter()
                .flatten()
                .filter(|v| v.page.abs_diff(self.page) == 1)
                .count(),
            page: self.page,
            id: self.view.id,
            status: self.phase.name(),
            remaining_ms: self.remaining,
        })
    }

    pub fn update(&mut self, now: u64, blocked: bool) -> Overlay {
        self.tick(now);
        self.blocked = blocked;
        if blocked && (self.phase == Phase::Ready || self.showing()) {
            self.hide(Phase::Blocked);
        } else if !blocked && self.phase == Phase::Blocked {
            self.phase = Phase::Ready;
        }
        self.view
    }

    pub fn showing(&self) -> bool {
        self.view.message.is_some()
    }

    pub fn watching_touch(&self) -> bool {
        self.view.count > 0
    }

    pub fn poll_interval(&self, held: bool) -> Option<u64> {
        if self.showing() {
            Some(12)
        } else if held {
            Some(25)
        } else if self.phase == Phase::Badge {
            Some(100)
        } else {
            None
        }
    }

    pub fn tap(&mut self, raw_x: u16, raw_y: u16) -> bool {
        if self.view.count == 0 || raw_x >= 320 || raw_y >= 480 {
            return false;
        }
        let (x, y) = (raw_y, 319 - raw_x);
        if let Some(msg) = self.view.message.as_mut() {
            if msg.navigate && !msg.turning && (48..202).contains(&y) {
                let (target, phase) = match x {
                    180..324 if msg.page > 1 => (msg.page - 1, Phase::Prev),
                    324..468 if msg.page < msg.total => (msg.page + 1, Phase::Next),
                    _ => return true,
                };
                if let Some(page) = self.cache.iter_mut().flatten().find(|p| p.page == target) {
                    core::mem::swap(msg, page);
                    self.page = target;
                } else {
                    msg.turning = true;
                    self.phase = phase;
                }
            } else if (202..260).contains(&y) && (308..468).contains(&x) {
                self.view.count -= 1;
                self.hide(Phase::Read);
            } else if msg.snooze && (202..260).contains(&y) && (180..308).contains(&x) {
                self.hide(Phase::Later);
            }
            return (40..264).contains(&y);
        }
        if (178..=238).contains(&x) && (40..=96).contains(&y) {
            match self.phase {
                Phase::Badge => self.phase = Phase::Open,
                Phase::Expired | Phase::Read | Phase::Later => self.reopen = true,
                _ => {}
            }
            return true;
        }
        false
    }
}
