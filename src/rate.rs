//! Averaged and peak polling rate.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// A longer gap means the mouse stopped, so it is left out of the average.
const IDLE_GAP: Duration = Duration::from_millis(50);
/// Length of movement that is averaged.
const WINDOW: Duration = Duration::from_millis(200);
/// Least movement needed before a rate is shown.
const MIN_WINDOW: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct RateTracker {
    intervals: VecDeque<Duration>,
    total: Duration,
    last: Option<Instant>,
    peak: f64,
}

impl RateTracker {
    /// Adds one report.
    pub fn add(&mut self, time: Instant) {
        if let Some(last) = self.last {
            let gap = time.saturating_duration_since(last);
            if gap > IDLE_GAP {
                self.intervals.clear();
                self.total = Duration::ZERO;
            } else {
                self.intervals.push_back(gap);
                self.total += gap;
                while self.total > WINDOW && self.intervals.len() > 1 {
                    if let Some(old) = self.intervals.pop_front() {
                        self.total -= old;
                    }
                }
            }
        }
        self.last = Some(time);
        if let Some(hz) = self.average() {
            self.peak = self.peak.max(hz);
        }
    }

    fn average(&self) -> Option<f64> {
        (self.total >= MIN_WINDOW).then_some(self.intervals.len() as f64 / self.total.as_secs_f64())
    }

    /// The averaged rate, or None while the mouse is idle.
    pub fn current(&self, now: Instant) -> Option<f64> {
        let last = self.last?;
        if now.saturating_duration_since(last) > IDLE_GAP {
            return None;
        }
        self.average()
    }

    /// Forgets recent reports but keeps the peak. Used after unfreezing.
    #[allow(dead_code)]
    pub fn restart(&mut self) {
        self.intervals.clear();
        self.total = Duration::ZERO;
        self.last = None;
    }

    pub fn peak(&self) -> f64 {
        self.peak
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(tracker: &mut RateTracker, start: Instant, step_us: u64, count: u64) -> Instant {
        let mut time = start;
        for i in 0..count {
            time = start + Duration::from_micros(step_us * i);
            tracker.add(time);
        }
        time
    }

    #[test]
    fn steady_1000_hz() {
        let mut tracker = RateTracker::default();
        let end = feed(&mut tracker, Instant::now(), 1000, 500);
        let hz = tracker.current(end).unwrap();
        assert!((hz - 1000.0).abs() < 1.0, "{hz}");
    }

    #[test]
    fn steady_8000_hz() {
        let mut tracker = RateTracker::default();
        let end = feed(&mut tracker, Instant::now(), 125, 4000);
        let hz = tracker.current(end).unwrap();
        assert!((hz - 8000.0).abs() < 1.0, "{hz}");
    }

    #[test]
    fn idle_gap_is_ignored() {
        let mut tracker = RateTracker::default();
        let end = feed(&mut tracker, Instant::now(), 1000, 300);
        let end = feed(&mut tracker, end + Duration::from_secs(2), 1000, 300);
        let hz = tracker.current(end).unwrap();
        assert!((hz - 1000.0).abs() < 1.0, "{hz}");
        assert!(tracker.current(end + Duration::from_secs(1)).is_none());
    }

    #[test]
    fn short_burst_makes_no_peak() {
        let mut tracker = RateTracker::default();
        feed(&mut tracker, Instant::now(), 1, 50);
        assert_eq!(tracker.peak(), 0.0);
    }
}
