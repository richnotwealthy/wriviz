# Demo Gain VST3 Plugin — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a VST3 gain plugin with a custom egui GUI using nih-plug and Rust, deployable to Ableton Live on macOS.

**Architecture:** Single Rust library crate in a Cargo workspace alongside an `xtask` build helper. `GainPlugin` implements nih-plug's `Plugin` trait; `GainPluginParams` holds the gain parameter and editor state. Audio processing runs in `process()`, the GUI is registered as an `Editor` via `nih_plug_egui`.

**Tech Stack:** Rust (stable), nih-plug (git), nih-plug-egui (git), cargo xtask bundler

---

## Rust / nih-plug Concepts Reference

Keep this handy while implementing:

| Concept | What it means |
|---|---|
| `Arc<T>` | Shared ownership across threads. `clone()` is cheap (increments a counter, doesn't copy data). |
| `impl Trait` | "Anything that implements this trait". `Arc<dyn Params>` = any Params implementor. |
| `#[derive(...)]` | Auto-generates trait impls at compile time. `#[derive(Params)]` is a nih-plug proc macro. |
| `&'static str` | A string literal baked into the binary. Used for plugin metadata. |
| `NonZeroU32::new(2)` | Returns `Option<NonZeroU32>` — `new(0)` returns `None`. Use `new(2)` for stereo. |
| `smoothed.next()` | Advances the param smoother by one sample. Call once per sample frame, not per buffer. |
| `FloatParam` | Stores values in **linear** domain internally. dB display is handled by formatters. |
| `ProcessStatus::Normal` | Tell the DAW "I processed audio, keep calling me". |

---

## Task 1: Verify and install Rust toolchain

**Files:** None (environment setup)

**Step 1: Check if Rust is installed**

```bash
rustup --version && cargo --version
```

Expected: version numbers printed. If `command not found`, continue to Step 2. Otherwise skip to Task 2.

**Step 2: Install Rust via rustup**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the prompts (choose default). Then either restart your terminal or run:

```bash
source ~/.cargo/env
```

**Step 3: Verify**

```bash
cargo --version && rustc --version
```

Expected: both print version numbers, e.g. `cargo 1.84.0`.

---

## Task 2: Set up workspace scaffold

**Files:**
- Create: `Cargo.toml`
- Create: `bundler.toml`
- Create: `.cargo/config.toml`
- Create: `.gitignore`
- Create: `xtask/Cargo.toml`
- Create: `xtask/src/main.rs`
- Create: `src/lib.rs` (placeholder)

**Step 1: Create the workspace Cargo.toml**

Create `/Users/richiem/projects/nih-plug-demo/Cargo.toml`:

```toml
[workspace]
# "." = this crate is itself a workspace member; "xtask" = the build helper
members = [".", "xtask"]
resolver = "2"

[package]
name = "demo_gain"
version = "0.1.0"
edition = "2021"

[lib]
# cdylib = C-compatible dynamic library, required for VST3/CLAP
crate-type = ["cdylib"]

[dependencies]
# assert_process_allocs = panics if you allocate on the audio thread (a common bug)
nih-plug = { git = "https://github.com/robbert-vdh/nih-plug.git", features = ["assert_process_allocs"] }
nih-plug-egui = { git = "https://github.com/robbert-vdh/nih-plug.git" }
```

**Step 2: Create bundler.toml**

```toml
# Key = Rust package name (underscores). Value = display name in the DAW.
[demo_gain]
name = "Demo Gain"
```

**Step 3: Create .cargo/config.toml** (enables `cargo xtask` shorthand)

```toml
[alias]
xtask = "run --package xtask --"
```

**Step 4: Create xtask/Cargo.toml**

```toml
[package]
name = "xtask"
version = "0.1.0"
edition = "2021"

[dependencies]
nih_plug_xtask = { git = "https://github.com/robbert-vdh/nih-plug.git" }
```

**Step 5: Create xtask/src/main.rs**

```rust
fn main() {
    nih_plug_xtask::main()
}
```

**Step 6: Create src/lib.rs placeholder**

```rust
// placeholder — filled in Task 3
```

**Step 7: Create .gitignore**

```
/target
```

**Step 8: Initialize git and verify the workspace compiles**

```bash
git init
cargo build
```

Expected: Cargo downloads deps and compiles. **First build takes several minutes** (nih-plug has many transitive deps). Subsequent builds are fast. End result: `Compiling demo_gain v0.1.0`.

**Step 9: Commit**

```bash
git add Cargo.toml Cargo.lock bundler.toml .cargo/ .gitignore xtask/ src/
git commit -m "chore: scaffold workspace with nih-plug and xtask"
```

---

## Task 3: Write the minimal plugin skeleton

**Files:**
- Modify: `src/lib.rs`

No tests this task — there's no logic to test yet. We're establishing the structure.

**Step 1: Replace src/lib.rs with the skeleton**

```rust
use nih_plug::prelude::*;
use std::sync::Arc;

// ─── Params ──────────────────────────────────────────────────────────────────
// #[derive(Params)] is a proc macro that registers each field with nih-plug's
// parameter system: DAW automation, preset save/load, MIDI learn — for free.

#[derive(Params)]
struct GainPluginParams {
    // Placeholder — gain param added in Task 4
}

impl Default for GainPluginParams {
    fn default() -> Self {
        Self {}
    }
}

// ─── Plugin ──────────────────────────────────────────────────────────────────
// Plugin is the core trait. Everything the DAW needs to know about your plugin
// is declared here as associated constants or implemented as methods.

struct GainPlugin {
    // Arc = thread-safe shared pointer. Both audio thread and GUI thread
    // hold a clone of this Arc — neither owns it exclusively.
    params: Arc<GainPluginParams>,
}

impl Default for GainPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(GainPluginParams::default()),
        }
    }
}

impl Plugin for GainPlugin {
    const NAME: &'static str = "Demo Gain";
    const VENDOR: &'static str = "Learning VST";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    // env! reads from Cargo.toml at compile time
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    // Audio I/O: stereo in, stereo out.
    // NonZeroU32::new(2) returns Option<NonZeroU32>; new(0) would return None.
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
        // Audio passes through unchanged — we add processing in Task 5
        ProcessStatus::Normal
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        // No GUI yet — added in Task 6
        None
    }
}

// Export the plugin in VST3 and CLAP formats.
// The VST3 UUID is derived from NAME + VENDOR, so it stays stable.
nih_export_clap!(GainPlugin);
nih_export_vst3!(GainPlugin);
```

**Step 2: Compile**

```bash
cargo build
```

Expected: Compiles cleanly. This is now a valid (passthrough) plugin.

**Step 3: Commit**

```bash
git add src/lib.rs
git commit -m "feat: add minimal plugin skeleton (passthrough)"
```

---

## Task 4: Add the gain parameter and unit tests (TDD)

**Files:**
- Modify: `src/lib.rs`

**Step 1: Add the `apply_gain` helper and its tests first**

Append to `src/lib.rs`, before `nih_export_clap!`:

```rust
// ─── Audio helper ────────────────────────────────────────────────────────────
// Extracted as a pure function so it can be unit tested without a plugin host.
fn apply_gain(buf: &mut [f32], gain: f32) {
    for s in buf.iter_mut() {
        *s *= gain;
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unity_gain_preserves_signal() {
        let mut buf = [0.5_f32, -0.5, 0.0, 1.0];
        apply_gain(&mut buf, 1.0);
        assert_eq!(buf, [0.5, -0.5, 0.0, 1.0]);
    }

    #[test]
    fn zero_gain_silences_signal() {
        let mut buf = [1.0_f32, -1.0, 0.5];
        apply_gain(&mut buf, 0.0);
        assert_eq!(buf, [0.0_f32, 0.0, 0.0]);
    }

    #[test]
    fn double_gain_doubles_amplitude() {
        let mut buf = [0.5_f32];
        apply_gain(&mut buf, 2.0);
        assert!((buf[0] - 1.0).abs() < f32::EPSILON);
    }
}
```

**Step 2: Run tests — should pass immediately**

```bash
cargo test
```

Expected: `test result: ok. 3 passed`.

**Step 3: Replace GainPluginParams with the real gain param**

Replace the empty `GainPluginParams` struct and its `Default` impl with:

```rust
#[derive(Params)]
struct GainPluginParams {
    // #[id = "gain"] is the stable preset ID. If you rename the field later,
    // keep this id the same or saved presets will lose the value.
    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for GainPluginParams {
    fn default() -> Self {
        Self {
            gain: FloatParam::new(
                "Gain",
                // Default: 0 dB = no change.
                // util::db_to_gain converts dB → linear multiplier (the unit
                // FloatParam uses internally).
                util::db_to_gain(0.0),
                // Skewed range: the knob feels logarithmic, which is natural
                // for dB. Min/max are in linear gain, not dB.
                FloatRange::Skewed {
                    min: util::db_to_gain(-30.0),
                    max: util::db_to_gain(30.0),
                    factor: FloatRange::gain_skew_factor(-30.0, 30.0),
                },
            )
            // Unit label shown in DAW
            .with_unit(" dB")
            // Display formatter: linear → dB string (2 decimal places)
            .with_value_to_string(formatters::v2s_f32_gain_to_db(2))
            // Input formatter: typed dB string → linear
            .with_string_to_value(formatters::s2v_f32_gain_to_db())
            // 50ms logarithmic smoothing — prevents zipper noise when the
            // knob moves. Logarithmic smoothing is correct for gain values.
            .with_smoother(SmoothingStyle::Logarithmic(50.0)),
        }
    }
}
```

**Step 4: Compile and run tests**

```bash
cargo test
```

Expected: Compiles cleanly, all 3 tests pass.

**Step 5: Commit**

```bash
git add src/lib.rs
git commit -m "feat: add gain FloatParam with dB display and 50ms smoothing"
```

---

## Task 5: Implement audio processing

**Files:**
- Modify: `src/lib.rs` (update `process()`)

**Step 1: Replace the process() stub**

In `impl Plugin for GainPlugin`, replace the placeholder `process()`:

```rust
fn process(
    &mut self,
    buffer: &mut Buffer,
    _aux: &mut AuxiliaryBuffers,
    _context: &mut impl ProcessContext<Self>,
) -> ProcessStatus {
    // iter_samples() yields one sample frame at a time.
    // Each frame = one sample per channel (L + R for stereo).
    for channel_samples in buffer.iter_samples() {
        // smoothed.next() returns the next interpolated gain value and
        // advances the smoother by one sample.
        // Call it once per frame (not per channel) for correct smoothing.
        let gain = self.params.gain.smoothed.next();

        for sample in channel_samples {
            *sample *= gain;
        }
    }

    ProcessStatus::Normal
}
```

**Step 2: Run tests**

```bash
cargo test
```

Expected: All 3 tests pass. (`apply_gain` is a separate function — still testable.)

**Step 3: Commit**

```bash
git add src/lib.rs
git commit -m "feat: implement per-sample gain processing with smoothing"
```

---

## Task 6: Add egui editor

**Files:**
- Modify: `src/lib.rs`

**Step 1: Add the egui import at the top of src/lib.rs**

After the existing `use` statements, add:

```rust
use nih_plug_egui::{create_egui_editor, egui, EguiState};
```

**Step 2: Add editor_state to GainPluginParams**

In the `GainPluginParams` struct, add after `gain`:

```rust
// EguiState stores the window size and open/closed state.
// #[persist] saves it in the DAW project (window reopens where you left it).
// It is NOT an audio parameter — no automation lane, no MIDI learn.
#[persist = "editor-state"]
pub editor_state: Arc<EguiState>,
```

**Step 3: Initialize editor_state in Default**

In `Default for GainPluginParams`, add to the struct literal:

```rust
// EguiState::from_size returns Arc<EguiState> — no Arc::new() needed.
editor_state: EguiState::from_size(300, 150),
```

**Step 4: Implement editor()**

In `impl Plugin for GainPlugin`, replace the `editor()` stub:

```rust
fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        // Window state — must come from params so it persists
        self.params.editor_state.clone(),
        // "User state" passed into the update closure.
        // We pass the whole params Arc so the GUI can read/write params.
        self.params.clone(),
        // initialize: called once when the editor window opens
        |_ctx, _state| {},
        // update: called every frame to draw the UI
        // - egui_ctx: the egui drawing context
        // - setter:   used to set param values (handles threading + undo)
        // - params:   our Arc<GainPluginParams>
        |egui_ctx, setter, params| {
            egui::CentralPanel::default().show(egui_ctx, |ui| {
                ui.heading("Demo Gain");
                ui.add_space(8.0);

                // ParamSlider binds directly to a FloatParam and handles:
                // - Automation lane highlighting in the DAW
                // - Right-click → reset to default
                // - MIDI learn
                // - Drag to change value
                ui.add(nih_plug_egui::widgets::ParamSlider::for_param(
                    &params.gain,
                    setter,
                ));

                ui.add_space(4.0);

                // Display current value as dB text.
                // params.gain.value() returns the linear gain (no smoothing).
                // util::gain_to_db() converts it back to dB for display.
                ui.label(format!(
                    "{:.2} dB",
                    util::gain_to_db(params.gain.value())
                ));
            });
        },
    )
}
```

**Step 5: Compile**

```bash
cargo build
```

Expected: Compiles cleanly. Common errors to watch for:
- `use of moved value` — add `move` before a closure if Rust complains a captured variable was moved
- Missing `Arc` around `EguiState` — `EguiState::from_size` already returns `Arc<EguiState>`, don't wrap it again

**Step 6: Run tests**

```bash
cargo test
```

Expected: All 3 tests pass.

**Step 7: Commit**

```bash
git add src/lib.rs
git commit -m "feat: add egui editor with param slider and dB readout"
```

---

## Task 7: Build VST3 bundle and load in Ableton Live

**Files:** None (build and deployment)

**Step 1: Build the release bundle**

```bash
cargo xtask bundle demo_gain --release
```

Expected output (abridged):
```
Bundling demo_gain v0.1.0
   Compiling demo_gain v0.1.0
    Finished release [optimized] target(s)
  Bundling Demo Gain.vst3
```

The bundle is written to `target/bundled/Demo Gain.vst3/`. This is a macOS bundle directory (looks like a single file in Finder).

> If the command fails with "no such package `demo_gain`", check that `name = "demo_gain"` in `Cargo.toml` matches exactly.

**Step 2: Install to the system VST3 folder**

```bash
cp -r "target/bundled/Demo Gain.vst3" ~/Library/Audio/Plug-Ins/VST3/
```

**Step 3: Load in Ableton Live**

1. Open Ableton Live
2. **Ableton menu → Preferences → Plug-Ins**
3. Confirm VST3 folder includes `~/Library/Audio/Plug-Ins/VST3`
4. Click **Rescan**
5. In the browser, search for **Demo Gain**
6. Drag it onto an audio track
7. Play audio — the signal should pass through
8. Open the plugin window — you should see the egui GUI with the slider and dB readout
9. Move the slider and confirm the volume changes

**Step 4: Re-deploy after code changes**

Any time you change `src/lib.rs`:

```bash
cargo xtask bundle demo_gain --release && \
  cp -r "target/bundled/Demo Gain.vst3" ~/Library/Audio/Plug-Ins/VST3/
```

Then in Ableton: close the plugin instrument/device and reopen it (or do a full Rescan if the plugin doesn't appear).

**Step 5: Final commit**

```bash
git add .
git commit -m "docs: add implementation plan"
```

---

## What's Next (Optional Extensions)

Once this is working, natural next steps for continued learning:

1. **VU meter** — add `Arc<AtomicF32>` to share peak level from the audio thread to the GUI. Introduces Rust's atomic types and multi-thread communication patterns.
2. **Dry/wet mix** — add a second `FloatParam` for mix amount. Practice with multiple params.
3. **CLAP format** — it's already exported (`nih_export_clap!`); just build with `--target-dir` for CLAP hosts.
4. **Custom knob widget** — draw a rotary knob in egui instead of a slider.
