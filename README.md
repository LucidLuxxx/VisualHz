# TailHz

TailHz is a Windows desktop app that shows how a mouse's polling rate affects the input your computer actually receives.

> **Status:** in planning. The features below are not finished yet.

## What it's for

A mouse reports its movement to the computer many times per second. This is its polling rate, measured in hertz (Hz). A 1000 Hz mouse can send up to 1000 reports per second, compared with 125 at 125 Hz.

TailHz makes that difference visible. Move your mouse to see each report as a dot, and watch the measured rate. Use it to:

- Compare polling rate settings such as 125, 500, 1000 and 8000 Hz
- Check that your mouse gets close to the rate you selected
- See how dot spacing changes with the polling rate

## Planned features

- **Mouse trail:** one single-pixel dot per mouse report, fading out over 1.5 seconds, with no connecting or made-up points
- **Current rate:** the polling rate averaged over the last few reports
- **Peak rate:** the highest averaged rate so far
- **Rate chart:** the last few seconds, with an auto-scaling axis
- **Freeze:** press Space to pause the screen, and again to resume
- **Fullscreen:** a button for borderless fullscreen, and Esc to leave it

## How it works

TailHz reads mouse reports through Windows Raw Input, because ordinary cursor movement events can merge several reports into one.

A mouse only sends reports while it's moving, so **keep it moving** to get a meaningful reading. Idle gaps are left out of the average.

TailHz only reads mouse input. It doesn't change your polling rate or any system setting, saves nothing, uses no network and needs no administrator rights. To change the polling rate, use your mouse's own software or onboard controls.

## Requirements

- Windows 11
- A mouse
- Rust (stable, MSVC toolchain) to build from source

## Build and run

Once the source code is in place:

```powershell
cargo run --release
```
