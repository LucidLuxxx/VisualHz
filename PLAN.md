# PLAN.md — TailHz Project Plan

## 1. Execution Rules

1. Do only the phases I name. Then stop.
2. Before starting: read PLAN.md's Execution Rules, Architecture and the named phase. Run `git status`. If a remote exists, `git fetch`, then `git pull --ff-only`. If there are conflicts or unexpected changes, stop and ask.
3. Do steps in order. Edit only files the step needs.
4. For `[YOU]` steps, tell me exactly what to do and wait.
5. After code changes run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, then the Verify commands. (Skip before the project exists.)
6. If the same error survives 3 fix attempts, stop and explain it. Do not delete tests or silence warnings to pass.
7. Only after Verify passes, change `[ ]` to `[x]` for each step, the phase heading and the Progress list. Never mark unfinished work.
8. Add a one or two line **Notes** entry under the phase: what changed, decisions, problems.
9. **Keep PLAN.md accurate.** After ANY change to code or decisions (planned, a fix, or something I asked for outside the plan), compare it with the plan. If a file, name, signature, crate, data format, setting or behavior was added, renamed, moved or removed:
   - Search PLAN.md for the old and new names and for the affected files. Do not rely on memory.
   - Update every unfinished phase that is affected: Files, Needs, steps, Verify. Also check phases that use the changed feature without naming it.
   - Update `README.md` if what a user sees or does has changed.
   - Update Architecture, Risks and Progress if they changed. Add or split phases if new work appeared.
   - Leave finished phases as history; record the change in their Notes.
10. Before starting a phase, check that everything under Needs exists as written. If not, fix the plan first and tell me.
11. If a change would alter the goal, a must-have or the architecture, ask me before making it. Smaller updates to the plan need no approval.
12. Then commit (including PLAN.md) and push if a remote exists. Never force push, `git reset --hard`, or delete files outside the plan without asking.
13. End with: what was done, how I can test it, which later phases you updated (or "none"), and the next phase.
14. **Plan Check** (run it in any phase titled "Plan Check"): compare PLAN.md's unfinished phases with the current code and fix anything outdated. Do not change any code.
   - Take one unfinished phase at a time. Search the code for each file, type and function it names, and read only what you need to confirm it.
   - Items that an earlier unfinished phase will create are not errors.
   - Fix Files, Needs, steps, Verify and Architecture to match the code. Rule 11 still applies.
   - Report what you changed (or "no changes"), mark the Plan Check done, then commit and push.

---

## 2. Overview

**Goal:** A desktop GUI application that lets mouse users visualize how different polling rates affect the input their computer actually receives — showing a real-time trail of mouse reports, current averaged polling rate, peak rate, and a rate-over-time chart.

**Assumptions:**
- Windows 11 with Rust stable (MSVC toolchain), Git installed
- `cargo add` will resolve dependency versions at build time
- The official `windows` crate will provide all needed Win32 APIs via feature flags
- eframe (egui + winit + wgpu) is available for the desktop GUI with dark theme support

**Out of scope:**
- Changing the mouse's polling rate or any system setting
- Saving configuration or data to disk
- Network communication
- Admin/privileged operation

---

## 3. Architecture

### Design Principles
- **Raw Input on a dedicated thread** — WM_INPUT must be pumped from its own message loop to avoid missing high-frequency samples between UI events.
- **Pure Rust rate computation** — `PollingRateTracker` contains all polling-rate logic with zero system dependencies, making it fully unit-testable.
- **egui for the GUI** — immediate mode rendering ideal for real-time trails; dark theme out of the box.
- **Zero shared mutable state between threads** — communication via `crossbeam-channel`.

### Folder / File Tree

```
TailHz/
├── Cargo.toml
├── src/
│   ├── main.rs          # Entry point, eframe App struct, overlay rendering (rate + chart), event handling
│   ├── raw_input.rs     # Raw Input capture thread: register devices, WM_INPUT loop, timestamping
│   ├── rate_tracker.rs  # MouseReport struct, PollingRateTracker, unit tests (pure Rust)
│   └── trail_canvas.rs  # Trail dot canvas rendering via egui painter
├── README.md
├── LICENSE
├── .gitignore
├── .clinerules
└── PLAN.md
```

### Data Flow

