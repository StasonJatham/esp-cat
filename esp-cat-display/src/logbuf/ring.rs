use core::cell::RefCell;
use core::fmt::{self, Write};
#[cfg(not(feature = "firmware"))]
use core::sync::atomic::{AtomicU32, Ordering};
use critical_section::Mutex;

use super::{CAPACITY, Entry, Level, MSG_LEN};

struct Ring {
    entries: [Entry; CAPACITY],
    head: usize,
    len: usize,
    seq: u32,
}

impl Ring {
    const fn new() -> Self {
        Self {
            entries: [Entry::EMPTY; CAPACITY],
            head: 0,
            len: 0,
            seq: 0,
        }
    }
}

struct Lock<T>(Mutex<RefCell<T>>);
impl<T> Lock<T> {
    const fn new(value: T) -> Self {
        Self(Mutex::new(RefCell::new(value)))
    }

    fn lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        critical_section::with(|cs| f(&mut self.0.borrow_ref_mut(cs)))
    }

    fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        critical_section::with(|cs| f(&self.0.borrow_ref(cs)))
    }
}

static RING: Lock<Ring> = Lock::new(Ring::new());

struct Clock {
    wall_base_ms: u64,
    wall_ref_ms: u64,
}
static CLOCK: Lock<Clock> = Lock::new(Clock {
    wall_base_ms: 0,
    wall_ref_ms: 0,
});

#[cfg(feature = "firmware")]
fn now_ms() -> u64 {
    embassy_time::Instant::now().as_millis()
}

#[cfg(not(feature = "firmware"))]
static TEST_NOW_MS: AtomicU32 = AtomicU32::new(0);

#[cfg(not(feature = "firmware"))]
fn now_ms() -> u64 {
    TEST_NOW_MS.load(Ordering::Relaxed) as u64
}

#[cfg(not(feature = "firmware"))]
pub fn set_test_now(ms: u64) {
    TEST_NOW_MS.store(ms as u32, Ordering::Relaxed);
}

pub fn set_wall_ms(wall: Option<u64>) {
    let now = now_ms();
    CLOCK.lock(|clock| {
        let Some(wall) = wall else {
            clock.wall_base_ms = 0;
            return;
        };
        if clock.wall_base_ms != 0 {
            let current = clock
                .wall_base_ms
                .saturating_add(now.saturating_sub(clock.wall_ref_ms));
            if current.abs_diff(wall) < 1_500 {
                return;
            }
        }
        clock.wall_ref_ms = now;
        clock.wall_base_ms = wall;
    });
}

fn wall_ms_at(now: u64) -> Option<u64> {
    CLOCK.with(|clock| {
        if clock.wall_base_ms == 0 {
            None
        } else {
            Some(
                clock
                    .wall_base_ms
                    .saturating_add(now.saturating_sub(clock.wall_ref_ms)),
            )
        }
    })
}

pub(super) fn format_msg(msg: &mut [u8; MSG_LEN], args: fmt::Arguments<'_>) -> u8 {
    struct Writer<'a> {
        buf: &'a mut [u8],
        len: usize,
    }
    impl Write for Writer<'_> {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            for ch in s.chars() {
                let mut utf8 = [0u8; 4];
                let bytes = ch.encode_utf8(&mut utf8).as_bytes();
                if self.len + bytes.len() > self.buf.len() {
                    return Err(fmt::Error);
                }
                self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
                self.len += bytes.len();
            }
            Ok(())
        }
    }
    let mut writer = Writer { buf: msg, len: 0 };
    match fmt::write(&mut writer, args) {
        Ok(()) | Err(fmt::Error) => writer.len as u8,
    }
}

pub fn log(level: Level, args: fmt::Arguments<'_>) {
    let mut msg = [0u8; MSG_LEN];
    let len = format_msg(&mut msg, args);
    let uptime_ms = now_ms();
    let wall_ms = wall_ms_at(uptime_ms).unwrap_or(0);
    RING.lock(|ring| {
        ring.seq = ring.seq.wrapping_add(1);
        let slot = ring.head;
        ring.entries[slot] = Entry {
            seq: ring.seq,
            uptime_ms,
            wall_ms,
            level,
            len,
            msg,
        };
        ring.head = (ring.head + 1) % CAPACITY;
        ring.len = (ring.len + 1).min(CAPACITY);
    });
}

pub fn count() -> usize {
    RING.with(|ring| ring.len)
}

pub fn entry_at(i: usize) -> Option<Entry> {
    RING.with(|ring| {
        if i >= ring.len {
            return None;
        }
        let start = (ring.head + CAPACITY - ring.len) % CAPACITY;
        Some(ring.entries[(start + i) % CAPACITY])
    })
}

pub fn window() -> (u32, usize) {
    RING.with(|ring| {
        if ring.len == 0 {
            (ring.seq.wrapping_add(1), 0)
        } else {
            (ring.seq.wrapping_sub(ring.len as u32 - 1), ring.len)
        }
    })
}

