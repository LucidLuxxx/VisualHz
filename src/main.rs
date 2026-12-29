// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;
mod chart;
mod clock;
mod debug_log;
mod draw;
mod panel;
mod rate;
mod trail;

fn main() -> eframe::Result {
    let icon = image::load_from_memory_with_format(
        include_bytes!("../assets/visualhz.ico"),
        image::ImageFormat::Ico,
    )
    .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?
    .into_rgba8();
    let (width, height) = icon.dimensions();
    let icon = eframe::egui::IconData {
        rgba: icon.into_raw(),
        width,
        height,
    };

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: debug_log::vsync_enabled(),
            ..Default::default()
        },
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_title("Visual Hz")
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Visual Hz",
        options,
        Box::new(|cc| Ok(Box::new(app::VisualHz::new(cc)?))),
    )
}
