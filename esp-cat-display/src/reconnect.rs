#[derive(Default)]
pub struct Recovery {
    exponent: u8,
    stalls: u8,
}

pub struct Retry {
    pub delay_ms: u64,
    pub restart: bool,
}

impl Recovery {
    pub fn retry(&mut self, online_secs: u64, stalled: bool, random: u32) -> Retry {
        if online_secs >= 60 {
            *self = Self::default();
        }
        let ceiling = (1000_u64 << self.exponent).min(60_000);
        self.exponent = (self.exponent + 1).min(6);
        self.stalls = if stalled { self.stalls + 1 } else { 0 };
        let restart = self.stalls == 3;
        if restart {
            self.stalls = 0;
        }
        Retry {
            delay_ms: ceiling / 2 + u64::from(random) % (ceiling / 2 + 1),
            restart,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prolonged_outage_backs_off_without_restarting_for_a_missing_ap() {
        let mut policy = Recovery::default();
        for n in 0..1000_u32 {
            let retry = policy.retry(0, false, n.wrapping_mul(123456789));
            let max = (1000_u64 << n.min(6)).min(60_000);
            assert!((max / 2..=max).contains(&retry.delay_ms));
            assert!(!retry.restart);
        }
        assert_eq!(policy.retry(59, false, 0).delay_ms, 30_000);
        assert_eq!(policy.retry(60, false, 0).delay_ms, 500);
        assert_eq!(policy.retry(60, false, 500).delay_ms, 1000);
    }

    #[test]
    fn restart_requires_consecutive_stalls_and_preserves_backoff() {
        let mut policy = Recovery::default();
        for stalled in [true, true, false, true, true] {
            assert!(!policy.retry(0, stalled, 0).restart);
        }
        assert!(policy.retry(0, true, 0).restart);
        assert_eq!(policy.retry(0, true, 0).delay_ms, 30_000);
        assert!(!policy.retry(60, true, 0).restart);
        assert!(!policy.retry(0, true, 0).restart);
    }
}
