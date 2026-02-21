# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Build (dev)
cargo build

# Run tests
cargo test

# Run a single test
cargo test unity_gain_preserves_signal

# Build and install the VST3 bundle to Ableton Live
cargo xtask bundle demo_gain --release
cp -r "target/bundled/Demo Gain.vst3" ~/Library/Audio/Plug-Ins/VST3/
```

## Architecture

Everything is in `src/lib.rs` — one file, intentionally. This is a learning project.

**Three layers:**

1. **Params** (`GainPluginParams`) — declares automatable parameters. `#[derive(Params)]` registers them with nih-plug for DAW automation, preset save/load, and MIDI learn. Fields use `#[id = "..."]` for stable preset IDs and `#[persist = "..."]` for non-audio state (e.g., window size). Values are stored in **linear** domain internally; dB display is handled by formatters.

2. **Plugin** (`GainPlugin`) — implements the `Plugin` trait (audio I/O layout, `process()`, `editor()`), plus `ClapPlugin` and `Vst3Plugin` for format-specific metadata. Both the audio thread and GUI thread share params via `Arc<GainPluginParams>`.

3. **Editor** — returned from `editor()` via `create_egui_editor`. The update closure runs on the GUI thread and reads params via `ParamSetter` (thread-safe). Uses `nih_plug_egui::widgets::ParamSlider` rather than a raw egui slider so DAW automation, right-click-reset, and MIDI learn work automatically.

**Audio processing pattern:**
- `buffer.iter_samples()` yields one sample frame at a time (L+R for stereo)
- `params.gain.smoothed.next()` is called **once per frame** (not per channel) to advance the smoother correctly
- `assert_process_allocs` feature is enabled — the process will panic if memory is allocated on the audio thread

**Build system:** `cargo xtask bundle` (aliased in `.cargo/config.toml`) calls `nih_plug_xtask::main()` from `xtask/src/main.rs`. The bundle produces a `.vst3` directory at `target/bundled/`.

## nih-plug Quick Reference

| Thing | How it works |
|---|---|
| `FloatParam` value domain | Always linear internally; use `util::db_to_gain` / `util::gain_to_db` to convert |
| `smoothed.next()` | Advances smoother by one sample; only call in audio thread |
| `param.value()` | Current target value, no smoothing; safe to read from GUI thread |
| `#[id = "gain"]` | Stable DAW preset key — don't change after shipping |
| `EguiState::from_size` | Returns `Arc<EguiState>` directly; don't wrap in `Arc::new` |
| `SmoothingStyle::Logarithmic(50.0)` | 50ms log smoothing; correct for gain/dB params |
