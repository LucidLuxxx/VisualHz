//! App state and the per-frame update.

use std::sync::mpsc::Receiver;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Instant;

use eframe::egui;
use windows::Win32::Foundation::HWND;

use crate::capture::{self, re_register, Report};
use crate::chart::{History, SECONDS};
use crate::clock::Clock;
use crate::debug_log::{DebugLog, FrameMetrics};
use crate::draw;
use crate::panel;
use crate::rate::RateTracker;
use crate::trail::{Dot, Trail, LIFETIME};

pub struct VisualHz {
    reports: Receiver<Report>,
    capture_window: HWND,
    capture_paused: Arc<AtomicBool>,
    repaint_pending: Arc<AtomicBool>,
    tracker: RateTracker,
    current: Option<f64>,
    trail: Trail,
    debug_log: Option<DebugLog>,
    debug_log_error: Option<String>,
    clock: Clock,
    history: History,
    last_fullscreen: Option<bool>,
}

impl VisualHz {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        let capture_paused = Arc::new(AtomicBool::new(false));
        let repaint_pending = Arc::new(AtomicBool::new(false));
        let (reports, capture_window) = capture::start(
            cc.egui_ctx.clone(),
            Arc::clone(&capture_paused),
            Arc::clone(&repaint_pending),
        )?;
        Ok(Self {
            reports,
            capture_window,
            capture_paused,
            repaint_pending,
            tracker: RateTracker::default(),
            current: None,
            trail: Trail::default(),
            debug_log: None,
            debug_log_error: None,
            clock: Clock::new(Instant::now()),
            history: History::default(),
            last_fullscreen: Some(false), // eframe starts in windowed mode
        })
    }

    fn receive(&mut self, at: Instant) -> usize {
        self.repaint_pending.store(false, Ordering::Relaxed);
        if self.clock.is_frozen() {
            // Throw away reports so nothing on screen changes.
            while self.reports.try_recv().is_ok() {}
            return 0;
        }
        let mut received = 0;
        while let Ok(report) = self.reports.try_recv() {
            received += 1;
            if let Some(logger) = &mut self.debug_log {
                logger.record_report(&report);
            }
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
        received
    }

    fn toggle_debug_log(&mut self) {
        self.debug_log_error = None;
        if let Some(logger) = self.debug_log.take() {
            if let Err(error) = logger.finish() {
                self.debug_log_error = Some(format!("Could not finish debug log: {error}"));
            }
        } else {
            match DebugLog::start() {
                Ok(logger) => self.debug_log = Some(logger),
                Err(error) => {
                    self.debug_log_error = Some(format!("Could not start debug log: {error}"));
                }
            }
        }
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
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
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
        let receive_started = self.debug_log.as_ref().map(|_| Instant::now());
        let reports = self.receive(at);
        let receive_ms =
            receive_started.map_or(0.0, |started| started.elapsed().as_secs_f64() * 1000.0);
        let now = self.clock.seconds(at);

        let draw_started = self.debug_log.as_ref().map(|_| Instant::now());
        let mut visible_dots = 0;
        let mut draw_build_ms = 0.0;
        egui::CentralPanel::default().show(ui, |ui| {
            visible_dots = draw::dots(ui.ctx(), ui.painter(), &self.trail, now);
            draw_build_ms =
                draw_started.map_or(0.0, |started| started.elapsed().as_secs_f64() * 1000.0);
        });

        panel::readouts(
            ui.ctx(),
            &self.history,
            now,
            self.current,
            self.tracker.peak(),
        );
        panel::controls(ui.ctx(), self.clock.is_frozen(), fullscreen);
        let debug_path = self
            .debug_log
            .as_ref()
            .map(|logger| logger.path().display().to_string());
        if panel::debug_log_control(
            ui.ctx(),
            self.debug_log.is_some(),
            debug_path.as_deref(),
            self.debug_log_error.as_deref(),
        ) {
            self.toggle_debug_log();
        }

        if let Some(logger) = &mut self.debug_log {
            let scale = ui.ctx().pixels_per_point();
            let window_px = ui
                .input(|input| input.viewport().inner_rect)
                .map(|rect| {
                    (
                        (rect.width() * scale).round() as u32,
                        (rect.height() * scale).round() as u32,
                    )
                })
                .unwrap_or((0, 0));
            let metrics = FrameMetrics {
                reports,
                receive_ms,
                draw_build_ms,
                frame_cpu_ms: frame
                    .info()
                    .cpu_usage
                    .map(|seconds| f64::from(seconds) * 1000.0),
                dots: self.trail.dots.len(),
                visible_dots,
                current_hz: self.current,
                peak_hz: self.tracker.peak(),
                window_width_px: window_px.0,
                window_height_px: window_px.1,
                pixels_per_point: scale,
                fullscreen,
            };
            if let Err(error) = logger.record_frame(metrics, Instant::now()) {
                let message = format!("Debug log write failed: {error}");
                eprintln!("{message}");
                self.debug_log_error = Some(message);
                self.debug_log = None;
            }
        }

        if !self.clock.is_frozen() && needs_animation(&self.trail, &self.history, now) {
            ui.ctx().request_repaint();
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
