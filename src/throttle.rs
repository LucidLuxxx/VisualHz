//! Keeps a high polling rate mouse from starving window repaints.
//!
//! Windows hands out `WM_PAINT` only when no input is waiting. At 8000 Hz, mouse
//! moves can keep arriving fast enough to hold frames back. So the window forces a
//! repaint once per refresh while the mouse moves, and drops most ordinary moves,
//! which the UI only needs for hover and clicks. Raw Input capture runs on its own
//! thread and is unaffected.

use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Throttle {
    last: Option<Instant>,
}

impl Throttle {
    /// True at most once per `interval`.
    pub fn ready(&mut self, now: Instant, interval: Duration) -> bool {
        if self
            .last
            .is_some_and(|last| now.saturating_duration_since(last) < interval)
        {
            return false;
        }
        self.last = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_once_per_interval() {
        let start = Instant::now();
        let mut throttle = Throttle::default();
        let ready = (0..8000)
            .filter(|i| {
                let now = start + Duration::from_micros(125 * i);
                throttle.ready(now, Duration::from_millis(4))
            })
            .count();
        assert_eq!(ready, 250);
    }
}
