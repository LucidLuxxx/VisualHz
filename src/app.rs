//! App state and the per-frame update.

use std::sync::mpsc::Receiver;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::capture::{self, re_register, Report};
use crate::chart::History;
use crate::clock::Clock;
use crate::draw;
use crate::panel;
use crate::rate::RateTracker;
use crate::trail::{Dot, Trail};

pub struct TailHz {
    reports: Receiver<Report>,
    capture_paused: Arc<AtomicBool>,
    tracker: RateTracker,
    current: Option<f64>,
    trail: Trail,
    clock: Clock,
    history: History,
    last_fullscreen: Option<bool>,
}

impl TailHz {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        let capture_paused = Arc::new(AtomicBool::new(false));
        Ok(Self {
            reports: capture::start(Arc::clone(&capture_paused))?,
            capture_paused,
            tracker: RateTracker::default(),
            current: None,
            trail: Trail::default(),
            clock: Clock::new(Instant::now()),
            history: History::default(),
            last_fullscreen: Some(false), // eframe starts in windowed mode
        })
    }

    fn receive(&mut self) {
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
        self.current = self.tracker.current(Instant::now());
        self.trail.expire(self.clock.seconds(Instant::now()));
        self.history
            .push(self.clock.seconds(Instant::now()), self.current);
    }
}

impl eframe::App for TailHz {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let space = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space));
        if space {
            self.clock.toggle(Instant::now());
            self.capture_paused
                .store(self.clock.is_frozen(), Ordering::Relaxed);
            if !self.clock.is_frozen() {
                self.tracker.restart();
            }
        }
        let fullscreen = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));

        // Re-register Raw Input when entering or exiting fullscreen to handle eframe taking over input
        if let Some(previous) = self.last_fullscreen.replace(fullscreen) {
            if fullscreen != previous {
                let _ = re_register();
            }
        }
        if fullscreen && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        self.receive();

        egui::CentralPanel::default().show(ui, |ui| {
            let now = self.clock.seconds(Instant::now());
            draw::dots(ui.ctx(), ui.painter(), &self.trail, now);
        });

        let now = self.clock.seconds(Instant::now());
        panel::readouts(
            ui.ctx(),
            &self.history,
            now,
            self.current,
            self.tracker.peak(),
        );
        panel::controls(ui.ctx(), self.clock.is_frozen(), fullscreen);

        // The trail and readouts animate only while running. Window events still
        // repaint while frozen to update dot positions as the window moves.
        if !self.clock.is_frozen() {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }
}
