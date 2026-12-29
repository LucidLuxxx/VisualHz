//! Raw Input mouse capture on its own thread.

use std::ffi::c_void;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread;
use std::time::Instant;

use eframe::egui;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, MOUSE_MOVE_ABSOLUTE, RAWINPUT,
    RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEMOUSE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, GetCursorPos, GetMessageW, HWND_MESSAGE, MSG,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT,
};

/// One mouse movement report.
pub struct Report {
    /// When the report was read.
    pub time: Instant,
    /// OS cursor position sampled while handling this report, in physical screen pixels.
    pub x: i32,
    pub y: i32,
    /// Raw movement from the report (`lLastX`, `lLastY`).
    pub dx: i32,
    pub dy: i32,
    /// True if `dx` and `dy` are absolute positions rather than movement.
    pub absolute: bool,
}

/// Starts the capture thread. Returns an error if Raw Input cannot be set up.
pub fn start(
    ctx: egui::Context,
    paused: Arc<AtomicBool>,
    repaint_pending: Arc<AtomicBool>,
) -> std::result::Result<(Receiver<Report>, HWND), String> {
    let (report_tx, report_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel::<std::result::Result<isize, String>>();
    thread::spawn(move || match register() {
        Ok(hwnd) => {
            let _ = ready_tx.send(Ok(hwnd.0 as isize));
            message_loop(&report_tx, &ctx, &paused, &repaint_pending);
        }
        Err(e) => {
            let _ = ready_tx.send(Err(format!("Raw Input setup failed: {e}")));
        }
    });
    let hwnd = HWND(ready_rx.recv().map_err(|e| e.to_string())?? as *mut c_void);
    Ok((report_rx, hwnd))
}

/// Creates a hidden message-only window and registers the mouse to it.
fn register() -> std::result::Result<HWND, String> {
    // SAFETY: "STATIC" is a built-in window class and all pointers are valid.
    // The window belongs to this thread, which also runs its message loop.
    unsafe {
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            windows::core::w!("STATIC"),
            windows::core::w!("Visual Hz input"),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        );
        let hwnd = match hwnd {
            Ok(h) => h,
            Err(e) => return Err(format!("CreateWindowExW failed: {}", e)),
        };
        let device = RAWINPUTDEVICE {
            usUsagePage: 0x01, // generic desktop
            usUsage: 0x02,     // mouse
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        };
        match RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) {
            Ok(_) => Ok(hwnd),
            Err(h) => Err(format!("RegisterRawInputDevices failed: {}", h)),
        }
    }
}

/// Re-registers Raw Input to ensure we continue receiving events in fullscreen mode.
/// eframe takes over Raw Input handling when it enters fullscreen, so we need to re-register
/// periodically to stay ahead of it. This function should be called from the main thread
/// whenever the window state changes.
pub fn re_register(hwnd: HWND) -> std::result::Result<(), String> {
    let device = RAWINPUTDEVICE {
        usUsagePage: 0x01, // generic desktop
        usUsage: 0x02,     // mouse
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: hwnd,
    };
    match unsafe { RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) } {
        Ok(_) => Ok(()),
        Err(h) => Err(format!("Re-register Raw Input failed: {}", h)),
    }
}

/// Blocks on the message queue, so each report is stamped as soon as it arrives.
fn message_loop(
    tx: &Sender<Report>,
    ctx: &egui::Context,
    paused: &AtomicBool,
    repaint_pending: &AtomicBool,
) {
    let mut msg = MSG::default();
    // SAFETY: `msg` is a valid, writable MSG for the whole loop.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 > 0 {
        if msg.message == WM_INPUT && !paused.load(Ordering::Relaxed) {
            let time = Instant::now();
            let report = read_report(HRAWINPUT(msg.lParam.0 as *mut c_void), time);
            if let Some(report) = report {
                if tx.send(report).is_err() {
                    return; // the app has closed
                }
                if request_repaint_once(repaint_pending) {
                    ctx.request_repaint();
                }
            }
        }
        // SAFETY: `msg` was filled by GetMessageW. This lets Windows clean up WM_INPUT.
        unsafe { DispatchMessageW(&msg) };
    }
}

fn request_repaint_once(repaint_pending: &AtomicBool) -> bool {
    !repaint_pending.swap(true, Ordering::Relaxed)
}

fn read_report(handle: HRAWINPUT, time: Instant) -> Option<Report> {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: `raw` is writable and `size` holds its length in bytes.
    let read = unsafe {
        GetRawInputData(
            handle,
            RID_INPUT,
            Some((&raw mut raw).cast::<c_void>()),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if read == u32::MAX || raw.header.dwType != RIM_TYPEMOUSE.0 {
        return None;
    }
    // SAFETY: dwType says the union holds mouse data.
    let mouse = unsafe { raw.data.mouse };
    let relative = (mouse.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0) == 0;
    if relative && mouse.lLastX == 0 && mouse.lLastY == 0 {
        return None; // button or wheel only
    }
    let mut point = POINT::default();
    // SAFETY: `point` is a valid, writable POINT.
    unsafe { GetCursorPos(&mut point) }.ok()?;
    Some(Report {
        time,
        x: point.x,
        y: point.y,
        dx: mouse.lLastX,
        dy: mouse.lLastY,
        absolute: !relative,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repaint_requests_coalesce_until_the_ui_drains_reports() {
        let pending = AtomicBool::new(false);

        assert!(request_repaint_once(&pending));
        assert!(!request_repaint_once(&pending));
        pending.store(false, Ordering::Relaxed);
        assert!(request_repaint_once(&pending));
    }
}