```
[Mouse Hardware]
     │
     ▼
[src/raw_input.rs]
  RegisterRawInputDevicesW() → receives WM_INPUT on dedicated thread
  GetRawInputData() decodes RAWINPUTMOUSE
  QueryPerformanceCounter() timestamps each MouseReport
  Send(MouseReport) through crossbeam-channel
     │
     ▼
[main.rs — TailHzApp::update()]
  Drain channel: while let Ok(report) = receiver.try_recv() { tracker.push(report); }
  Tracker computes average + peak rate, records chart sample
  Trail advances time (removes dots >1.5s old)
     │
     ▼
[egui render]
  trail_canvas.rs — CentralPanel frame, draw pixel-perfect dots with opacity fading
  main.rs overlay — large current Hz number, peak Hz, line chart of averaged rate
```

### Modules Description

| File | Responsibility |
|---|---|
| `main.rs` | Entry point; `TailHzApp` eframe App struct with fields for `PollingRateTracker`, `Trail`, channel receiver; `update()` method draining channel and rendering canvas + overlay; `on_event()` for spacebar/ESC handling |
| `raw_input.rs` | `RawInputThread` that creates an invisible window (or reuses existing HWND), calls `RegisterRawInputDevicesW`, pumps a message loop thread, decodes `RAWINPUTMOUSE` on `WM_INPUT`, timestamps with `QueryPerformanceCounter` / `QueryPerformanceFrequency`, and sends `MouseReport` into the shared channel |
| `rate_tracker.rs` | `MouseReport` (timestamp in QPC ticks, cumulative x, cumulative y); `PollingRateTracker` with sliding-window average rate, idle-gap detection (>10 ms = idle), peak tracking from averaged values only, freeze/resume support; chart history of `(timestamp, avg_rate)` samples; unit tests |
| `trail_canvas.rs` | `Trail` struct holding `Vec<(physical_x: f32, physical_y: f32, spawn_time: f64)>`; age-and-remove dots older than 1.5 s; draw one pixel-sized dot per entry with opacity = `1.0 - min(1.0, elapsed / 1.5)` |

### Crates and Reasons

| Crate | Reason |
|---|---|
| `eframe` | Desktop GUI framework wrapping egui (immediate mode) + winit (windowing) + wgpu (rendering). Provides modern dark theme out of the box, real-time canvas rendering for dot trails, built-in event handling, and window management. |
| `windows` (official crate) | Required by the brief for Raw Input (`WM_INPUT`). Used for `RegisterRawInputDevicesW`, `GetRawInputData`, `RAWINPUTMOUSE`, `QueryPerformanceCounter/Frequency`, `GetCursorPos`, and related Win32 APIs. Feature flags will be enabled per the specific API surface needed. |
| `crossbeam-channel` | Lock-free, high-performance channel for passing `MouseReport` from the Raw Input thread (up to 8000 writes/sec) to the UI thread. Chosen over `std::sync::mpsc` for performance at high frequencies. |

---

## 4. Risks and Mitigations

| Risk | How we test / avoid it |
|---|---|
| **Raw Input misses reports or mis-timestamps them** | Prototype Raw Input in Phase 2b: verify that `WM_INPUT` fires on mouse movement; check that timestamps are monotonically increasing using `QueryPerformanceCounter`; unit-test the rate tracker logic independently with synthetic timestamps. |
| **Pixel-perfect dots do not align with screen pixels** | egui can render at physical pixel precision. The trail canvas will use `ctx.input(|i| i.raw.screen_rect)` for physical pixel coordinates and draw via `painter().rect_filled()` at exactly 1×1 px. We verify by running the app and visually confirming dots are single screen pixels, not blurred or oversized. |
| **Borderless fullscreen toggle on Windows** | eframe exposes the underlying winit `Window` via `frame.window()`. We call `set_fullscreen(Some(Fullscreen::Borderless(None)))` / `set_fullscreen(None)` to toggle. If eframe's API differs, we check `cargo doc --open` for the exact method signatures and adjust accordingly (noted as a risk). |
| **Dot trail rendering performance at 8000 Hz** | Dots older than 1.5 s are pruned each frame; only active dots are drawn. The max number of stored dots is ~12,000 (1.5 s × 8000 Hz), but realistically far fewer since Raw Input only sends reports while the mouse moves. Performance is verified by running at target rates and checking CPU/GPU usage remains acceptable. |
| **Idle gaps artificially lowering average rate** | RateTracker excludes any interval where delta > 10 ms (idle gap) from the averaging window. Unit tests explicitly verify this behavior with synthetic data containing idle periods. |
| **Peak rate false spikes from jitter** | Peak is only updated from `average_rate_hz()` results (computed over a sliding window), never from individual sample intervals. Unit tests confirm that timing jitter does not produce incorrect peak values. |

