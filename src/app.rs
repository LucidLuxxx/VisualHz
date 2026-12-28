//! App state and the per-frame update.

use std::sync::mpsc::Receiver;
use std::time::Instant;

use eframe::egui;

use crate::capture::{self, Report};
use crate::draw;
use crate::rate::RateTracker;
use crate::trail::{Dot, Trail};

pub struct TailHz {
    reports: Receiver<Report>,
    tracker: RateTracker,
    current: Option<f64>,
    trail: Trail,
    started: Instant,
}

impl TailHz {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        Ok(Self {
            reports: capture::start()?,
            tracker: RateTracker::default(),
            current: None,
            trail: Trail::default(),
            started: Instant::now(),
        })
    }

    fn receive(&mut self) {
        let started = self.started;
        let seconds = |at: Instant| at.saturating_duration_since(started).as_secs_f64();
        while let Ok(report) = self.reports.try_recv() {
            self.tracker.add(report.time);
            self.trail.add(Dot {
                born: seconds(report.time),
                x: report.x,
                y: report.y,
            });
        }
        self.current = self.tracker.current(Instant::now());
        self.trail.expire(seconds(Instant::now()));
    }
}

impl eframe::App for TailHz {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.receive();

        egui::CentralPanel::default().show(ui, |ui| {
            let now = self.started.elapsed().as_secs_f64();
            draw::dots(ui.ctx(), ui.painter(), &self.trail, now);
            let current = self
                .current
                .map_or("--".to_owned(), |hz| format!("{hz:.0}"));
            ui.label(egui::RichText::new(format!("{current} Hz")).size(64.0));
            ui.label(format!("Peak {:.0} Hz", self.tracker.peak()));
        });

        // Keep drawing every screen refresh.
        ui.ctx().request_repaint();
    }
}