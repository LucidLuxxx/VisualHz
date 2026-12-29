use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::capture::Report;
use crate::msg_stats;

/// VSync is on unless `VISUALHZ_VSYNC=0` is set, which is for testing stutter.
pub fn vsync_enabled() -> bool {
    std::env::var("VISUALHZ_VSYNC").map_or(true, |value| value != "0")
}

pub struct FrameMetrics {
    pub reports: usize,
    pub receive_ms: f64,
    pub draw_build_ms: f64,
    pub frame_cpu_ms: Option<f64>,
    pub dots: usize,
    pub visible_dots: usize,
    pub current_hz: Option<f64>,
    pub peak_hz: f64,
    pub window_width_px: u32,
    pub window_height_px: u32,
    pub pixels_per_point: f32,
    pub fullscreen: bool,
}

pub struct DebugLog {
    writer: BufWriter<File>,
    /// One row per mouse report.
    reports_writer: BufWriter<File>,
    last_report: Option<Instant>,
    report_error: Option<io::Error>,
    path: PathBuf,
    started: Instant,
    sample_started: Instant,
    last_frame: Option<Instant>,
    frames: u64,
    frame_intervals: u64,
    reports: u64,
    frame_interval_ms: f64,
    max_frame_interval_ms: f64,
    receive_ms: f64,
    max_receive_ms: f64,
    draw_build_ms: f64,
    max_draw_build_ms: f64,
    frame_cpu_ms: f64,
    max_frame_cpu_ms: f64,
    frame_cpu_samples: u64,
    latest: Option<FrameMetrics>,
}

impl DebugLog {
    pub fn start() -> io::Result<Self> {
        Self::create(log_path())
    }

