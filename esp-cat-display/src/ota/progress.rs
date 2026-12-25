#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Progress {
    pub percent: u8,
    pub seconds: Option<u16>,
}

impl Progress {
    pub const REBOOT: Self = Self {
        percent: 100,
        seconds: None,
    };
}

#[derive(Default)]
pub struct Throughput {
    at_ms: u64,
    bytes: usize,
    rate: u64,
}

impl Throughput {
    pub fn sample(&mut self, elapsed_ms: u64, written: usize, total: usize) -> Progress {
        let span = elapsed_ms.saturating_sub(self.at_ms);
        let done = written.min(total);
        if span >= 2000 {
            let recent = done.saturating_sub(self.bytes) as u64 * 1000 / span;
            self.rate = if self.rate == 0 {
                recent
            } else {
                (self.rate + recent) / 2
            };
            self.at_ms = elapsed_ms;
            self.bytes = done;
        }
        let remaining = (total - done) as u64;
        Progress {
            percent: (100 * done / total.max(1)).min(99) as u8,
            seconds: (self.rate != 0 && remaining > 0)
                .then(|| remaining.div_ceil(self.rate))
                .filter(|&s| s <= 999)
                .map(|s| s as u16),
        }
    }
}

#[test]
fn estimate_warms_up_tracks_throughput_and_waits_for_verification() {
    let mut meter = Throughput::default();
    assert_eq!(meter.sample(1200, 1000, 20000).seconds, None);
    assert_eq!(meter.sample(2000, 4000, 20000).seconds, Some(8));
    assert_eq!(meter.sample(4000, 5000, 20000).seconds, Some(12));
    assert_eq!(meter.sample(6000, 10500, 20000).seconds, Some(5));
    assert_eq!(
        meter.sample(6200, 20000, 20000),
        Progress {
            percent: 99,
            seconds: None
        }
    );
}