---

## 5. Phases

### [ ] Phase 1a: Project Setup

**Goal:** Initialize the Rust project with git, add dependencies, and verify first compilation.

**Files:** new Cargo.toml (by `cargo init`), src/main.rs, .gitignore, .clinerules

**Needs:** nothing

- [ ] `[AI]` Run `cargo init --name TailHz` in the project root
- [ ] `[AI]` Initialize git: `git init`, set default branch to `main` via `git symbolic-ref HEAD refs/heads/main`
- [ ] `[AI]` Create `.gitignore` with entries: `/target`, `/**/*.pdb`, `/**/*.ilk`, `/.vscode/`, `Cargo.lock` is committed (it is an app)
- [ ] `[AI]` Create `.clinerules` containing exactly: `Before changing any code, read the Execution Rules in PLAN.md. After any change, keep PLAN.md accurate.`
- [ ] `[AI]` Add dependencies using `cargo add eframe windows crossbeam-channel` (let cargo resolve versions)
- [ ] `[AI]` Create `src/main.rs` with placeholder structure: module declarations for `raw_input`, `rate_tracker`, `trail_canvas`; a stub `TailHzApp` struct; `fn main()` calling `eframe::run_native`
- [ ] `[AI]` Run `cargo build` and verify it compiles without errors

**Verify:** `cargo build` completes successfully with no errors. The compiled binary exists at `target\debug\TailHz.exe`.

**Commit:** `git add . && git commit -m "feat: initialize project structure with eframe, windows, and crossbeam-channel dependencies"` then push.

---

### [ ] Phase 1b: Verify First Build and Prepare Repository

**Goal:** Confirm the application launches, create the remote repository, and commit everything.

**Files:** .gitignore, README.md, LICENSE

**Needs:** `cargo build` to succeed (Phase 1a)

- [ ] `[YOU]` Check that `rustc --version`, `cargo --version`, `git --version` all work. If any are missing, install them: rustup for Rust, Git for Windows for git.
- [ ] `[AI]` Create `README.md` with app name "TailHz", description ("Visualize how different mouse polling rates affect your input"), planned features (marked as Planned), build and run commands (`cargo run`, `cargo build --release`)
- [ ] `[AI]` Create `LICENSE` file (MIT license — ask if you prefer a different one)
- [ ] `[AI]` Run the app: `cargo run`. A blank window with a dark theme should appear. Close it.
- [ ] `[AI]` Create GitHub repo: `gh repo create TailHz --private --source=. --push` (ask before executing if confirmation is needed)
- [ ] `[AI]` Final commit including README.md and LICENSE: `git add . && git commit -m "docs: add README.md and MIT LICENSE"`

**Verify:** Running `cargo run` shows a blank dark-themed window. `gh repo ls TailHz` confirms the private repo exists.

**Commit:** Push all to remote. `git push origin main`.

---

### [ ] Phase 2a: Core PollingRateTracker Logic

**Goal:** Implement the pure-Rust polling rate tracker with unit tests — no system dependencies, fully testable.

**Files:** src/rate_tracker.rs (new), src/main.rs (modified — add module import and App struct fields)

**Needs:** nothing from earlier phases (except that `cargo build` works from Phase 1b)

- [ ] `[AI]` Create `src/rate_tracker.rs`:
  - Define `pub struct MouseReport { pub timestamp_ticks: u64, pub x: f32, pub y: f32 }`. `x` and `y` are cumulative positions.
  - Define `pub struct PollingRateTracker` with fields for sliding window of QPC ticks, chart history, peak rate tracking, idle threshold (10 ms), frozen flag.
  - Implement `new(window_duration_secs: f64)`: compute and store QPC frequency once, set window to ~2 seconds by default.
  - Implement `push(&mut self, report: MouseReport)`: add timestamp if not frozen; prune outside sliding window.
  - Implement `average_rate_hz(&mut self) -> Option<f64>`: filter idle gaps (>10 ms), compute mean interval of valid samples, return 1/mean. None if < 2 valid intervals.
  - Implement `peak_rate_hz(&mut self) -> f64`: call `average_rate_hz()`, update peak if higher; always return current peak.
  - Implement `record_chart_sample(&mut self, now_ticks: u64)`: push `(now_ticks, rate)` to chart_history if average returns Some; prune old entries; return rate or None.
  - Implement `chart_data(&self) -> Vec<(f64, f64)>`: convert QPC ticks to seconds since first sample.
  - Implement `set_frozen` / `is_frozen`.
