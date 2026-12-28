mod capture;

fn main() -> std::result::Result<(), String> {
    let reports = capture::start().map_err(|error| error.to_string())?;
    println!("Move the mouse. Press Ctrl+C to stop.");
    let mut count = 0u32;
    let mut since = std::time::Instant::now();
    for report in reports {
        count += 1;
        let elapsed = report.time.saturating_duration_since(since);
        if elapsed.as_secs() >= 1 {
            let hz = f64::from(count) / elapsed.as_secs_f64();
            println!("{hz:.0} reports/s, cursor {},{}", report.x, report.y);
            count = 0;
            since = report.time;
        }
    }
    Ok(())
}
