# Wriviz Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Transform the Demo Gain plugin into Wriviz — a pass-through VST3/CLAP plugin that renders a live 3D waveform trail in its editor window.

**Architecture:** All code lives in `src/lib.rs`. Audio samples flow from `process()` into a pre-allocated `Arc<Mutex<VecDeque<f32>>>` using `try_lock` to avoid blocking the audio thread. The editor reads the buffer each frame and renders the active visualizer via a `Visualizer` trait.

**Tech Stack:** Rust, nih-plug, nih-plug-egui (egui), no new dependencies.

---

### Task 1: Strip gain, rename types, update metadata

**Files:**
- Modify: `src/lib.rs`

Everything in this task is pure deletion + renaming. Do not add any new logic yet. The goal is a compiling pass-through stub with new names.

**Step 1: Replace the entire contents of `src/lib.rs`**

Write this exact file (all gain code is gone, all types renamed, editor is a placeholder):

```rust
use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, EguiState};
use std::sync::Arc;

// ─── Params ──────────────────────────────────────────────────────────────────

#[derive(Params)]
struct WrivizParams {
    // EguiState persists window size/position in the DAW project.
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,
}

impl Default for WrivizParams {
    fn default() -> Self {
        Self {
            // 600×400 gives the visualizer room to breathe.
            editor_state: EguiState::from_size(600, 400),
        }
    }
}

// ─── Plugin ──────────────────────────────────────────────────────────────────

struct WrivizPlugin {
    params: Arc<WrivizParams>,
}

impl Default for WrivizPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(WrivizParams::default()),
        }
    }
}

impl Plugin for WrivizPlugin {
    const NAME: &'static str = "Wriviz";
    const VENDOR: &'static str = "Wriviz";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn process(
        &mut self,
        _buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Pass-through: audio is not modified.
        ProcessStatus::Normal
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        create_egui_editor(
            self.params.editor_state.clone(),
            (),
            |_ctx, _state| {},
            |_egui_ctx, _setter, _state| {
                // Placeholder — visualizer wired in Task 3.
            },
        )
    }
}

impl ClapPlugin for WrivizPlugin {
    const CLAP_ID: &'static str = "com.wriviz.wriviz";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("3D audio visualizer for content creators");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Utility];
}

impl Vst3Plugin for WrivizPlugin {
    // 16-byte unique ID — must not change after shipping or hosts lose the plugin.
    const VST3_CLASS_ID: [u8; 16] = *b"WrivizVisualizer";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx];
}

nih_export_clap!(WrivizPlugin);
nih_export_vst3!(WrivizPlugin);
```

**Step 2: Build**

```bash
cargo build
```

Expected: compiles with 0 errors. May warn about unused `setter` — that's fine.

**Step 3: Commit**

```bash
git add src/lib.rs
git commit -m "refactor: rename to WrivizPlugin, remove gain, stub pass-through"
```

---

### Task 2: Add sample buffer + audio capture

**Files:**
- Modify: `src/lib.rs`

**Step 1: Add imports at the top of the file**

After `use std::sync::Arc;` add:

```rust
use std::collections::VecDeque;
use std::sync::Mutex;
```

**Step 2: Add `BUFFER_CAP` constant and update `WrivizPlugin`**

Add this constant just before `struct WrivizPlugin`:

```rust
// 8192 samples ≈ 185ms at 44.1kHz — enough trail depth.
const BUFFER_CAP: usize = 8192;
```

Add `sample_buffer` field to the struct:

```rust
struct WrivizPlugin {
    params: Arc<WrivizParams>,
    sample_buffer: Arc<Mutex<VecDeque<f32>>>,
}
```

**Step 3: Update `Default for WrivizPlugin`**

Pre-fill the buffer with zeros so `push_back`/`pop_front` in `process()` never allocates (the `assert_process_allocs` feature would otherwise panic):

