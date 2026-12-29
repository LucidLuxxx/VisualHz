//! Overlay: readouts, fullscreen button, hints.

use eframe::egui::{self, Align2, Color32, RichText, ViewportCommand};

use crate::chart::History;
use crate::draw;

/// Top-left corner: chart, then current rate, then peak rate.
pub fn readouts(ctx: &egui::Context, history: &History, now: f64, current: Option<f64>, peak: f64) {
    egui::Area::new(egui::Id::unique("readouts"))
        .anchor(Align2::LEFT_TOP, [16.0, 16.0])
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                draw::chart(ui, history, now);
                ui.horizontal(|ui| {
                    let text = current.map_or("--".to_owned(), |hz| format!("{hz:.0}"));
                    ui.label(RichText::new(text).size(56.0).strong());
                    ui.label("Hz");
                    ui.add_space(20.0);
                    ui.label(RichText::new(format!("PEAK {peak:.0} Hz")).size(20.0));
                });
            });
        });
}

/// Fullscreen button, key hints and the FROZEN badge.
pub fn controls(ctx: &egui::Context, frozen: bool, fullscreen: bool) {
    egui::Area::new(egui::Id::unique("fullscreen"))
        .anchor(Align2::RIGHT_TOP, [-16.0, 16.0])
        .show(ctx, |ui| {
            let text = if fullscreen {
                "Exit fullscreen"
            } else {
                "⛶  Fullscreen"
            };
            let button = egui::Button::new(RichText::new(text).size(18.0))
                .min_size(egui::vec2(160.0, 40.0))
                .corner_radius(8.0);
            if ui.add(button).clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!fullscreen));
            }
        });

    egui::Area::new(egui::Id::unique("hints"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, -12.0])
        .show(ctx, |ui| {
            let mut hint = if frozen {
                "SPACE: resume"
            } else {
                "SPACE: freeze"
            }
            .to_owned();
            if fullscreen {
                hint.push_str("     ESC: exit fullscreen");
            }
            ui.add(egui::Label::new(hint).extend());
        });

    if frozen {
        egui::Area::new(egui::Id::unique("frozen"))
            .anchor(Align2::CENTER_TOP, [0.0, 16.0])
            .show(ctx, |ui| {
                let badge = RichText::new("  FROZEN  ")
                    .size(22.0)
                    .strong()
                    .color(Color32::BLACK)
                    .background_color(Color32::from_rgb(255, 190, 60));
                ui.add(egui::Label::new(badge).extend());
            });
    }
}

pub fn debug_log_control(
    ctx: &egui::Context,
    enabled: bool,
    path: Option<&str>,
    error: Option<&str>,
) -> bool {
    let mut toggle = false;
    let id = egui::Id::unique("debug_log_control");
    egui::Area::new(id)
        .anchor(Align2::LEFT_BOTTOM, [16.0, -48.0])
        .show(ctx, |ui| {
            if ui
                .button(if enabled {
                    "Stop debug logging"
                } else {
                    "Start debug logging"
                })
                .clicked()
            {
                toggle = true;
            }
            if !enabled {
                ui.small("Logs performance data, raw mouse movement and cursor positions.");
            }
            if let Some(path) = path {
                ui.label(path);
            }
            if let Some(error) = error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
        });
    toggle
}
