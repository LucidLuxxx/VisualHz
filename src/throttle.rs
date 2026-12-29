//! Keeps a high polling rate mouse from starving window repaints.
//!
//! Windows hands out `WM_PAINT` only when no input is waiting. At 8000 Hz, mouse
//! moves can keep arriving fast enough to hold frames back. The UI only needs the
//! pointer for hover and clicks, so most moves are dropped, and each one passed on
//! also forces a repaint. Raw Input capture runs on its own thread and is unaffected.

use std::time::{Duration, Instant};

/// Shortest time between two mouse moves passed on to the UI.
const INTERVAL: Duration = Duration::from_millis(4);

#[derive(Default)]
pub struct MoveThrottle {
    last_passed: Option<Instant>,
}

impl MoveThrottle {
    /// True if a mouse move arriving at `now` should be dropped.
    pub fn should_drop(&mut self, now: Instant) -> bool {
        if self
            .last_passed
            .is_some_and(|last| now.saturating_duration_since(last) < INTERVAL)
        {
            return true;
        }
        self.last_passed = Some(now);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_one_move_per_interval() {
        let start = Instant::now();
        let mut throttle = MoveThrottle::default();
        let passed = (0..8000)
            .filter(|i| !throttle.should_drop(start + Duration::from_micros(125 * i)))
            .count();
        assert_eq!(passed, 250);
    }
}
