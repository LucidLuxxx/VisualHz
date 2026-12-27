# TailHz - Project Plan

## Execution Rules

1. Do only the phases I name. Then stop.
2. Before starting: read PLAN.md's Execution Rules, Architecture and the named phase. Run `git status`. If a remote exists, `git fetch`, then `git pull --ff-only`. If there are conflicts or unexpected changes, stop and ask.
3. Do steps in order, one at a time. Read a file before you edit it. Edit only files the step needs.
4. For `[YOU]` steps, tell me exactly what to do and wait.
5. After code changes run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, then the Verify commands. (Skip before the project exists.)
6. If the same error survives 2 fix attempts, stop and explain it. Never guess a crate API: check its docs or source first, or ask me. Do not delete tests or silence warnings to pass.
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

## Overview

**Goal:** Build TailHz - a Windows desktop GUI application that lets mouse users see how different polling rates affect the input the computer actually receives.

**Assumptions:**

- Application will run on Windows 11 with a standard desktop environment.
- No admin privileges needed; using Raw Input API for mouse data capture.
- Application is a single-window, fullscreen-capable desktop app (not a service or library).
- Mouse reports are captured via Raw Input (WM_INPUT) to avoid merged cursor events.
- Peak polling rate is derived from averaged measurements, not individual intervals.

**Out of scope:**

- Changing the mouse's polling rate or any system settings.
- Network functionality.
- Administrative rights.
- Saving user data to disk.

## Architecture

**Modules:**

- `src/main.rs` - Entry point and window management (Fullscreen toggle, freeze via spacebar)
- `src/raw_input.rs` - Raw Input capture using Windows `WM_INPUT`, handling mouse deltas
- `src/dot_renderer.rs` - Rendering single-pixel dots for each mouse report with fading
- `src/chart.rs` - Line chart rendering for averaged polling rate over time
- `src/display.rs` - Display thread managing screen updates, dot decay, freeze state
- `src/input_processor.rs` - Thread for processing raw input reports, computing averaged rates and peaks
- `src/app_state.rs` - Shared state between capture and display threads (frozen flag, current/peak rates)

**Data flow:**

1. Raw Input device registers and captures mouse movement events via Windows API.
2. Input processor thread receives WM_INPUT messages in batches, calculates time deltas between reports.
3. Averaged polling rate computed from recent report intervals; peak rate tracked from averaged values.
4. Dots rendered at cursor position (converted from delta positions to screen coordinates) with fading alpha.
5. Display thread manages a double-buffered canvas that updates at screen refresh rate.
6. Spacebar toggles frozen state, pauses dot decay and chart updates.

**Error handling:** Raw Input errors returned gracefully; critical failures logged but app continues if possible.

**Storage:** None - read-only mouse input, no file writes.

**Threads:**

- Main thread: Window creation, message loop, fullscreen toggle handling.
- Capture thread: Raw Input handler for `WM_INPUT` messages (non-blocking).
- Display thread: Buffered rendering at display refresh rate.

**Folder structure:**

```text
TailHz/
  Cargo.toml
  .gitignore
  src/
    main.rs
    raw_input.rs
    dot_renderer.rs
    chart.rs
    display.rs
    input_processor.rs
    app_state.rs
```

## Crates with reasons

- `windows` (0.58.x) - Official Microsoft crate for Windows API access (Raw Input, Win32UI, etc.)
- `winit` (0.30.x) - Window management (window creation, fullscreen toggle, cursor position tracking)

Rationale: Minimal crates needed. `windows` provides Raw Input directly. `winit` handles cross-platform windowing but we target Windows primarily; could use just windows crate if winit is too heavy. Need to verify which fits better.

## Risks

1. **Raw Input API complexity:** Windows Raw Input requires specific window registration and `WM_INPUT` handlers with raw input devices.
   - Mitigation: Build a prototype capturing mouse deltas early (Phase 1c); consult Microsoft docs for device interface path handling.

2. **Delta to absolute position conversion:** Raw Input gives movement deltas, not screen coordinates. Need accurate cursor position from winit/windows to map dots correctly.
   - Mitigation: Use winit's `position()` for current cursor and accumulate deltas relative to last known position.

3. **High polling rate (8000 Hz) handling:** Very fast inputs may overflow buffers if not handled correctly.
   - Mitigation: Use a ring buffer with sufficient capacity; drop oldest on overflow but track time for rate calculation.

4. **Freeze state timing:** While frozen, dots should stop fading and numbers hold still without accumulating errors.
   - Mitigation: Use atomic flags and careful memory ordering; snapshot values at freeze time.

5. **DPI scaling:** Windows DPI settings may affect rendering size.
   - Mitigation: Query DPI scaling factor and adjust dot rendering and chart coordinates accordingly.

## Progress

- [ ] Phase 1a
- [ ] Phase 1b
- [ ] Phase 1c
- [ ] Plan Check (after Group 1)
- [ ] Phase 2a

<!-- NEXT -->

## Notes
