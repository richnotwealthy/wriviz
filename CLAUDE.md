# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Build (dev)
cargo build

# Run tests
cargo test

# Build and install the VST3 bundle to Ableton Live
cargo xtask bundle wriviz --release
cp -r "target/bundled/Wriviz.vst3" ~/Library/Audio/Plug-Ins/VST3/
```

## Architecture

Everything is in `src/lib.rs` — one file, intentionally. This is a learning project.

**Three layers:**

1. **Params** (`WrivizParams`) — declares persisted (non-audio) state. `#[derive(Params)]` registers fields with nih-plug. Uses `#[persist = "..."]` for non-audio state (window size, active visualizer mode).

2. **Plugin** (`WrivizPlugin`) — implements the `Plugin` trait (audio I/O layout, `process()`, `editor()`), plus `ClapPlugin` and `Vst3Plugin` for format-specific metadata. Audio thread and GUI thread share params and the sample buffer via `Arc`.

3. **Editor** — returned from `editor()` via `create_egui_editor`. Renders the active visualizer each frame. Tab strip at top for switching visualizer modes.

**Audio processing pattern:**
- `buffer.iter_samples()` yields one sample frame at a time (L+R for stereo)
- Wriviz is a pass-through — audio is not modified
- Each frame, L+R are averaged to mono and pushed to the shared `Arc<Mutex<VecDeque<f32>>>` sample buffer
- Audio thread uses `try_lock` — skips the write if GUI holds the lock (a dropped display frame is fine)
- `assert_process_allocs` feature is enabled — the process will panic if memory is allocated on the audio thread

**Visualizer pattern:**
- `Visualizer` trait: `name(&self) -> &'static str` + `draw(&self, ui, samples)`
- `VisualizerMode` enum lists available modes; add a variant + impl to add a new visualization
- Active mode persisted in params so DAW saves the user's last selection

**Build system:** `cargo xtask bundle` (aliased in `.cargo/config.toml`) calls `nih_plug_xtask::main()` from `xtask/src/main.rs`. The bundle produces a `.vst3` directory at `target/bundled/`.

## nih-plug Quick Reference

| Thing | How it works |
|---|---|
| `EguiState::from_size` | Returns `Arc<EguiState>` directly; don't wrap in `Arc::new` |
| `#[persist = "key"]` | Saves non-audio state in DAW project |
| `assert_process_allocs` | Panics on audio-thread allocation (keep enabled during dev) |
