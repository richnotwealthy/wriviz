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

nih_export_clap!(WrivizPlugin);
nih_export_vst3!(WrivizPlugin);
