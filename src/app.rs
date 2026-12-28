//! App state and the per-frame update.

use std::sync::mpsc::Receiver;
use std::time::Instant;

use eframe::egui;

use crate::capture::{self, Report};
use crate::rate::RateTracker;

pub struct TailHz {
    reports: Receiver<Report>,
    tracker: RateTracker,
    current: Option<f64>,
}

impl TailHz {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        Ok(Self {
            reports: capture::start()?,
            tracker: RateTracker::default(),
            current: None,
        })
    }

    fn receive(&mut self) {
        while let Ok(report) = self.reports.try_recv() {
            self.tracker.add(report.time);
            let _ = (report.x, report.y); // the dots use these in phase 3b
        }
        self.current = self.tracker.current(Instant::now());
    }
}

impl eframe::App for TailHz {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.receive();

        egui::CentralPanel::default().show(ui, |ui| {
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