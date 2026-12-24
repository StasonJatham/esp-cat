pub(super) fn duration(seconds: u32) -> [u8; 8] {
    let t = seconds.min(359999);
    let pair = |v: u32| [b'0' + (v / 10) as u8, b'0' + (v % 10) as u8];
    let [a, b] = pair(t / 3600);
    let [c, d] = pair(t / 60 % 60);
    let [e, f] = pair(t % 60);
    [a, b, b':', c, d, b':', e, f]
}

#[derive(Default)]
pub struct Timer {
    base: u32,
    at: u64,
}

impl Timer {
    pub fn sync(&mut self, d: &mut Data, now: u64) {
        if !d.active {
            *self = Self::default();
            return;
        }
        if self.at == 0 || d.elapsed > self.seconds(now) {
            self.base = d.elapsed;
            self.at = now;
        }
        self.tick(d, now);
    }
    fn seconds(&self, now: u64) -> u32 {
        self.base
            .saturating_add((now.saturating_sub(self.at) / 1000) as u32)
    }
    pub fn next_frame_ms(&self, now: u64) -> u64 {
        1000 - (now.saturating_sub(self.at) % 1000)
    }
    pub fn tick(&mut self, d: &mut Data, now: u64) {
        d.elapsed = self.seconds(now);
        d.range[..8].copy_from_slice(&duration(d.elapsed));
    }
}

use super::Data;

#[test]
fn overlapping_sources() {
    let mut timer = Timer::default();
    let mut read = |mode: &str, session: &str, ms| {
        let mut d=super::parse(&format!("POST /21/{mode}/42/181923122026/below_horizon/34/3/disabled/{session}/69 HTTP/1.1\r\nX-Panel-Key: k\r\n"),"k").unwrap().0;
        timer.sync(&mut d, ms);
        d
    };
    assert_eq!(&read("off", "s3599", 100).range[..8], b"00:59:59");
    assert_eq!(&read("on", "s3600", 1100).range[..8], b"01:00:00");
    assert_eq!(&read("on", "s2", 3100).range[..8], b"01:00:02");
    assert!(!read("off", "-", 4100).active);
    assert_eq!(&read("on", "s7", 5100).range[..8], b"00:00:07");
}
