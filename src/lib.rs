use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, EguiState};
use std::sync::Arc;

// ─── Params ──────────────────────────────────────────────────────────────────
// #[derive(Params)] is a proc macro that registers each field with nih-plug's
// parameter system: DAW automation, preset save/load, MIDI learn — for free.

#[derive(Params)]
struct GainPluginParams {
    // #[id = "gain"] is the stable preset ID. If you rename the field later,
    // keep this id the same or saved presets will lose the value.
    #[id = "gain"]
    pub gain: FloatParam,

    // EguiState stores the window size and open/closed state.
    // #[persist] saves it in the DAW project (window reopens where you left it).
    // It is NOT an audio parameter — no automation lane, no MIDI learn.
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,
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
            // EguiState::from_size returns Arc<EguiState> — no Arc::new() needed.
            editor_state: EguiState::from_size(300, 150),
        }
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
                apply_gain(std::slice::from_mut(sample), gain);
            }
        }

        ProcessStatus::Normal
    }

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
}

// ClapPlugin supplies CLAP-specific metadata on top of the base Plugin trait.
impl ClapPlugin for GainPlugin {
    const CLAP_ID: &'static str = "com.learning-vst.demo-gain";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A simple gain plugin");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Utility];
}

// Vst3Plugin supplies VST3-specific metadata on top of the base Plugin trait.
// The 16-byte class ID uniquely identifies this plugin to VST3 hosts.
impl Vst3Plugin for GainPlugin {
    const VST3_CLASS_ID: [u8; 16] = *b"DemoGainLearning";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx];
}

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

// Export the plugin in VST3 and CLAP formats.
nih_export_clap!(GainPlugin);
nih_export_vst3!(GainPlugin);
