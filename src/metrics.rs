use hdrhistogram::Histogram;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MAX_VALUE: u64 = 3_600_000_000;
const SIGFIG: u8 = 3;

#[derive(Debug, Clone)]
pub struct StatsSnapshot {
    pub count: u64,
    pub min: u64,
    pub max: u64,
    pub mean: f64,
    pub p50: u64,
    pub p90: u64,
    pub p99: u64,
}

impl Default for StatsSnapshot {
    fn default() -> Self {
        Self {
            count: 0,
            min: 0,
            max: 0,
            mean: 0.0,
            p50: 0,
            p90: 0,
            p99: 0,
        }
    }
}

pub struct WindowHistogram {
    window_secs: usize,
    buckets: VecDeque<Histogram<u64>>,
    current_bucket: Histogram<u64>,
    last_rotate: Instant,
    rotate_interval: Duration,
}

impl WindowHistogram {
    pub fn new(window_secs: usize) -> Self {
        let buckets = VecDeque::with_capacity(window_secs);
        let current_bucket = Histogram::<u64>::new_with_bounds(1, MAX_VALUE, SIGFIG)
            .expect("Failed to create histogram");

        Self {
            window_secs,
            buckets,
            current_bucket,
            last_rotate: Instant::now(),
            rotate_interval: Duration::from_secs(1),
        }
    }

    pub fn add_value(&mut self, value: u64) {
        let clamped = value.clamp(1, MAX_VALUE);
        let _ = self.current_bucket.record(clamped);
    }

    /// Rotate buckets based on elapsed wall-clock time.
    pub fn maybe_rotate(&mut self) {
        let now = Instant::now();
        while now.duration_since(self.last_rotate) >= self.rotate_interval {
            let next_rotate = self.last_rotate + self.rotate_interval;
            self.rotate_at(next_rotate);
        }
    }

    /// Force a single bucket rotation immediately.
    #[allow(dead_code)]
    pub fn rotate(&mut self) {
        self.rotate_at(Instant::now());
    }

    fn rotate_at(&mut self, rotate_at: Instant) {
        let finished_bucket = std::mem::replace(
            &mut self.current_bucket,
            Histogram::<u64>::new_with_bounds(1, MAX_VALUE, SIGFIG)
                .expect("Failed to create histogram"),
        );

        self.buckets.push_back(finished_bucket);

        while self.buckets.len() > self.window_secs {
            self.buckets.pop_front();
        }

        self.last_rotate = rotate_at;
    }

    pub fn snapshot(&self) -> StatsSnapshot {
        let mut merged = Histogram::<u64>::new_with_bounds(1, MAX_VALUE, SIGFIG)
            .expect("Failed to create histogram");

        for bucket in &self.buckets {
            merged.add(bucket).ok();
        }
        merged.add(&self.current_bucket).ok();

        if merged.len() == 0 {
            return StatsSnapshot::default();
        }

        StatsSnapshot {
            count: merged.len(),
            min: merged.min(),
            max: merged.max(),
            mean: merged.mean(),
            p50: merged.value_at_quantile(0.50),
            p90: merged.value_at_quantile(0.90),
            p99: merged.value_at_quantile(0.99),
        }
    }

    #[cfg(test)]
    pub fn reset(&mut self) {
        self.buckets.clear();
        self.current_bucket.reset();
        self.last_rotate = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_single_value() {
        let mut wh = WindowHistogram::new(10);
        wh.add_value(100);
        let snap = wh.snapshot();
        assert_eq!(snap.count, 1);
        assert_eq!(snap.min, 100);
        assert_eq!(snap.max, 100);
    }

    #[test]
    fn test_percentiles() {
        let mut wh = WindowHistogram::new(10);
        for i in 1..=100 {
            wh.add_value(i);
        }
        let snap = wh.snapshot();
        assert_eq!(snap.count, 100);
        assert!(snap.p50 >= 49 && snap.p50 <= 51);
        assert!(snap.p90 >= 89 && snap.p90 <= 91);
        assert!(snap.p99 >= 98 && snap.p99 <= 100);
    }

    #[test]
    fn test_clamp_large_value() {
        let mut wh = WindowHistogram::new(10);
        wh.add_value(u64::MAX);
        let snap = wh.snapshot();
        assert_eq!(snap.count, 1);
        let tolerance = (MAX_VALUE as f64 * 0.001) as u64;
        assert!(snap.max >= MAX_VALUE - tolerance && snap.max <= MAX_VALUE + tolerance);
    }

    #[test]
    fn test_rotate_evicts_old_buckets() {
        let mut wh = WindowHistogram::new(2);

        wh.add_value(10);
        wh.rotate();

        wh.add_value(20);
        wh.rotate();

        wh.add_value(30);
        wh.rotate();

        let snap = wh.snapshot();
        assert_eq!(snap.count, 2);
        assert_eq!(snap.min, 20);
        assert_eq!(snap.max, 30);
    }

    #[test]
    fn test_empty_snapshot() {
        let wh = WindowHistogram::new(10);
        let snap = wh.snapshot();
        assert_eq!(snap.count, 0);
        assert_eq!(snap.mean, 0.0);
    }

    #[test]
    fn test_manual_rotate_keeps_timing_consistent() {
        let mut wh = WindowHistogram::new(2);

        wh.add_value(10);
        wh.rotate();
        std::thread::sleep(Duration::from_millis(300));

        wh.add_value(20);
        wh.maybe_rotate();

        let snap = wh.snapshot();
        assert_eq!(snap.count, 2);
        assert_eq!(snap.min, 10);
        assert_eq!(snap.max, 20);
    }

    #[test]
    fn test_reset() {
        let mut wh = WindowHistogram::new(10);
        wh.add_value(100);
        wh.rotate();
        wh.add_value(200);

        wh.reset();
        let snap = wh.snapshot();
        assert_eq!(snap.count, 0);
    }
}
