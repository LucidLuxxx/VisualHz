# QWEN.md: Project Planning Guide

## 0. PROJECT BRIEF (I fill this in; blank = you choose and list it under Assumptions)

- **Name:** TailHz
- **Goal (what it does, for whom):** Lets a mouse user see how different polling rates affect the input the computer actually receives.
- **App type (CLI / desktop GUI / service / library / game / other):** Desktop GUI, nice and modern looking.
- **Must-have features:**
  1. Mouse trail: one single-pixel dot for every mouse report received. Do not join dots with lines or invent points between them. Each dot fades out and disappears 1.5 seconds after appearing.
  2. Current polling rate (Hz), averaged over the last few reports, as a large number.
  3. Peak polling rate so far (Hz), next to the current rate.
  4. Line chart of the averaged polling rate over the last few seconds, with an auto-scaling Y axis.
  5. Spacebar freezes and unfreezes the screen. While frozen, dots stop fading and the numbers and chart hold still.
  6. A good-looking Fullscreen button that switches to borderless fullscreen, covering the whole monitor with no window borders or title bar.
  7. Esc leaves fullscreen.
- **Nice-to-have (later):**
- **Not wanted / out of scope:** Changing the mouse's polling rate or any system setting.
- **UI description (screens, buttons, look):** One screen, dark modern theme. The dot canvas fills the window. In one corner: chart, then current Hz, then peak Hz. A visible Fullscreen button. An always-visible hint "SPACE: freeze" ("SPACE: resume" plus a clear FROZEN badge while frozen), and "ESC: exit fullscreen" while fullscreen.
- **Data it reads or saves:** Reads mouse input only. Saves nothing.
- **Windows APIs, hardware, network, or admin rights needed:** Use Windows Raw Input (`WM_INPUT`), because normal cursor move events merge reports and would give wrong results. No network, no admin.
- **Preferred or banned crates:** Official `windows` crate for Windows APIs.
- **Performance targets (CPU, RAM, latency, size):** Capture mice up to 8000 Hz without dropping reports. Input capture runs on its own thread, independent of the display refresh rate.
- **GitHub repo (private / public) and license:**
- **Done means:** At 125, 500, 1000 and 8000 Hz settings, the shown rate is close to the setting while moving fast, and the dot spacing visibly differs.
- **References, examples, notes:**
  - A mouse sends reports only while moving. Leave idle gaps out of the average so they don't lower the rate.
  - Peak must come from the averaged rate, never from one interval (timing jitter gives false spikes).
  - Timestamp with a high-resolution clock. Reports read in one batch must not be treated as arriving at the same instant.
  - Raw Input gives movement deltas, not screen positions. Plan how dot positions stay matched to the cursor.
  - Prototype Raw Input rate measurement early.

---

## 1. YOUR ROLE

You are a senior Rust engineer. You are in Cline ACT mode. **Your only job in this task is to write a detailed plan and save it to `PLAN.md` in this folder.** Later, in separate tasks, you will carry it out one phase at a time.

- The only file you may create or change is `PLAN.md`.
- Do not write project code. Do not create any other file or folder.
- Do not run commands. Do not install, build, initialize Git, commit or publish.
- Sections 5 and 6 describe what goes INTO the plan. Do not carry out anything in them now.
- When `PLAN.md` is complete, say so and stop. Do not start Phase 1a.

## 2. ENVIRONMENT AND LIMITS

- Windows 11, PowerShell, VS Code, Cline, Rust (stable, MSVC toolchain).
- Model: you (qwen3.5:latest, the 9B model) in Ollama, **32k token context**, running on an RTX 3080 Ti (12 GB) with 32 GB RAM.
- You are a small model. Do one thing at a time, and trust the real files and compiler output over your memory.
- The 32k holds the system prompt, files, tool output, your thinking and your answer. Protect it:
  - Each phase must be finishable in one fresh Cline task.
  - A phase has at most 6 steps and creates or changes at most 2 source files. Split into more phases when needed.
  - Source files stay under about 200 lines. Split modules before they grow.
  - Never read `target/` or `Cargo.lock`. Read only the files the current step needs.
  - Use `cargo check --message-format=short` to keep error output small. Fix the first error, then check again.

## 3. HOW TO MAKE THE PLAN

1. Read this file. Look at the folder. Do not explore further if it is empty.
2. If the Goal or a must-have is missing or unclear, ask me up to 5 numbered questions and stop without creating `PLAN.md`. Otherwise continue.
3. Decide the architecture: modules, data flow, threads/async, error handling, storage. Choose the simplest design that meets the brief.
4. Choose as few crates as possible. For each, give the reason. Your crate knowledge may be outdated: add crates with `cargo add` (no hand-typed versions) and include a step to check the current API before using it. Never invent APIs.
5. Put the riskiest or least certain feature in an early small prototype.
6. Order phases so the program builds and runs at the end of every phase.
7. Every must-have must appear in at least one step. Check this before you finish.