pub fn entry_by_seq(seq: u32) -> Option<Entry> {
    RING.with(|ring| {
        if ring.len == 0 {
            return None;
        }
        let oldest = ring.seq.wrapping_sub(ring.len as u32 - 1);
        let offset = seq.wrapping_sub(oldest) as usize;
        if offset >= ring.len {
            return None;
        }
        let start = (ring.head + CAPACITY - ring.len) % CAPACITY;
        let entry = ring.entries[(start + offset) % CAPACITY];
        (entry.seq == seq).then_some(entry)
    })
}

pub fn clear() {
    RING.lock(|ring| {
        *ring = Ring::new();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logbuf::passes;

    fn repeated(unit: &str, n: usize) -> String {
        let mut s = String::new();
        for _ in 0..n {
            s.push_str(unit);
        }
        s
    }

    #[test]
    fn truncation_stops_at_utf8_boundary() {
        let text = format!("ab{}ZZZ", repeated("€", 24));
        let mut msg = [0u8; MSG_LEN];
        let len = format_msg(&mut msg, format_args!("{}", text));
        assert_eq!(len as usize, 71);
        let got = core::str::from_utf8(&msg[..len as usize]).unwrap();
        assert_eq!(got, format!("ab{}", repeated("€", 23)));

        let mut msg = [0u8; MSG_LEN];
        let text = format!("a{}", repeated("😀", 20));
        let len = format_msg(&mut msg, format_args!("{}", text));
        assert_eq!(len as usize, 69);
        assert_eq!(
            core::str::from_utf8(&msg[..len as usize]).unwrap(),
            format!("a{}", repeated("😀", 17))
        );
    }

    #[test]
    fn wall_clock_resyncs_only_beyond_1500ms() {
        set_wall_ms(None);
        set_test_now(1_000);
        let base = 1_700_000_000_000u64;
        set_wall_ms(Some(base));
        set_test_now(2_000);
        set_wall_ms(Some(base + 1000 + 1_499));
        assert_eq!(wall_ms_at(2_000), Some(base + 1_000));
        set_wall_ms(Some(base + 1000 + 1_500));
        assert_eq!(wall_ms_at(2_000), Some(base + 2_500));
        set_wall_ms(Some(base + 2_500 - 1_400));
        assert_eq!(wall_ms_at(2_000), Some(base + 2_500));
        set_wall_ms(None);
        assert_eq!(wall_ms_at(2_000), None);
    }

    #[test]
    fn ring_wrap_clear_and_level_filter() {
        clear();
        log(Level::Info, format_args!("one"));
        log(Level::Warn, format_args!("two"));
        log(Level::Debug, format_args!("three"));
        assert_eq!(count(), 3);
        assert_eq!(entry_at(0).unwrap().message(), "one");
        assert_eq!(entry_at(1).unwrap().level, Level::Warn);
        assert_eq!(entry_at(2).unwrap().level, Level::Debug);
        assert!(entry_at(3).is_none());
        clear();
        assert_eq!(count(), 0);
        assert!(entry_at(0).is_none());
        for i in 0..40 {
            let level = if i % 2 == 0 {
                Level::Warn
            } else {
                Level::Debug
            };
            log(level, format_args!("fill {i}"));
        }
        assert_eq!(count(), CAPACITY);
        assert_eq!(entry_at(0).unwrap().message(), "fill 8");
        assert_eq!(entry_at(CAPACITY - 1).unwrap().message(), "fill 39");
        assert!(entry_at(CAPACITY).is_none());

        let kept: usize = (0..count())
            .filter(|&i| passes(entry_at(i).unwrap().level, Level::Warn))
            .count();
        assert_eq!(kept, CAPACITY / 2);

        assert_eq!(window(), (9, CAPACITY));
        assert!(entry_by_seq(8).is_none());
        for seq in 9..=40u32 {
            let entry = entry_by_seq(seq).expect("live entry");
            assert_eq!(entry.seq, seq);
            assert_eq!(entry.message(), format!("fill {}", seq - 1));
        }
        assert!(entry_by_seq(41).is_none());

        clear();
        assert_eq!(window(), (1, 0));
        assert!(entry_by_seq(0).is_none());

        RING.lock(|ring| ring.seq = u32::MAX - 1);
        for i in 0..35u32 {
            log(Level::Info, format_args!("wrap {i}"));
        }

        assert_eq!(window(), (2, CAPACITY));
        assert!(entry_by_seq(1).is_none());
        for seq in 2..=33u32 {
            assert_eq!(entry_by_seq(seq).unwrap().seq, seq);
        }
        assert!(entry_by_seq(34).is_none());

        clear();
        RING.lock(|ring| ring.seq = 3);
        for i in 0..CAPACITY as u32 + 2 {
            log(Level::Info, format_args!("edge {i}"))
        }
        assert_eq!(window(), (6, CAPACITY));
        assert!(entry_by_seq(5).is_none());
        assert_eq!(entry_by_seq(6).unwrap().message(), "edge 2");
        assert_eq!(entry_by_seq(37).unwrap().message(), "edge 33");
        clear();
    }
}