```rust
impl Default for WrivizPlugin {
    fn default() -> Self {
        // Pre-fill to BUFFER_CAP so capacity is already allocated.
        // process() will always pop_front + push_back, never growing.
        let mut buf = VecDeque::with_capacity(BUFFER_CAP);
        for _ in 0..BUFFER_CAP {
            buf.push_back(0.0f32);
        }
        Self {
            params: Arc::new(WrivizParams::default()),
            sample_buffer: Arc::new(Mutex::new(buf)),
        }
    }
}
```

**Step 4: Update `process()` to capture audio**

Replace the pass-through stub with:

```rust
fn process(
    &mut self,
    buffer: &mut Buffer,
    _aux: &mut AuxiliaryBuffers,
    _context: &mut impl ProcessContext<Self>,
) -> ProcessStatus {
    for channel_samples in buffer.iter_samples() {
        // Average all channels to a single mono sample for the visualizer.
        let mut sum = 0.0f32;
        let mut count = 0u32;
        for sample in channel_samples {
            sum += *sample;
            count += 1;
        }
        let mono = if count > 0 { sum / count as f32 } else { 0.0 };

        // try_lock: if the GUI thread holds the lock, skip this frame.
        // A missing display sample is invisible; blocking would be catastrophic.
        if let Ok(mut buf) = self.sample_buffer.try_lock() {
            buf.pop_front();   // remove oldest (buffer stays at BUFFER_CAP)
            buf.push_back(mono); // add newest
        }
    }
    ProcessStatus::Normal
}
```

**Step 5: Pass sample buffer into the editor**

Update `editor()` to pass the buffer as user state:

```rust
fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        self.params.editor_state.clone(),
        self.sample_buffer.clone(),  // user state = the shared buffer
        |_ctx, _state| {},
        |_egui_ctx, _setter, _sample_buffer| {
            // Placeholder — visualizer wired in Task 3.
        },
    )
}
```

**Step 6: Build**

```bash
cargo build
```

Expected: 0 errors.

**Step 7: Commit**

```bash
git add src/lib.rs
git commit -m "feat: add sample buffer and audio capture in process()"
```

---

### Task 3: Visualizer trait + WaveformTrail stub

**Files:**
- Modify: `src/lib.rs`

**Step 1: Add the `Visualizer` trait and `VisualizerMode` enum**

Insert this block near the top of the file, after the `use` statements and before `WrivizParams`:

```rust
// ─── Visualizer Trait ────────────────────────────────────────────────────────
// Each visualization implements this trait. Adding a new visualization =
// add a variant to VisualizerMode + a struct implementing this trait.

trait Visualizer {
    fn name(&self) -> &'static str;
    fn draw(&self, ui: &mut egui::Ui, samples: &VecDeque<f32>);
}

// ─── Visualizer Modes ────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum VisualizerMode {
    WaveformTrail,
    // Future: AmplitudeBars, AbstractShape, etc.
}
```

**Step 2: Add `EditorState` struct**

This is the user state passed to `create_egui_editor`. It holds the shared buffer and the currently selected mode (local to the editor window session):

```rust
// ─── Editor State ─────────────────────────────────────────────────────────────

struct EditorState {
    sample_buffer: Arc<Mutex<VecDeque<f32>>>,
    active_mode: VisualizerMode,
}
```

**Step 3: Add `WaveformTrail` stub**

```rust
// ─── WaveformTrail ───────────────────────────────────────────────────────────

struct WaveformTrail;

impl Visualizer for WaveformTrail {
    fn name(&self) -> &'static str {
        "Waveform Trail"
    }

    fn draw(&self, ui: &mut egui::Ui, _samples: &VecDeque<f32>) {
        // Stub: just fill the area so we can verify wiring before adding math.
        let rect = ui.available_rect_before_wrap();
        ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgb(10, 20, 40));
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "WaveformTrail (stub)",
            egui::FontId::proportional(16.0),
            egui::Color32::WHITE,
        );
    }
}
```

