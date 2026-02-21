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

// Export the plugin in VST3 and CLAP formats.
nih_export_clap!(GainPlugin);
nih_export_vst3!(GainPlugin);
