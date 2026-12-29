// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;
mod chart;
mod clock;
mod debug_log;
mod draw;
mod msg_stats;
mod panel;
mod rate;
mod throttle;
mod trail;

use std::ffi::c_void;
use std::time::Instant;

use windows::Win32::Graphics::Gdi::{RedrawWindow, RDW_INVALIDATE, RDW_NOERASE, RDW_UPDATENOW};
use windows::Win32::UI::WindowsAndMessaging::{MSG, WM_MOUSEMOVE};
use winit::platform::windows::EventLoopBuilderExtWindows;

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

    let mut throttle = throttle::MoveThrottle::default();
    let mut last_message = Instant::now();
    // Returning true stops winit from handling the message.
    let drop_extra_moves = move |msg: *const c_void| {
        // SAFETY: winit passes a pointer to the valid MSG it just received.
        let msg = unsafe { &*msg.cast::<MSG>() };
        let now = Instant::now();
        let mouse_move = msg.message == WM_MOUSEMOVE;
        let gap = now.saturating_duration_since(last_message);
        msg_stats::record(mouse_move, gap.as_micros() as u64);
        last_message = now;
        if !mouse_move {
            return false;
        }
        if throttle.should_drop(now) {
            return true;
        }
        // Windows holds WM_PAINT back while input is waiting, so paint now instead.
        // SAFETY: `msg.hwnd` is this thread's window, which just received the move.
        // No rectangle or region is passed.
        let _ = unsafe {
            RedrawWindow(
                Some(msg.hwnd),
                None,
                None,
                RDW_INVALIDATE | RDW_UPDATENOW | RDW_NOERASE,
            )
        };
        false
    };

    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(|builder| {
            builder.with_msg_hook(drop_extra_moves);
        })),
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