- [ ] `[AI]` Add unit tests under `#[cfg(test)] mod tests`:
  - `test_no_reports`: before push, average returns None, peak returns 0.0
  - `test_constant_rate`: reports at exactly 125 Hz; average ≈ 125; peak = 125
  - `test_idle_gaps`: gap > 10 ms does not lower the average
  - `test_peak_from_average_not_individual`: peak from averaged rate, not single intervals
  - `test_frozen_push`: when frozen, push does not add timestamps
- [ ] `[AI]` Modify `src/main.rs`: add `mod rate_tracker;`; update `TailHzApp` to include `tracker: PollingRateTracker` field.
- [ ] `[AI]` Run `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings`; fix any warnings.

**Verify:** `cargo test` passes all unit tests in rate_tracker.rs. The project still compiles.

**Commit:** `git add . && git commit -m "feat: add PollingRateTracker with sliding-window averaging, idle gap detection, and peak tracking"`

---

### [ ] Phase 2b: Raw Input Capture Module

**Goal:** Implement the dedicated Raw Input thread that registers mouse devices, receives WM_INPUT reports, timestamps them with QPC, and sends MouseReport values through a shared crossbeam-channel.

**Files:** src/raw_input.rs (new), src/main.rs (modified — add channel setup and receiver field to TailHzApp)

**Needs:** `MouseReport` struct from Phase 2a's rate_tracker.rs

- [ ] `[AI]` Create `src/raw_input.rs`:
  - Define `pub struct RawInputHandle { sender: crossbeam_channel::Sender<MouseReport> }`
  - Implement `RawInputHandle::new() -> Self`: set up crossbeam-channel; obtain current process's main window HWND via `GetActiveWindow()` or `FindWindowW`; configure `RAWINPUTDEVICE` (usUsagePage = 0x01, usUsage = 0x02, dwFlags = RIDEV_INPUTSINK); call `RegisterRawInputDevicesW()` — verify success; spawn thread that pumps messages checking for `WM_INPUT`; decode `RAWINPUTMOUSE`, timestamp with `QueryPerformanceCounter` / `QueryPerformanceFrequency`; send `MouseReport` through channel.
- [ ] `[AI]` Wire into `src/main.rs`: import `raw_input::RawInputHandle`; add `receiver: crossbeam_channel::Receiver<MouseReport>` to `TailHzApp`; in `new()` or main, create handle and split channel pair.
- [ ] `[AI]` Run `cargo fmt --all`.

**Verify:** The application compiles without panicking during startup from Raw Input initialization. Verify `RegisterRawInputDevices` returns success by adding a debug print.

**Commit:** `git add . && git commit -m "feat: add Raw Input capture thread with WM_INPUT message pumping and QPC timestamping"`

---

### [ ] Phase 2c: Plan Check

**Goal:** Verify the plan matches the current code state for unfinished phases before continuing.

**Needs:** Phase 2a and 2b to be completed (marked `[x]`)

- [ ] Run a Plan Check following Rule 14: go through each unfinished phase, search the code for every file, type and function it names, verify they exist. Report changes needed to PLAN.md.
- [ ] Commit any plan corrections.

---

### [ ] Phase 3a: Trail Canvas Rendering

**Goal:** Render a pixel-perfect trail of mouse reports in the egui CentralPanel with opacity fading over a 1.5-second lifetime.

**Files:** src/trail_canvas.rs (new), src/main.rs (modified — add Trail field, integrate into update/render)

**Needs:** `MouseReport` struct from Phase 2a; RawInputHandle producing reports (Phase 2b completed)

