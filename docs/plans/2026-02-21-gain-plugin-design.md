# Gain Plugin Design

**Date:** 2026-02-21
**Project:** nih-plug-demo
**Goal:** Build a VST3 gain plugin in Rust using nih-plug, as a learning project for both Rust and audio plugin development.

---

## Context

- Developer background: strong (C++, Java, Python) — new to Rust and VST
- Test host: Ableton Live (VST3 on macOS)
- Learning goals: understand Rust basics, nih-plug's plugin lifecycle, parameter system, audio processing callback, and egui GUI integration

---

## Architecture

Two core structs in a single `src/lib.rs` file:

- **`GainPlugin`** — implements nih-plug's `Plugin` trait. Owns an `Arc<GainPluginParams>` and handles the audio processing callback.
- **`GainPluginParams`** — derives nih-plug's `Params` macro. Declares all automatable parameters. nih-plug handles DAW automation, preset serialization, and MIDI learn automatically.

The egui editor is registered via the `Editor` trait, provided by the `nih_plug_egui` crate. Audio and GUI run on separate threads; params are shared via `Arc` (nih-plug params are internally thread-safe via atomics).

---

## Parameters

| Name | Type | Range | Default | Unit |
|------|------|-------|---------|------|
| Gain | FloatParam | -30 to +30 | 0 | dB |

- Stored as linear gain internally (nih-plug FloatParam standard); dB display handled by formatters
- Wrapped in `Arc<GainPluginParams>` for shared access between audio and GUI threads

---

## Audio Processing

In `process()` (called by the DAW each buffer):

1. For each sample frame, call `params.gain.smoothed.next()` to get the next interpolated linear gain value (advances the smoother by one sample)
2. For each channel sample in the frame, call `apply_gain` with the sample wrapped via `std::slice::from_mut`
4. Return `ProcessStatus::Normal`

- Stereo in / stereo out
- No latency, no lookahead
- ~10 lines of DSP

---

## GUI

A single egui panel with:

- Label: `"Demo Gain"` (plugin title)
- `ParamSlider` widget bound to the gain param (handles automation highlight, right-click-to-reset, MIDI learn)
- Text readout showing current value with `" dB"` suffix

Uses nih-plug's built-in `ParamSlider` rather than a raw egui slider so DAW integration works correctly out of the box.

---

## Project Structure

```
nih-plug-demo/
├── Cargo.toml          # crate definition + dependencies
├── bundler.toml        # nih-plug bundler config (produces .vst3 bundle)
└── src/
    └── lib.rs          # everything: GainPlugin, GainPluginParams, editor
```

Single file for clarity while learning. Comments explain each nih-plug concept inline.

---

## Dependencies

- `nih-plug` — core plugin framework
- `nih-plug-egui` — egui editor integration (re-exports egui)
- `cargo-make` or `nih-plug`'s bundler (`cargo xtask bundle`) — for building the `.vst3` bundle

---

## Out of Scope

- CLAP format (VST3 only for now)
- VU metering
- Multi-channel (beyond stereo)
- Custom knob graphics
