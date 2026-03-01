use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, EguiState};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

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

// ─── Editor State ────────────────────────────────────────────────────────────

struct EditorState {
    sample_buffer: Arc<Mutex<VecDeque<f32>>>,
    active_mode: VisualizerMode,
}

// ─── WaveformTrail ───────────────────────────────────────────────────────────

struct WaveformTrail;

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
        const Z_SCALE: f32 = 4.0;     // depth of the trail (larger = more perspective)
        const AMP_SCALE: f32 = 120.0;  // amplitude → horizontal pixels at full scale
        const STRIDE: usize = 4;       // render every Nth sample (performance)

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

// 8192 samples ≈ 185ms at 44.1kHz — enough trail depth.
const BUFFER_CAP: usize = 8192;

struct WrivizPlugin {
    params: Arc<WrivizParams>,
    sample_buffer: Arc<Mutex<VecDeque<f32>>>,
}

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

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        create_egui_editor(
            self.params.editor_state.clone(),
            EditorState {
                sample_buffer: self.sample_buffer.clone(),
                active_mode: VisualizerMode::WaveformTrail,
            },
            |_ctx, _state| {},
            |egui_ctx, _setter, state| {
                egui_ctx.request_repaint(); // drive continuous animation

                egui::CentralPanel::default().show(egui_ctx, |ui| {
                    // Tab strip — click to switch visualizers.
                    ui.horizontal(|ui| {
                        ui.selectable_value(
                            &mut state.active_mode,
                            VisualizerMode::WaveformTrail,
                            WaveformTrail.name(),
                        );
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
    // .r()/.g()/.b()/.a() return premultiplied bytes, so reconstruct as premultiplied.
    egui::Color32::from_rgba_premultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

// ─── Exports ─────────────────────────────────────────────────────────────────

nih_export_clap!(WrivizPlugin);
nih_export_vst3!(WrivizPlugin);

// ─── Tests ───────────────────────────────────────────────────────────────────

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
        let red = egui::Color32::from_rgba_premultiplied(255, 0, 0, 255);
        let blue = egui::Color32::from_rgba_premultiplied(0, 0, 255, 255);
        let result = lerp_color(red, blue, 0.0);
        assert_eq!(result.r(), 255);
        assert_eq!(result.b(), 0);
    }

    #[test]
    fn lerp_color_midpoint() {
        let black = egui::Color32::from_rgba_premultiplied(0, 0, 0, 0);
        let white = egui::Color32::from_rgba_premultiplied(254, 254, 254, 254);
        let mid = lerp_color(black, white, 0.5);
        assert_eq!(mid.r(), 127);
        assert_eq!(mid.a(), 127);
    }
}
