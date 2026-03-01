mod waveform_trail;

pub(crate) use waveform_trail::WaveformTrail;

use nih_plug_egui::egui;
use std::collections::VecDeque;

/// Each visualization implements this trait. Adding a new visualization =
/// add a variant to VisualizerMode + a struct implementing this trait.
pub(crate) trait Visualizer {
    fn name(&self) -> &'static str;
    fn draw(&self, ui: &mut egui::Ui, samples: &VecDeque<f32>);
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum VisualizerMode {
    WaveformTrail,
    // Future: AmplitudeBars, AbstractShape, etc.
}
