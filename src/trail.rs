//! Dots left by mouse reports.

use std::collections::VecDeque;

/// Seconds a dot stays visible.
pub const LIFETIME: f64 = 1.5;

pub struct Dot {
    pub born: f64,
    pub x: i32,
    pub y: i32,
}

/// 1.0 for a new dot, fading to 0.0 at LIFETIME.
pub fn opacity(age: f64) -> f32 {
    (1.0 - age / LIFETIME).clamp(0.0, 1.0) as f32
}

#[derive(Default)]
pub struct Trail {
    pub dots: VecDeque<Dot>,
}

impl Trail {
    /// Dots must be added oldest first.
    pub fn add(&mut self, dot: Dot) {
        self.dots.push_back(dot);
    }

    /// Removes dots older than LIFETIME.
    pub fn expire(&mut self, now: f64) {
        while self.dots.front().is_some_and(|d| now - d.born >= LIFETIME) {
            self.dots.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_dots_are_removed() {
        let mut trail = Trail::default();
        trail.add(Dot {
            born: 0.0,
            x: 1,
            y: 1,
        });
        trail.add(Dot {
            born: 1.0,
            x: 2,
            y: 2,
        });
        trail.expire(1.6);
        assert_eq!(trail.dots.len(), 1);
        assert_eq!(trail.dots[0].x, 2);
    }

    #[test]
    fn fades_out() {
        assert_eq!(opacity(0.0), 1.0);
        assert_eq!(opacity(LIFETIME), 0.0);
    }
}
