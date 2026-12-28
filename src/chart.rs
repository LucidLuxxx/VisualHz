//! Recent history of the averaged rate.

use std::collections::VecDeque;

/// Seconds shown in the chart.
pub const SECONDS: f64 = 5.0;

#[derive(Default)]
pub struct History {
    /// (app time, rate). None marks an idle moment.
    pub points: VecDeque<(f64, Option<f64>)>,
}

impl History {
    pub fn push(&mut self, time: f64, hz: Option<f64>) {
        self.points.push_back((time, hz));
        while self.points.front().is_some_and(|p| time - p.0 > SECONDS) {
            self.points.pop_front();
        }
    }

    /// Top of the Y axis: a round number a bit above the highest value.
    pub fn y_max(&self) -> f64 {
        let highest = self.points.iter().filter_map(|p| p.1).fold(0.0, f64::max);
        nice_max(highest)
    }
}

fn nice_max(value: f64) -> f64 {
    let target = (value * 1.1).max(100.0);
    let base = 10f64.powf(target.log10().floor());
    [1.0, 1.5, 2.0, 3.0, 5.0, 7.5, 10.0]
        .into_iter()
        .map(|step| step * base)
        .find(|&top| top >= target)
        .unwrap_or(10.0 * base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_axis_tops() {
        assert_eq!(nice_max(0.0), 100.0);
        assert_eq!(nice_max(125.0), 150.0);
        assert_eq!(nice_max(1000.0), 1500.0);
        assert_eq!(nice_max(8000.0), 10000.0);
    }

    #[test]
    fn old_points_are_removed() {
        let mut history = History::default();
        history.push(0.0, Some(1.0));
        history.push(SECONDS + 1.0, None);
        assert_eq!(history.points.len(), 1);
    }
}
