## Status: In progress — renaming + planning Wriviz visualizer

## What was done this session
- Brainstormed and designed **Wriviz**: an audio visualizer VST3/CLAP plugin for content creators
- Renamed project from "Demo Gain" / `nih-plug-demo` to **Wriviz** / `wriviz`
  - `Cargo.toml`: `name = "wriviz"`
  - `bundler.toml`: `[wriviz]` / `name = "Wriviz"`
  - `CLAUDE.md`: updated build commands and architecture docs
- Design doc written: `docs/plans/2026-03-01-wriviz-design.md`

## What's next
Implementation plan (to be written via writing-plans skill), then implement:

1. **Remove gain param** — strip `FloatParam gain`, `apply_gain()`, unit tests
2. **Add sample buffer** — `Arc<Mutex<VecDeque<f32>>>` on plugin struct
3. **Capture audio** — `process()` averages L+R, `try_lock` pushes to buffer
4. **Visualizer trait + enum** — `trait Visualizer { name, draw }` + `VisualizerMode` enum
5. **WaveformTrail** — 3D perspective projection via egui Painter, color gradient
6. **Editor UI** — 600×400 window, tab strip at top, renders active visualizer
7. **Rename types** — `GainPlugin` → `WrivizPlugin`, `GainPluginParams` → `WrivizParams`
8. **Bundle + install** — `cargo xtask bundle wriviz --release`

## Design summary
- Pass-through plugin (audio unchanged); taps audio for display only
- Shared buffer: `Arc<Mutex<VecDeque<f32>>>`, cap 8192 samples
- Visualizer trait makes adding new visualizations a one-struct job
- V1: WaveformTrail — 3D waveform ribbon using perspective projection in egui

## Re-deploy after code changes
```bash
cargo xtask bundle wriviz --release && cp -r "target/bundled/Wriviz.vst3" ~/Library/Audio/Plug-Ins/VST3/
```
