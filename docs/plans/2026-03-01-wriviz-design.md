# Wriviz — Design Doc

**Date:** 2026-03-01
**Status:** Approved

## Overview

Transform the Demo Gain plugin into **Wriviz** — a VST3/CLAP audio visualizer plugin aimed at music producers who want low-effort, high-quality visuals for short-form video content (TikTok, Reels, etc.). Producers screen-record the plugin window while the visualizer reacts to audio in real-time.

V1 ships with a single 3D waveform trail visualization. The architecture is designed so that adding new visualizations requires only implementing one trait and adding one enum variant.

---

## Architecture

### Plugin identity

- Plugin renamed from "Demo Gain" to "Wriviz"
- Gain parameter removed; plugin is a **pass-through** (audio in = audio out, untouched)
- Plugin window enlarged to **600 × 400**
- Names updated throughout: `GainPlugin` → `WrivizPlugin`, `GainPluginParams` → `WrivizParams`

### Visualizer trait

```rust
trait Visualizer {
    fn name(&self) -> &'static str;
    fn draw(&self, ui: &mut egui::Ui, samples: &VecDeque<f32>);
}
```

Each visualization is a struct implementing this trait. No other interfaces needed.

### VisualizerMode enum

```rust
enum VisualizerMode {
    WaveformTrail,
    // AmplitudeBars,   // planned
    // AbstractShape,   // planned
}
```

Active mode is persisted in `WrivizParams` via `#[persist]` so the DAW saves the user's last selection.

The UI renders a tab strip at the top; switching is instant. Adding a new visualization = add a variant + implement the trait.

---

## Data Flow

```
audio thread (process())
    │
    ├─ average L+R to mono per sample frame
    ├─ try_lock the shared buffer (non-blocking)
    └─ push sample; pop front if buffer > cap (8,192 samples)

GUI thread (60fps repaint)
    │
    ├─ lock buffer, clone snapshot, release
    └─ pass snapshot to active visualizer's draw()
```

Shared buffer type: `Arc<Mutex<VecDeque<f32>>>`
Buffer cap: **8,192 samples** (~185ms at 44.1kHz — enough for a rich trail)
Audio thread uses `try_lock` — skips the write if the GUI holds the lock (a dropped display frame is acceptable).

---

## V1 Visualization: WaveformTrail

### Data mapping

| Dimension | Value |
|---|---|
| X | sample amplitude (−1.0 to 1.0) |
| Y | 0.0 (trail lies flat; may add slight tilt later) |
| Z | normalized buffer position (0.0 = oldest/far, 1.0 = newest/near) |

### Perspective projection

```
focal   = 400.0  (tunable)
z_near  = 1.0    (prevents division by zero)
depth   = z * z_scale  (z_scale spreads the trail in depth)

screen_x = cx + x * focal / (z_near + depth)
screen_y = cy + y * focal / (z_near + depth)
```

### Rendering

- Stride through buffer every N samples (default N=4) to keep line count reasonable at 60fps
- Draw `egui::Shape::line_segment` between consecutive projected points via `ui.painter()`
- Color: linear interpolation from dim cool (old) → bright warm (recent) — natural depth cue without lighting math
- No rotation in V1; may add slow auto-rotation as an option later

---

## UI Layout

```
┌─────────────────────────────────────────────┐
│  [WaveformTrail]  [AmplitudeBars] ...        │  ← tab strip (mode selector)
├─────────────────────────────────────────────┤
│                                             │
│           3D waveform trail                 │
│                                             │
│                                             │
└─────────────────────────────────────────────┘
```

Window: 600 × 400. Tab strip is shown even in V1 (just one tab) so the UI chrome is established.

---

## What's Removed

- `FloatParam gain` — removed entirely
- `apply_gain()` helper function — removed
- The 3 existing unit tests — removed (they tested apply_gain)
- dB readout label — removed

---

## File Structure

Everything stays in `src/lib.rs` for now (project convention). Suggested split when 3+ visualizers exist:

```
src/
  lib.rs              # plugin, params, editor
  visualizers/
    mod.rs            # Visualizer trait + VisualizerMode enum
    waveform_trail.rs
    amplitude_bars.rs
```

---

## Planned Next Steps (not in V1)

1. **AmplitudeBars** — FFT bins as 3D bars on a grid
2. **AbstractShape** — pulsing 3D geometry reacting to amplitude
3. Auto-rotation toggle
4. Color theme selection
5. Record-to-file / OBS integration notes
