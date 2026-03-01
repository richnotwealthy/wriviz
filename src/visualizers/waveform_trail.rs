use nih_plug_egui::egui;
use std::collections::VecDeque;

use super::Visualizer;
use crate::render::{lerp_color, perspective_factor};

pub(crate) struct WaveformTrail;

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
