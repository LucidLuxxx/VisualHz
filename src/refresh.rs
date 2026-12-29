//! Refresh rate of the monitor the window is on.
//!
//! With variable refresh (G-Sync, FreeSync) Windows reports the configured rate,
//! which is the fastest the display will go, so it works as a repaint ceiling.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    EnumDisplaySettingsW, GetMonitorInfoW, MonitorFromWindow, DEVMODEW, ENUM_CURRENT_SETTINGS,
    MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST,
};

/// Used when Windows does not report a rate.
const FALLBACK_HZ: u32 = 60;
/// How often to look again, in case the window or display settings changed.
const RECHECK: Duration = Duration::from_secs(1);

static LAST_HZ: AtomicU32 = AtomicU32::new(0);

/// The most recently detected rate, or 0 before the first check.
pub fn last_hz() -> u32 {
    LAST_HZ.load(Relaxed)
}

#[derive(Default)]
pub struct RefreshRate {
    checked: Option<Instant>,
}

impl RefreshRate {
    /// Time between repaints for the monitor showing `hwnd`.
    pub fn repaint_interval(&mut self, hwnd: HWND, now: Instant) -> Duration {
        if self
            .checked
            .is_none_or(|at| now.saturating_duration_since(at) >= RECHECK)
        {
            self.checked = Some(now);
            LAST_HZ.store(query(hwnd).unwrap_or(FALLBACK_HZ), Relaxed);
        }
        // Slightly under one refresh period, so timing jitter doesn't skip a
        // refresh. VSync still limits the frames actually shown.
        Duration::from_secs_f64(0.9 / f64::from(last_hz()))
    }
}

fn query(hwnd: HWND) -> Option<u32> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let mut mode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    // SAFETY: both structures are writable and state their own sizes. The device
    // name comes from GetMonitorInfoW and is null-terminated.
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if !GetMonitorInfoW(monitor, (&raw mut info).cast::<MONITORINFO>()).as_bool() {
            return None;
        }
        let device = PCWSTR(info.szDevice.as_ptr());
        if !EnumDisplaySettingsW(device, ENUM_CURRENT_SETTINGS, &mut mode).as_bool() {
            return None;
        }
    }
    // 0 and 1 mean "the hardware default".
    (mode.dmDisplayFrequency > 1).then_some(mode.dmDisplayFrequency)
}
