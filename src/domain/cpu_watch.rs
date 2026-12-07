//! The processor rule of the status light (spec A): above 85 % for more than 10 seconds in a row.

const HIGH_CPU_PERCENT: f32 = 85.0;
const SUSTAINED_MS: u64 = 10_000;

/// Remembers since when the processor has been high. It is fed every refresh.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CpuWatch {
    high_since_ms: Option<u64>,
}

impl CpuWatch {
    /// Takes the processor of this refresh and says whether it has been high long enough.
    pub fn is_sustained_high(&mut self, cpu_percent: f32, now_ms: u64) -> bool {
        if cpu_percent <= HIGH_CPU_PERCENT {
            self.high_since_ms = None;
            return false;
        }
        let since_ms = *self.high_since_ms.get_or_insert(now_ms);
        now_ms.saturating_sub(since_ms) > SUSTAINED_MS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_counts_after_ten_seconds_above_85() {
        let mut watch = CpuWatch::default();
        assert!(!watch.is_sustained_high(90.0, 0));
        assert!(!watch.is_sustained_high(95.0, 10_000));
        assert!(watch.is_sustained_high(92.0, 10_001));
    }

    #[test]
    fn a_dip_starts_the_count_again() {
        let mut watch = CpuWatch::default();
        watch.is_sustained_high(90.0, 0);
        assert!(!watch.is_sustained_high(60.0, 6_000));
        assert!(!watch.is_sustained_high(90.0, 12_000));
        assert!(!watch.is_sustained_high(90.0, 20_000));
        assert!(watch.is_sustained_high(90.0, 22_001));
    }

    #[test]
    fn exactly_85_is_not_high() {
        let mut watch = CpuWatch::default();
        watch.is_sustained_high(85.0, 0);
        assert!(!watch.is_sustained_high(85.0, 60_000));
    }
}
