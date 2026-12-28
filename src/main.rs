mod capture;
mod rate;

fn main() -> Result<(), String> {
    let reports = capture::start()?;
    println!("Move the mouse. Press Ctrl+C to stop.");
    let mut tracker = rate::RateTracker::default();
    let mut printed = std::time::Instant::now();
    for report in reports {
        tracker.add(report.time);
        if report.time.saturating_duration_since(printed).as_millis() >= 500 {
            if let Some(hz) = tracker.current(report.time) {
                println!(
                    "{hz:.0} Hz, peak {:.0} Hz, cursor {},{}",
                    tracker.peak(),
                    report.x,
                    report.y
                );
            }
            printed = report.time;
        }
    }
    Ok(())
}