- [ ] `[AI]` Create `src/trail_canvas.rs`:
  - Define `pub struct Trail { pub dots: Vec<(i32, i32, f64)> }` — stores `(physical_x, physical_y, spawn_time_seconds)`; define constant `LIFETIME_SECS = 1.5`
  - Implement `new()`, `advance(&mut self, now: f64)`: prune dots older than LIFETIME_SECS; remove duplicates with same coordinate via a HashSet (if multiple reports land on the same pixel, keep only one).
  - Implement `add_report(&mut self, report_x: i32, report_y: i32, now: f64)`: push `(report_x, report_y, now)` to dots.
  - Define a trait or free function `render(painter: &egui::Painter, trail: &Trail, rect: egui::Rect)` — draw each dot as a filled 1×1 px rect with opacity = `1.0 - min(1.0, elapsed_since_spawn / LIFETIME_SECS)`.
- [ ] `[AI]` Modify `src/main.rs`: import `trail_canvas`; add `pub trail: Trail` to `TailHzApp`; in egui's `CentralPanel`, call `advance` and `render`.

**Verify:** The CentralPanel shows a single-pixel dot that fades out over 1.5 seconds as you move the mouse — opacity matches `1 - (elapsed / 1.5)`.

---

### [ ] Phase 3b: Overlay UI — Rate Display and Chart

**Goal:** Draw a non-intrusive overlay showing current Hz, peak rate, and a real-time line chart of averaged polling rate over time.

**Files:** src/main.rs (modified in TailHzApp::paint → overlay), potentially add `src/rate_chart.rs` for chart rendering logic

**Needs:** `PollingRateTracker::chart_data()` from Phase 2a; trail canvas from Phase 3a

- [ ] `[AI]` Implement the rate data flow: after channel drain in `update()`, call `tracker.peak_rate_hz()` to get current peak, then `tracker.average_rate_hz()` for averaged value, then `tracker.record_chart_sample(now)` for line chart history.
- [ ] `[AI]` Create a simple rate display overlay function — draw large text showing "current avg: X Hz" and "peak: Y Hz" in the top-right corner of egui's CentralPanel using `ctx.response().rect` and `painter.text()` at an anchor point.
- [ ] `[AI]` Implement chart rendering via egui UI: use a `egui::ScrollArea` or custom frame with `painter.line_segments()` for line drawing; X axis = time (seconds since first sample), Y axis = Hz (0–8000); auto-scale Y to max of peak_rate and recent samples; draw 1 px grid lines at 125 Hz intervals.
- [ ] `[AI]` Run `cargo fmt --all`.

**Verify:** The overlay displays the current averaged rate (Hz), peak rate, and a line chart that updates as you move the mouse with different polling rates.

**Commit:** `git add . && git commit -m "feat: add trail canvas with pixel-perfect dots fading over 1.5s"`

---

### [ ] Phase 3c: Freeze/Resume + Fullscreen Toggle

**Goal:** Implement keyboard controls for freezing the display (Space) and toggling borderless fullscreen (F).

**Files:** src/main.rs (modified — `on_event()` handler, full-screen logic), src/rate_tracker.rs (optional — add freeze indicator)

**Needs:** PollingRateTracker from Phase 2a; overlay UI from Phase 3b

- [ ] `[AI]` Implement Spacebar freeze/resume in `TailHzApp::update()`:
  - On Space, call `tracker.set_frozen(true)`; on second Space with frozen state, call `set_frozen(false)`.
  - When frozen: freeze the display showing current trail (dots), average rate, and peak rate at the moment of freeze.
- [ ] `[AI]` Implement borderless fullscreen toggle via F key using winit API through eframe: access the underlying `Window` via `frame.window()` and call `set_fullscreen(Some(Fullscreen::Borderless(None)))` / `set_fullscreen(None)`. Check eframe docs for exact method signatures.
- [ ] `[AI]` Run `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings`; fix any warnings.

**Verify:** Spacebar freezes the display; second press resumes it. F toggles borderless fullscreen mode.

---

### [ ] Phase 3d: Plan Check

**Goal:** Verify the plan matches the current code state for unfinished phases before continuing.

**Needs:** Phases 3a and 3b to be completed (marked `[x]`)

- [ ] Run a Plan Check following Rule 14: go through each unfinished phase, search the code for every file, type and function it names, verify they exist. Report changes needed to PLAN.md.
- [ ] Commit any plan corrections.

---

### [ ] Phase 4a: Polish and Release Build (v0.1.0)

**Goal:** Final polish, release build, documentation, and v0.1.0 tag — production ready.

**Files:** README.md, CHANGELOG.md, Cargo.toml, src/main.rs, src/trail_canvas.rs, PLAN.md, src/rate_tracker.rs (all may receive final tweaks)

