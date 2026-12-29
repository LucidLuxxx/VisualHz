# Visual Hz

Visual Hz is a Windows desktop app that shows how a mouse's polling rate affects the input your computer actually receives.

## What it's for

A mouse reports its movement to the computer many times per second. This is its polling rate, measured in hertz (Hz). A 1000 Hz mouse can send up to 1000 reports per second, compared with 125 at 125 Hz.

Visual Hz makes that difference visible. Move your mouse to see each report as a dot, and watch the measured rate. Use it to:

- Compare polling rate settings such as 125, 500, 1000 and 8000 Hz
- Check that your mouse gets close to the rate you selected
- See how dot spacing changes with the polling rate

## Features

- **Mouse trail:** one single-pixel dot per mouse movement report, fading out over 1.5 seconds, with no connecting or made-up points
- **Current rate:** a rolling average over recent movement, excluding idle gaps
- **Peak rate:** the highest averaged rate so far
- **Rate chart:** the last five seconds, with an auto-scaling axis
- **Freeze:** press Space to pause the display, and again to resume
- **Fullscreen:** use the button to toggle borderless fullscreen, and Esc to leave it

## How it works

To stop high polling rates from holding back screen updates, the app repaints once per monitor refresh while the mouse moves, and handles at most one ordinary mouse-move message every 4 ms. Raw Input reports are not affected.

Visual Hz reads mouse reports through Windows Raw Input, because ordinary cursor movement events can merge several reports into one.

The desktop window uses eframe's Glow (OpenGL) renderer with VSync enabled. Each Raw Input report remains a separate dot; reports received between display refreshes are drawn on the next frame.

Use **Start debug logging** in the bottom-left corner to record one-second performance summaries to `%LOCALAPPDATA%\VisualHz\debug.log`. The log includes frame timing, report counts, trail size, and window dimensions, but no mouse coordinates.

A mouse only sends reports while it's moving, so **keep it moving** to get a meaningful reading. Idle gaps are left out of the average.

Visual Hz only reads mouse input. It doesn't change your polling rate or any system setting, saves nothing unless you turn on debug logging, uses no network and needs no administrator rights. To change the polling rate, use your mouse's own software or onboard controls.

## Requirements

- Windows 11
- A mouse

## Install

1. Download `visualhz-setup.exe` from the [Releases page](https://github.com/LucidLuxxx/VisualHz/releases).
2. Run it. The installer isn't code-signed, so Windows SmartScreen may warn you; choose **More info**, then **Run anyway**.

## Build from source

You need Rust (stable, MSVC toolchain).

```powershell
cargo run --release
```

To build the installer, install [Inno Setup](https://jrsoftware.org/isinfo.php), run `cargo build --release`, then compile `assets\visualhz.iss`. The result is `installer\visualhz-setup.exe`.
