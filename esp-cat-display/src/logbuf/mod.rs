mod json;
mod ring;

pub use json::{Buf, OTLP_HEAD, OTLP_TAIL, write_record};
pub use ring::{clear, count, entry_at, entry_by_seq, log, set_wall_ms, window};

#[cfg(not(feature = "firmware"))]
pub use ring::set_test_now;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Level {
    Error = 1,
    Warn = 2,
    Info = 3,
    Debug = 4,
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
        }
    }
    pub fn severity_number(self) -> u8 {
        match self {
            Self::Error => 17,
            Self::Warn => 13,
            Self::Info => 9,
            Self::Debug => 5,
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "error" => Some(Self::Error),
            "warn" | "warning" => Some(Self::Warn),
            "info" => Some(Self::Info),
            "debug" => Some(Self::Debug),
            _ => None,
        }
    }
}

pub fn passes(level: Level, threshold: Level) -> bool {
    level as u8 <= threshold as u8
}

pub const CAPACITY: usize = 32;

pub const MSG_LEN: usize = 72;

#[derive(Clone, Copy)]
pub struct Entry {
    pub seq: u32,
    pub uptime_ms: u64,
    pub wall_ms: u64,
    pub level: Level,
    len: u8,
    msg: [u8; MSG_LEN],
}

impl Entry {
    const EMPTY: Self = Self {
        seq: 0,
        uptime_ms: 0,
        wall_ms: 0,
        level: Level::Info,
        len: 0,
        msg: [0; MSG_LEN],
    };
    pub fn message(&self) -> &str {
        core::str::from_utf8(&self.msg[..self.len as usize]).unwrap_or("?")
    }
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => { $crate::logbuf::log($crate::logbuf::Level::Error, format_args!($($arg)*)) };
}
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => { $crate::logbuf::log($crate::logbuf::Level::Warn, format_args!($($arg)*)) };
}
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => { $crate::logbuf::log($crate::logbuf::Level::Info, format_args!($($arg)*)) };
}
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => { $crate::logbuf::log($crate::logbuf::Level::Debug, format_args!($($arg)*)) };
}
