//! App time that stands still while frozen.

use std::time::{Duration, Instant};

pub struct Clock {
    start: Instant,
    paused: Duration,
    frozen_at: Option<Instant>,
}

impl Clock {
    pub fn new(start: Instant) -> Self {
        Self {
            start,
            paused: Duration::ZERO,
            frozen_at: None,
        }
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen_at.is_some()
    }

    pub fn toggle(&mut self, at: Instant) {
        match self.frozen_at.take() {
            Some(since) => self.paused += at.saturating_duration_since(since),
            None => self.frozen_at = Some(at),
        }
    }

    /// Seconds since start, not counting frozen time.
    pub fn seconds(&self, at: Instant) -> f64 {
        let at = self.frozen_at.unwrap_or(at);
        at.saturating_duration_since(self.start)
            .saturating_sub(self.paused)
            .as_secs_f64()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_time_does_not_count() {
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        let mut clock = Clock::new(start);
        clock.toggle(at(1));
        assert!(clock.is_frozen());
        assert_eq!(clock.seconds(at(5)), 1.0);
        clock.toggle(at(5));
        assert_eq!(clock.seconds(at(6)), 2.0);
    }
}
