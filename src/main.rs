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
mod refresh;
mod throttle;
mod trail;

use std::ffi::c_void;
use std::time::{Duration, Instant};

use windows::core::{w, HSTRING};
use windows::Win32::Graphics::Gdi::{RedrawWindow, RDW_INVALIDATE, RDW_NOERASE, RDW_UPDATENOW};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, MB_ICONERROR, MB_OK, MSG, WM_MOUSEMOVE,
};
use winit::platform::windows::EventLoopBuilderExtWindows;

/// Shortest time between two mouse moves passed on to the UI.
const MOVE_INTERVAL: Duration = Duration::from_millis(4);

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

    let mut refresh = refresh::RefreshRate::default();
    let mut repaints = throttle::Throttle::default();
    let mut moves = throttle::Throttle::default();
    // Returning true stops winit from handling the message.
    let pace_window = move |msg: *const c_void| {
        // SAFETY: winit passes a pointer to the valid MSG it just received.
        let msg = unsafe { &*msg.cast::<MSG>() };
        if msg.message != WM_MOUSEMOVE {
            return false;
        }
        let now = Instant::now();
        if repaints.ready(now, refresh.repaint_interval(msg.hwnd, now)) {
            // Windows holds WM_PAINT back while input is waiting, so paint now.
            // SAFETY: `msg.hwnd` is this thread's window, which just received
            // the move. No rectangle or region is passed.
            let _ = unsafe {
                RedrawWindow(
                    Some(msg.hwnd),
                    None,
                    None,
                    RDW_INVALIDATE | RDW_UPDATENOW | RDW_NOERASE,
                )
            };
        }
        !moves.ready(now, MOVE_INTERVAL)
    };

    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(|builder| {
            builder.with_msg_hook(pace_window);
        })),
        renderer: eframe::Renderer::Glow,
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: true,
            ..Default::default()
        },
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_title("Visual Hz")
            .with_icon(icon),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Visual Hz",
        options,
        Box::new(|cc| Ok(Box::new(app::VisualHz::new(cc)?))),
    );
    if let Err(error) = &result {
        show_error(&format!("Visual Hz could not run.\n\n{error}"));
    }
    result
}

/// Release builds have no console, so errors are shown in a message box.
fn show_error(message: &str) {
    // SAFETY: both strings are null-terminated and outlive the call.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(message),
            w!("Visual Hz"),
            MB_OK | MB_ICONERROR,
        );
    }
}