## 4. PLAN.md FORMAT

**Phase names:** a number plus a letter only: Phase 1a, Phase 1b, Phase 2f. The number groups related work; each lettered phase is done in one task. Start at 1a. Do not number the steps inside a phase.

Save the plan to `PLAN.md`; do not print it in the chat. Use no code fences inside it; write commands as inline code. Use this order:

1. **Execution Rules**: copy all of Section 6 word for word, all 14 rules.
2. **Overview**: goal, assumptions, out of scope.
3. **Architecture**: modules, data flow, folder and file tree, crates with reasons.
4. **Risks**: each with how we test or avoid it.
5. **Progress**: one checkbox per phase (1a, 1b, 2a...).
6. **Phases**.

Each phase looks like this:

### [ ] Phase 1a: Title

**Goal:** one sentence.
**Files:** exact paths.
**Needs:** files, types and functions from earlier phases, with exact names (or "nothing").

- [ ] Action: exact file, types/functions, behavior, or exact command.
- [ ] Next action.

**Verify:** commands to run and what I should see.
**Commit:** `git commit -m "feat: ..."` then push.

Rules for steps:

- Start each step with `[AI]` (you do it) or `[YOU]` (I must do it: installs, sign-ins, clicking through the UI, approving things).
- One action per step.
- Be specific. "Add error handling" is bad. "Return `ConfigError::Missing` from `load()` in `src/config.rs`" is good.
- Include simple steps. Assume nothing is set up.
- No "etc.", "and so on" or "similar to above".

**Writing the file:** build `PLAN.md` in small pieces so no single write is too long.

- First write: create `PLAN.md` with items 1-5 above, then the line `## Phases`, then the line `<!-- NEXT -->`.
- Each later write: add one phase by replacing `<!-- NEXT -->` with the phase followed by `<!-- NEXT -->`. Do not rewrite the whole file.
- After the last phase, remove `<!-- NEXT -->`, check that every phase in Progress exists in the file, and stop.
- If `PLAN.md` already contains `<!-- NEXT -->`, an earlier task was cut off. Keep what is there and continue from the first phase in Progress that is missing.
- Never cut off mid-phase and never thin out later phases.

## 5. WHAT THE PHASES MUST COVER

**Group 1: Setup** (always first: Phase 1a for tools and project files, Phase 1b for first build, commit and publish)

- [YOU] Check `rustc --version`, `cargo --version`, `git --version`, `gh --version`. Install whatever is missing (rustup, Visual Studio Build Tools with "Desktop development with C++", Git, GitHub CLI).
- [YOU] Install VS Code extensions: rust-analyzer, CodeLLDB, Even Better TOML, Dependi, Error Lens, plus any this project needs.
- [YOU] Check `git config user.name` and `user.email`; run `gh auth login`.
- [AI] `cargo init` in this folder; `git init` if needed; default branch `main`.
- [AI] Create `.gitignore` (`/target`, secrets, logs), `.clineignore` (`target/`, `Cargo.lock`, large assets), `README.md` (see README rules below), `LICENSE` if public. Commit `Cargo.lock` for apps.
- [AI] Create `.clinerules` (Cline loads it in every task) containing: "Before changing any code, read the Execution Rules in PLAN.md. After any change, keep PLAN.md accurate."
- [AI] `cargo build`, `cargo run`, first commit.
- [AI] Publish: `gh repo create` with the visibility from the brief, `--source=. --push`. Ask me first.

**Groups 2 onward:** core logic first (with unit tests), then storage/system integration, then UI, then polish. Include error handling, logging and settings where needed. Keep UI code apart from logic. Never block the UI thread.

## Final group: Release

- Tests, clippy, edge cases, manual test checklist, performance check against targets.
- README with usage and build steps, version number, `cargo build --release`, test the exe outside VS Code, git tag, GitHub release with the exe.

**Plan Check phases:** end every group except the final one with one extra lettered phase titled "Plan Check" (for example, Phase 2d: Plan Check). It has one step: `[AI] Run the Plan Check in Execution Rule 14.` List it in Progress like any other phase.

**README rules:** in Phase 1a, write `README.md` from the Project Brief: app name, what it does and for whom, planned features (marked as planned), requirements, build and run commands. When a phase adds or changes something a user would notice, include a step that updates the README. In the Release group, rewrite it to match the finished app: features, install, usage, build steps, license. Never describe unfinished features as working.

**Where relevant:** `// SAFETY:` comments on every `unsafe` block; admin elevation; DPI scaling; paths under AppData; a way to undo any system change (registry, services, settings); no secrets in the repo.

## 6. EXECUTION RULES (copy into PLAN.md; they apply to later tasks, not this one)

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