    fn create(path: PathBuf) -> io::Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = File::create(&path)?;
        let mut writer = BufWriter::new(file);
        writeln!(
            writer,
            "VisualHz debug log; version={}; os={}; arch={}; renderer=Glow; vsync={}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            vsync_enabled()
        )?;
        writeln!(
            writer,
            "cpu_ms is eframe-reported previous-frame CPU time, excluding VSync wait; draw_build_ms measures CPU trail mesh construction."
        )?;
        writer.flush()?;
        let mut reports_writer = BufWriter::new(File::create(path.with_extension("reports.csv"))?);
        writeln!(
            reports_writer,
            "time_us,gap_us,dx,dy,absolute,cursor_x,cursor_y"
        )?;
        reports_writer.flush()?;
        msg_stats::take(); // drop counts from before logging
        let now = Instant::now();
        Ok(Self {
            writer,
            reports_writer,
            last_report: None,
            report_error: None,
            path,
            started: now,
            sample_started: now,
            last_frame: None,
            frames: 0,
            frame_intervals: 0,
            reports: 0,
            frame_interval_ms: 0.0,
            max_frame_interval_ms: 0.0,
            receive_ms: 0.0,
            max_receive_ms: 0.0,
            draw_build_ms: 0.0,
            max_draw_build_ms: 0.0,
            frame_cpu_ms: 0.0,
            max_frame_cpu_ms: 0.0,
            frame_cpu_samples: 0,
            latest: None,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Adds one row to the per-report CSV. A write error is returned by the next
    /// `record_frame`.
    pub fn record_report(&mut self, report: &Report) {
        // Reports read before logging started are left out.
        let Some(time) = report.time.checked_duration_since(self.started) else {
            return;
        };
        let gap = self
            .last_report
            .replace(report.time)
            .map(|last| {
                report
                    .time
                    .saturating_duration_since(last)
                    .as_micros()
                    .to_string()
            })
            .unwrap_or_default();
        if let Err(error) = writeln!(
            self.reports_writer,
            "{},{gap},{},{},{},{},{}",
            time.as_micros(),
            report.dx,
            report.dy,
            u8::from(report.absolute),
            report.x,
            report.y
        ) {
            self.report_error = Some(error);
        }
    }

    pub fn record_frame(&mut self, metrics: FrameMetrics, now: Instant) -> io::Result<()> {
        if let Some(error) = self.report_error.take() {
            return Err(error);
        }
        if let Some(previous) = self.last_frame.replace(now) {
            let interval_ms = now.duration_since(previous).as_secs_f64() * 1000.0;
            self.frame_interval_ms += interval_ms;
            self.max_frame_interval_ms = self.max_frame_interval_ms.max(interval_ms);
            self.frame_intervals += 1;
        }
        self.frames += 1;
        self.reports += metrics.reports as u64;
        self.receive_ms += metrics.receive_ms;
        self.max_receive_ms = self.max_receive_ms.max(metrics.receive_ms);
        self.draw_build_ms += metrics.draw_build_ms;
        self.max_draw_build_ms = self.max_draw_build_ms.max(metrics.draw_build_ms);
        if let Some(cpu_ms) = metrics.frame_cpu_ms {
            self.frame_cpu_ms += cpu_ms;
            self.max_frame_cpu_ms = self.max_frame_cpu_ms.max(cpu_ms);
            self.frame_cpu_samples += 1;
        }
        self.latest = Some(metrics);

        if now.duration_since(self.sample_started) >= Duration::from_secs(1) {
            self.write_sample(now)?;
        }
        Ok(())
    }

    pub fn finish(mut self) -> io::Result<()> {
        if let Some(error) = self.report_error.take() {
            return Err(error);
        }
        self.reports_writer.flush()?;
        self.write_sample(Instant::now())?;
        writeln!(
            self.writer,
            "logging_stopped elapsed_s={:.3}",
            self.started.elapsed().as_secs_f64()
        )?;
        self.writer.flush()
    }

    fn write_sample(&mut self, now: Instant) -> io::Result<()> {
        if self.frames == 0 {
            return Ok(());
        }
        let Some(latest) = self.latest.as_ref() else {
            return Ok(());
        };
        let elapsed = now.duration_since(self.sample_started).as_secs_f64();
        if elapsed <= 0.0 {
            return Ok(());
        }
        let stats = msg_stats::take();
        write!(
            self.writer,
            "elapsed_s={:.3} fps={:.1} reports_s={:.0} current_hz={} peak_hz={:.0} frame_ms_avg={} frame_ms_max={:.2} cpu_ms_avg={} cpu_ms_max={} receive_ms_avg={:.3} receive_ms_max={:.3} draw_build_ms_avg={:.3} draw_build_ms_max={:.3} dots={} visible_dots={} window_px={}x{} ppp={:.2} fullscreen={}",
            now.duration_since(self.started).as_secs_f64(),
            self.frames as f64 / elapsed,
            self.reports as f64 / elapsed,
            format_rate(latest.current_hz),
            latest.peak_hz,
            average(self.frame_interval_ms, self.frame_intervals),
            self.max_frame_interval_ms,
            average(self.frame_cpu_ms, self.frame_cpu_samples),
            optional_max(self.frame_cpu_samples, self.max_frame_cpu_ms),
            self.receive_ms / self.frames as f64,
            self.max_receive_ms,
            self.draw_build_ms / self.frames as f64,
            self.max_draw_build_ms,
            latest.dots,
            latest.visible_dots,
            latest.window_width_px,
            latest.window_height_px,
            latest.pixels_per_point,
            latest.fullscreen
        )?;
        writeln!(
            self.writer,
            " msgs_s={:.0} mouse_moves_s={:.0} msg_gap_ms_max={:.2}",
            stats.messages as f64 / elapsed,
            stats.mouse_moves as f64 / elapsed,
            stats.max_gap_us as f64 / 1000.0
        )?;
        self.writer.flush()?;
        self.reports_writer.flush()?;
        self.sample_started = now;
        self.frames = 0;
        self.frame_intervals = 0;
        self.reports = 0;
        self.frame_interval_ms = 0.0;
        self.max_frame_interval_ms = 0.0;
        self.receive_ms = 0.0;
        self.max_receive_ms = 0.0;
        self.draw_build_ms = 0.0;
        self.max_draw_build_ms = 0.0;
        self.frame_cpu_ms = 0.0;
        self.max_frame_cpu_ms = 0.0;
        self.frame_cpu_samples = 0;
        Ok(())
    }
}

fn log_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("VisualHz")
        .join("debug.log")
}

fn format_rate(rate: Option<f64>) -> String {
    rate.map_or_else(|| "idle".to_owned(), |rate| format!("{rate:.0}"))
}

fn average(total: f64, samples: u64) -> String {
    if samples == 0 {
        "na".to_owned()
    } else {
        format!("{:.2}", total / samples as f64)
    }
}

fn optional_max(samples: u64, maximum: f64) -> String {
    if samples == 0 {
        "na".to_owned()
    } else {
        format!("{maximum:.2}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn writes_aggregated_metrics_to_the_log() {
        let unique = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "visualhz-debug-{}-{unique}.log",
            std::process::id()
        ));
        let mut log = DebugLog::create(path.clone()).unwrap();
        let start = Instant::now();
        let metrics = || FrameMetrics {
            reports: 8,
            receive_ms: 0.2,
            draw_build_ms: 0.5,
            frame_cpu_ms: Some(2.0),
            dots: 100,
            visible_dots: 80,
            current_hz: Some(8000.0),
            peak_hz: 8000.0,
            window_width_px: 1100,
            window_height_px: 700,
            pixels_per_point: 1.0,
            fullscreen: false,
        };
        log.record_frame(metrics(), start).unwrap();
        log.record_frame(metrics(), start + Duration::from_secs(1))
            .unwrap();
        log.record_frame(metrics(), start + Duration::from_millis(1200))
            .unwrap();
        log.record_frame(metrics(), start + Duration::from_secs(3))
            .unwrap();
        log.finish().unwrap();

        let contents = fs::read_to_string(&path).unwrap();
        assert!(contents.contains("reports_s="));
        assert!(contents.contains("visible_dots=80"));
        assert!(contents.contains("frame_ms_avg=1000.00 frame_ms_max=1800.00"));
        assert!(contents.contains("logging_stopped"));
        fs::remove_file(path.with_extension("reports.csv")).unwrap();
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn writes_one_row_per_report() {
        let path = std::env::temp_dir().join(format!("visualhz-rows-{}.log", std::process::id()));
        let mut log = DebugLog::create(path.clone()).unwrap();
        let start = log.started;
        let report = |us| Report {
            time: start + Duration::from_micros(us),
            x: 10,
            y: 20,
            dx: 3,
            dy: -4,
            absolute: false,
        };
        log.record_report(&report(100));
        log.record_report(&report(225));
        log.finish().unwrap();

        let csv = path.with_extension("reports.csv");
        let contents = fs::read_to_string(&csv).unwrap();
        assert!(contents.ends_with("100,,3,-4,0,10,20\n225,125,3,-4,0,10,20\n"));
        fs::remove_file(csv).unwrap();
        fs::remove_file(path).unwrap();
    }
}
