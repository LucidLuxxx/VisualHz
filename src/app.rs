//! App state and the per-frame update.

use std::sync::mpsc::Receiver;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

use eframe::egui;
use windows::Win32::Foundation::HWND;

use crate::capture::{self, re_register, Report};
use crate::chart::{History, SECONDS};
use crate::clock::Clock;
use crate::draw;
use crate::panel;
use crate::rate::RateTracker;
use crate::trail::{Dot, Trail, LIFETIME};

pub struct VisualHz {
    reports: Receiver<Report>,
    capture_window: HWND,
    capture_paused: Arc<AtomicBool>,
    tracker: RateTracker,
    current: Option<f64>,
    trail: Trail,
    clock: Clock,
    history: History,
    last_fullscreen: Option<bool>,
}

impl VisualHz {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        let capture_paused = Arc::new(AtomicBool::new(false));
        let (reports, capture_window) =
            capture::start(cc.egui_ctx.clone(), Arc::clone(&capture_paused))?;
        Ok(Self {
            reports,
            capture_window,
            capture_paused,
            tracker: RateTracker::default(),
            current: None,
            trail: Trail::default(),
            clock: Clock::new(Instant::now()),
            history: History::default(),
            last_fullscreen: Some(false), // eframe starts in windowed mode
        })
    }

    fn receive(&mut self, at: Instant) {
        if self.clock.is_frozen() {
            // Throw away reports so nothing on screen changes.
            while self.reports.try_recv().is_ok() {}
            return;
        }
        while let Ok(report) = self.reports.try_recv() {
            self.tracker.add(report.time);
            self.trail.add(Dot {
                born: self.clock.seconds(report.time),
                x: report.x,
                y: report.y,
            });
        }
        self.current = self.tracker.current(at);
        let now = self.clock.seconds(at);
        self.trail.expire(now);
        self.history.push(now, self.current);
    }
}

fn needs_animation(trail: &Trail, history: &History, now: f64) -> bool {
    trail
        .dots
        .front()
        .is_some_and(|dot| now - dot.born < LIFETIME)
        || history
            .points
            .iter()
            .any(|(time, hz)| hz.is_some() && now - time <= SECONDS)
}

impl eframe::App for VisualHz {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let space = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space));
        if space {
            self.clock.toggle(Instant::now());
            if self.clock.is_frozen() {
                self.capture_paused.store(true, Ordering::Relaxed);
            } else {
                while self.reports.try_recv().is_ok() {}
                self.tracker.restart();
                self.capture_paused.store(false, Ordering::Relaxed);
            }
        }
        let fullscreen = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));

        // Re-register Raw Input when entering or exiting fullscreen to handle eframe taking over input
        if let Some(previous) = self.last_fullscreen.replace(fullscreen) {
            if fullscreen != previous {
                if let Err(error) = re_register(self.capture_window) {
                    eprintln!("{error}");
                }
            }
        }
        if fullscreen && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        let at = Instant::now();
        self.receive(at);
        let now = self.clock.seconds(at);

        egui::CentralPanel::default().show(ui, |ui| {
            draw::dots(ui.ctx(), ui.painter(), &self.trail, now);
        });

        panel::readouts(
            ui.ctx(),
            &self.history,
            now,
            self.current,
            self.tracker.peak(),
        );
        panel::controls(ui.ctx(), self.clock.is_frozen(), fullscreen);

        if !self.clock.is_frozen() && needs_animation(&self.trail, &self.history, now) {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_stops_after_visible_data_expires() {
        let mut trail = Trail::default();
        trail.add(Dot {
            born: 0.0,
            x: 0,
            y: 0,
        });
        let mut history = History::default();
        history.points.push_back((0.0, Some(500.0)));

        assert!(needs_animation(&trail, &history, 1.0));
        assert!(!needs_animation(&trail, &history, 6.0));
    }

    #[test]
    fn empty_history_does_not_keep_repaint_loop_active() {
        assert!(!needs_animation(
            &Trail::default(),
            &History::default(),
            0.0
        ));
    }
}
