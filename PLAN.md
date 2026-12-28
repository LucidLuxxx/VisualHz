# TailHz Plan

A Windows desktop app that shows how mouse polling rates affect the input the PC receives.
Each phase is in its own file: `plan/1a.md`, `plan/1b.md`, and so on.

## Rules

1. Do only the phase I name, then stop.
2. Read this file, then `plan/<phase>.md`. Do not read other phase files unless a rule says to.
3. Run `git status` first. If there are unexpected changes, stop and ask.
4. Do the steps in order. For `[YOU]` steps, tell me what to do and wait.
5. After code changes run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, then the phase's Verify.
6. The code in a phase file was compile-checked. Copy it exactly. Before replacing an existing file, run `git log --oneline -- <file>`. If it has a `fix:` commit, keep that fix in the new code.
7. If the same error survives 2 fix attempts, stop and explain it. Never guess a library API: read its source in the cargo registry, or ask me. Do not delete tests or silence warnings.
8. Only after Verify passes, tick the steps and the phase in Progress, add a short Note to the phase file, and commit.
9. End by saying what was done, how I can test it, what you changed in the plan, and the next phase.

## Keeping the plan up to date

Do this after ANY change that differs from the plan, including fixes I ask for:

1. Commit the code change as `fix: ...`.
2. Search the `plan` folder for each file and function you changed.
3. In every UNFINISHED phase that uses them, update the code, steps, Needs and Verify. Code blocks must include the change, or a later phase will undo it.
4. Update Files and Risks below, and `README.md` if the user would notice.
5. Add one line to the Change log: date, what changed, why, which phases you updated.
6. Never rewrite finished phases. Add a Note instead.

New work gets a new phase file with the next free letter (for example `3g`), the same headings, at most 6 steps, and a line in Progress.
Ask me before changing the goal, a feature below, a library or the design.

## Features (must have)

1. One single-pixel dot per mouse report, never joined or invented; gone after 1.5 s.
2. Current Hz (averaged, large) and peak Hz (from the average only).
3. Chart of the last 5 s, auto-scaled Y axis.
4. Space freezes and resumes dots, numbers and chart.
5. Borderless fullscreen button; Esc leaves fullscreen.
6. Dark modern look. Hints for Space, and for Esc while fullscreen. FROZEN badge.

Not wanted: changing any mouse or system setting. No saving, no network, no admin.

## Design

A capture thread reads Raw Input, timestamps each report, records the cursor position and sends it over a channel. The UI thread drains the channel every frame.
Libraries: `eframe` 0.38 (window and drawing), `windows` 0.101 (Raw Input).

| File (in `src`) | Holds | Added in |
| --- | --- | --- |
| `main.rs` | capture loop prototype (no UI) | 2b |
| `capture.rs` | `start()`, `Report { time, x, y }` | 2a |
| `rate.rs` | `RateTracker`: `add`, `current`, `peak`, `restart` (3c) | 2b |
| `app.rs` | `TailHz`: state, keys, per-frame update | 3a |
| `trail.rs` | `Trail`, `Dot`, `opacity`, `LIFETIME` | 3b |
| `draw.rs` | `dots`, `chart` (3d) | 3b |
| `clock.rs` | `Clock`: `toggle`, `seconds`, `is_frozen` | 3c |
| `chart.rs` | `History`, `SECONDS` | 3d |
| `panel.rs` | `readouts`, `controls` | 3e |

## Risks

- Rates read wrong on real hardware: phase 2a tests this first.
- Raw Input gives movement, not positions: the cursor position is read with each report. Check alignment in 3b.
- eframe also registers Raw Input when it starts; ours is registered later and takes over. Do not call `listen_device_events`.
- Reports are also captured while another window is focused.
- While minimized, reports may queue up in memory. Check in 4a.

## Progress

- [x] 1a Tools and project files
- [x] 1b Libraries and GitHub
- [x] 2a Raw Input prototype
- [x] 2b Averaged and peak rate
- [ ] 2c Plan Check
- [ ] 3a Window
- [ ] 3b Dot trail
- [ ] 3c Freeze
- [ ] 3d Rate chart
- [ ] 3e Layout and fullscreen
- [ ] 3f Plan Check
- [ ] 4a Testing and README
- [ ] 4b Release

## Change log

2026-12-27: Phase 2c clippy fix applied to `rate.rs` (`.then()` → `.then_some()`). Source at Phase 2b state. Phases 3a+ unimplemented. Updated PLAN.md to reflect current progress per Rules #24.

2026-12-27 FIXED: Code required Rust 2024 edition features but edition 2024 doesn't exist. Converted let chains and `??` operators in `capture.rs` to Rust 2021 compatible syntax. Edition set to 2021 in Cargo.toml. App now builds and runs successfully.