**Step 4: Update `editor()` to use `EditorState`**

```rust
fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        self.params.editor_state.clone(),
        EditorState {
            sample_buffer: self.sample_buffer.clone(),
            active_mode: VisualizerMode::WaveformTrail,
        },
        |_ctx, _state| {},
        |egui_ctx, _setter, state| {
            egui_ctx.request_repaint(); // drive continuous animation at display refresh rate

            egui::CentralPanel::default().show(egui_ctx, |ui| {
                // Tab strip — click to switch visualizers.
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut state.active_mode,
                        VisualizerMode::WaveformTrail,
                        WaveformTrail.name(),
                    );
                    // Add more tabs here as modes are implemented.
                });

                ui.separator();

                // Draw the active visualizer.
                let guard = state.sample_buffer.lock().unwrap();
                match state.active_mode {
                    VisualizerMode::WaveformTrail => WaveformTrail.draw(ui, &guard),
                }
            });
        },
    )
}
```

**Step 5: Build**

```bash
cargo build
```

Expected: 0 errors.

**Step 6: Commit**

```bash
git add src/lib.rs
git commit -m "feat: add Visualizer trait, VisualizerMode, WaveformTrail stub, tab strip"
```

---

### Task 4: WaveformTrail perspective projection

**Files:**
- Modify: `src/lib.rs`

**Step 1: Extract the perspective factor as a testable helper**

