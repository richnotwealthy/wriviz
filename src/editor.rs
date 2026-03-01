use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, EguiState};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::visualizers::{Visualizer, VisualizerMode, WaveformTrail};

struct EditorState {
    sample_buffer: Arc<Mutex<VecDeque<f32>>>,
    active_mode: VisualizerMode,
}

pub(crate) fn create_editor(
    editor_state: Arc<EguiState>,
    sample_buffer: Arc<Mutex<VecDeque<f32>>>,
) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        editor_state,
        EditorState {
            sample_buffer,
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
