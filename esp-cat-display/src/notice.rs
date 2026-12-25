pub const WIDTH: usize = 21;
pub const ROWS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Notice {
    pub lines: [[u8; WIDTH]; ROWS],
    pub rows: u8,
    pub require_ack: bool,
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
        let require_ack = match parts.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        let mut text = [0; 150];
        let mut len = 0;
        for c in parts.next()?.chars() {
            *text.get_mut(len)? = match c {
                ' '..='~' | 'ä' | 'ö' | 'ü' | 'Ä' | 'Ö' | 'Ü' | 'ß' | '°' => c as u8,
                '€' => 128,
                _ => return None,
            };
            len += 1;
        }
        let mut rest = text[..len].trim_ascii();
        if rest.is_empty() {
            return None;
        }
        let mut notice = Self {
            lines: [[b' '; WIDTH]; ROWS],
            rows: 0,
            require_ack,
            duration_ms: millis,
        };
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
            Self::Read => "read",
            Self::Expired => "expired",
        }
    }
}

pub struct Status {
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
            view: Overlay::EMPTY,
            phase: Phase::Empty,
            blocked: false,
            reopen: false,
            remaining: 0,
            since: 0,
        }
    }

    fn hide(&mut self, phase: Phase) {
        self.view.message = None;
        self.phase = phase;
    }

    pub fn wait_ms(&self, now: u64) -> u64 {
        if self.phase == Phase::Showing {
            u64::from(self.remaining).saturating_sub(now.saturating_sub(self.since))
        } else {
            u64::MAX
        }
    }

    fn tick(&mut self, now: u64) {
        if self.phase == Phase::Showing {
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
            "0" => {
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
            id: self.view.id,
            status: self.phase.name(),
            remaining_ms: self.remaining,
        })
    }

    pub fn update(&mut self, now: u64, blocked: bool) -> Overlay {
        self.tick(now);
        self.blocked = blocked;
        if blocked && matches!(self.phase, Phase::Ready | Phase::Showing) {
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

    pub fn tap(&mut self, raw_x: u16, raw_y: u16) -> bool {
        if self.view.count == 0 || raw_x >= 320 || raw_y >= 480 {
            return false;
        }
        let (x, y) = (raw_y, 319 - raw_x);
        if self.phase == Phase::Showing {
            if (200..=255).contains(&y) && (313..=457).contains(&x) {
                self.view.count -= 1;
                self.hide(Phase::Read);
            } else if (200..=255).contains(&y) && (190..=303).contains(&x) {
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