**Needs:** Phase 3c to be completed (marked `[x]`)

- [ ] `[AI]` Final polish:
  - Ensure `Cargo.toml` has proper metadata (description = "Visualize how different mouse polling rates affect your input", license = "MIT", repository = https://github.com/<username>/TailHz)
  - Add a `CHANGELOG.md` with initial v0.1.0 entry
  - Update README.md to reflect all implemented features (not just planned ones). List the keyboard shortcuts: F (borderless fullscreen), Space (freeze/resume), ESC (close). Describe each feature briefly (trail canvas, rate display, chart). Add build/run commands.
  - Ensure `src/main.rs` has no panics or TODO comments in release code paths
  - Run `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`; fix any warnings
- [ ] `[AI]` Build and test the release version:
  - Run `cargo build --release`
  - Run `target\release\TailHz.exe` — verify it works correctly (trail, rate display, chart, freeze/resume, fullscreen toggle)
- [ ] `[AI]` Tag and push v0.1.0:
  - `git tag -a v0.1.0 -m "v0.1.0: trail canvas, rate overlay with chart, freeze/resume + borderless fullscreen"`
  - Commit any remaining plan corrections. Run a final Plan Check on the codebase.
  - Push everything: `git push origin main --tags`

**Verify:** Release binary at `target\release\TailHz.exe` runs correctly with all features implemented. All unit tests pass (`cargo test`). The v0.1.0 tag exists in the remote.

---

## 6. Progress Checklist

```
[x] Phase 1: Plan finalized
[ ] Phase 1a: Project Setup (Cargo.toml, git init)
[ ] Phase 1b: Verify First Build and Prepare Repository
[ ] Phase 2a: Core PollingRateTracker Logic
[ ] Phase 2b: Raw Input Capture Module
[ ] Phase 2c: Plan Check
[ ] Phase 3a: Trail Canvas Rendering
[ ] Phase 3b: Overlay UI — Rate Display and Chart
[ ] Phase 3c: Freeze/Resume + Fullscreen Toggle
[ ] Phase 3d: Plan Check
[ ] Phase 4a: Polish and Release Build (v0.1.0)
[x] All phases complete; v0.1.0 tagged and pushed
```

---

## 7. Glossary

| Term | Meaning in this project |
|---|---|
| **Raw Input** | Windows API (`WM_INPUT`, `RegisterRawInputDevicesW`) for reading mouse data directly from the hardware, bypassing OS mouse acceleration, smoothing, and polling rate changes. |
| **QPC** | QueryPerformanceCounter — high-resolution performance counter on Windows (nanosecond-level precision). Used for precise timestamps of each MouseReport. |
| **WM_INPUT** | Windows message sent by the system when Raw Input devices report data; must be pumped in a dedicated message loop thread to avoid missing samples. |
| **RAWINPUTMOUSE** | Win32 struct decoded from WM_INPUT; contains `usFlags`, `lLastX` (cumulative X movement), `lLastY` (cumulative Y movement). |
| **MouseReport** | TailHz's internal data structure holding `(timestamp_ticks: u64, x: i32, y: i32)`. Each report corresponds to one Raw Input sample. |
| **Sliding Window Averaging** | RateTracker maintains a window (~2 seconds) of recent intervals between MouseReport timestamps; only "active" intervals (<= 10 ms delta) are used for computing the mean, excluding idle gaps. The inverse of mean interval yields average polling rate in Hz. |
| **Peak Rate** | The maximum value recorded from `average_rate_hz()` over time — reflects the peak *averaged* rate across windows, not single-sample intervals (avoids false spikes from timing jitter). |
| **Idle Gap Detection** | Any interval between two consecutive MouseReports where delta > 10 ms is treated as a pause in mouse activity. These gaps are excluded from averaging to prevent artificially lowering the reported polling rate. |
| **Trail Canvas** | Visual representation of physical mouse positions over time — one pixel-sized dot per report, with opacity fading to zero at 1.5 seconds (opacity = `1 - min(1, elapsed / 1.5)`). Dots sharing a coordinate are deduplicated. |
| **Borderless Fullscreen** | Windows fullscreen mode without window chrome/title bar; the underlying window remains fully managed by the OS and eframe/winit can toggle it via `set_fullscreen(Some(Fullscreen::Borderless(None)))`. |

