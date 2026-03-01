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
