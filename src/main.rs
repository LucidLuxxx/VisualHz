// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;
mod chart;
mod clock;
mod draw;
mod panel;
mod rate;
mod trail;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_title("Visual Hz"),
        ..Default::default()
    };
    eframe::run_native(
        "Visual Hz",
        options,
        Box::new(|cc| Ok(Box::new(app::VisualHz::new(cc)?))),
    )
}