Add this function near the bottom of the file (before the `#[cfg(test)]` block you'll write next):

```rust
// ─── Rendering Helpers ───────────────────────────────────────────────────────

/// Perspective scale factor for a point at trail position `t`.
/// t = 0.0 → oldest (far, small), t = 1.0 → newest (near, full-size).
/// z_scale controls how deep the trail extends; larger = more perspective.
fn perspective_factor(t: f32, z_scale: f32) -> f32 {
    let z = (1.0 - t) * z_scale; // z=0 newest, z=z_scale oldest
    1.0 / (1.0 + z)
}

/// Linearly interpolate between two egui colors.
fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let lerp = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t) as u8 };
    egui::Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}
```

**Step 2: Write tests for the helpers**

Add a `#[cfg(test)]` block at the bottom of the file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_sample_has_largest_perspective_factor() {
        let newest = perspective_factor(1.0, 4.0);
        let oldest = perspective_factor(0.0, 4.0);
        assert!(newest > oldest, "newest must appear larger than oldest");
        assert!((newest - 1.0).abs() < f32::EPSILON, "newest factor must be exactly 1.0");
    }

    #[test]
    fn oldest_sample_factor_matches_formula() {
        // t=0, z_scale=4 → z=4 → factor = 1/(1+4) = 0.2
        let f = perspective_factor(0.0, 4.0);
        assert!((f - 0.2).abs() < 0.001);
    }

    #[test]
    fn lerp_color_at_zero_returns_first() {
        let red = egui::Color32::from_rgba_unmultiplied(255, 0, 0, 255);
        let blue = egui::Color32::from_rgba_unmultiplied(0, 0, 255, 255);
        let result = lerp_color(red, blue, 0.0);
        assert_eq!(result.r(), 255);
        assert_eq!(result.b(), 0);
    }

    #[test]
    fn lerp_color_midpoint() {
        let black = egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0);
        let white = egui::Color32::from_rgba_unmultiplied(254, 254, 254, 254);
        let mid = lerp_color(black, white, 0.5);
        assert_eq!(mid.r(), 127);
        assert_eq!(mid.a(), 127);
    }
}
```

**Step 3: Run tests — verify they pass**

```bash
cargo test
```

Expected: 4 tests pass.

**Step 4: Replace the `WaveformTrail::draw` stub with the full implementation**

Replace the entire `impl Visualizer for WaveformTrail` block:

```rust
impl Visualizer for WaveformTrail {
    fn name(&self) -> &'static str {
        "Waveform Trail"
    }

    fn draw(&self, ui: &mut egui::Ui, samples: &VecDeque<f32>) {
        let painter = ui.painter();
        let rect = ui.available_rect_before_wrap();

        // Dark background
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(8, 10, 20));

        if samples.is_empty() {
            return;
        }

        // Tuning constants
        const Z_SCALE: f32 = 4.0;   // depth of the trail (larger = more perspective)
        const AMP_SCALE: f32 = 120.0; // amplitude → horizontal pixels at full scale
        const STRIDE: usize = 4;     // render every Nth sample (performance)

        // The horizon is where the trail vanishes (upper portion of rect).
        let horizon_y = rect.min.y + rect.height() * 0.20;
        // The base is where the newest samples appear (lower portion).
        let base_y = rect.max.y - rect.height() * 0.05;
        let cx = rect.center().x;

        // Collect strided samples: index 0 = oldest, last = newest.
        let pts: Vec<f32> = samples.iter().step_by(STRIDE).copied().collect();
        let total = pts.len().saturating_sub(1).max(1);

        let mut prev: Option<(egui::Pos2, egui::Color32)> = None;

        for (i, &s) in pts.iter().enumerate() {
            // t: 0.0 = oldest/far, 1.0 = newest/near
            let t = i as f32 / total as f32;
            let p = perspective_factor(t, Z_SCALE);

            // Perspective: amplitude narrows toward the horizon
            let screen_x = cx + s * AMP_SCALE * p;

            // Y: newest at base, oldest converge at horizon
            let screen_y = horizon_y + p * (base_y - horizon_y);

            let pos = egui::pos2(screen_x, screen_y);

            // Color: dim indigo (old/far) → bright cyan (new/near)
            let color = egui::Color32::from_rgba_unmultiplied(
                (p * 60.0) as u8,
                (p * 200.0) as u8,
                255,
                (p * 200.0 + 55.0) as u8,
            );

            if let Some((prev_pos, prev_color)) = prev {
                let seg_color = lerp_color(prev_color, color, 0.5);
                let thickness = (p * 2.0).max(0.5);
                painter.line_segment([prev_pos, pos], egui::Stroke::new(thickness, seg_color));
            }

            prev = Some((pos, color));
        }
    }
}
```

**Step 5: Build**

```bash
cargo build
```

Expected: 0 errors.

**Step 6: Run tests**

```bash
cargo test
```

Expected: 4 tests pass.

**Step 7: Commit**

```bash
git add src/lib.rs
git commit -m "feat: implement WaveformTrail 3D perspective projection"
```

---

### Task 5: Bundle and verify

**Files:** none

**Step 1: Build release bundle**

```bash
cargo xtask bundle wriviz --release
```

Expected: `target/bundled/Wriviz.vst3` directory created.

**Step 2: Install to Ableton**

```bash
cp -r "target/bundled/Wriviz.vst3" ~/Library/Audio/Plug-Ins/VST3/
```

**Step 3: Manual smoke test**

1. Relaunch Ableton Live (or rescan plugins)
2. Verify "Wriviz" appears in the plugin browser
3. Drop onto an audio track playing audio
4. Open the plugin window
5. Confirm you see a dark background with a cyan waveform trail animating with the audio
6. Confirm audio passes through unchanged (listen, check meters)

**Step 4: Commit**

```bash
git commit --allow-empty -m "chore: v1 wriviz waveform trail complete"
```

---

## Visual tuning (after smoke test)

If the trail looks too narrow/wide, adjust `AMP_SCALE` in `WaveformTrail::draw`.
If the trail is too short/long in depth, adjust `Z_SCALE`.
If performance is poor (UI lag), increase `STRIDE`.
If colors are wrong, tweak the `Color32::from_rgba_unmultiplied` channels.

These are all single-constant changes — no structural changes needed.
