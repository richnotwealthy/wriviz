# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Build (dev)
cargo build

# Run tests
cargo test

# Build release bundle and install to system VST3 folder
cargo xtask bundle wriviz --release
cp -r "target/bundled/Wriviz.vst3" ~/Library/Audio/Plug-Ins/VST3/
```

## E2E Testing

After code changes, verify end-to-end in Ableton Live:

1. `cargo build` — dev build is sufficient; produces `target/bundled/Wriviz.vst3`
2. In Ableton: Preferences → Plug-Ins → point VST3 custom folder to `target/bundled/`
3. Rescan if needed, then drop Wriviz onto a track with audio
4. Confirm: plugin UI opens, waveform trail animates with audio, tab strip responds to clicks

## Architecture

Idiomatic Rust module layout — each concern in its own file:

```
src/
  lib.rs                        # WrivizPlugin, Plugin/Clap/Vst3 impls, BUFFER_CAP, exports
  params.rs                     # WrivizParams + Default
  editor.rs                     # EditorState, create_editor() — tab strip UI
  render.rs                     # perspective_factor, lerp_color + tests
  visualizers/
    mod.rs                      # Visualizer trait, VisualizerMode enum, re-exports
    waveform_trail.rs           # WaveformTrail struct + Visualizer impl
```

**Module responsibilities:**

- **`lib.rs`** — `WrivizPlugin` struct, `Plugin`/`ClapPlugin`/`Vst3Plugin` trait impls, `BUFFER_CAP` constant, `nih_export_*!` macros. Delegates editor creation to `editor::create_editor()`.
- **`params.rs`** — `WrivizParams` with `#[derive(Params)]` and `#[persist = "..."]` for DAW-persisted state (window size).
- **`editor.rs`** — `create_editor()` function called from `Plugin::editor()`. Owns `EditorState` (private), renders the active visualizer each frame, tab strip for switching modes.
- **`render.rs`** — Pure rendering math (`perspective_factor`, `lerp_color`) with unit tests.
- **`visualizers/`** — `Visualizer` trait + `VisualizerMode` enum in `mod.rs`. Each visualizer is a separate file (e.g. `waveform_trail.rs`). Adding a new visualization = new file + variant in `VisualizerMode`.

**Audio processing** (`lib.rs`):
- `buffer.iter_samples()` yields one sample frame at a time (L+R for stereo)
- Wriviz is a pass-through — audio is not modified
- Each frame, L+R are averaged to mono and pushed to the shared `Arc<Mutex<VecDeque<f32>>>` sample buffer
- Audio thread uses `try_lock` — skips the write if GUI holds the lock (a dropped display frame is fine)
- `assert_process_allocs` feature is enabled — the process will panic if memory is allocated on the audio thread

**Visualizer pattern** (`visualizers/`):
- `Visualizer` trait: `name(&self) -> &'static str` + `draw(&self, ui, samples)`
- `VisualizerMode` enum lists available modes; add a variant + impl to add a new visualization
- Active mode stored in `EditorState` in `editor.rs`

**Build system:** `cargo xtask bundle` (aliased in `.cargo/config.toml`) calls `nih_plug_xtask::main()` from `xtask/src/main.rs`. The bundle produces a `.vst3` directory at `target/bundled/`.

## nih-plug Quick Reference

| Thing | How it works |
|---|---|
| `EguiState::from_size` | Returns `Arc<EguiState>` directly; don't wrap in `Arc::new` |
| `#[persist = "key"]` | Saves non-audio state in DAW project |
| `assert_process_allocs` | Panics on audio-thread allocation (keep enabled during dev) |
