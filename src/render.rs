use nih_plug_egui::egui;

/// Perspective scale factor for a point at trail position `t`.
/// t = 0.0 → oldest (far, small), t = 1.0 → newest (near, full-size).
/// z_scale controls how deep the trail extends; larger = more perspective.
pub(crate) fn perspective_factor(t: f32, z_scale: f32) -> f32 {
    let z = (1.0 - t) * z_scale; // z=0 newest, z=z_scale oldest
    1.0 / (1.0 + z)
}

/// Linearly interpolate between two egui colors.
pub(crate) fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let lerp = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t) as u8 };
    // .r()/.g()/.b()/.a() return premultiplied bytes, so reconstruct as premultiplied.
    egui::Color32::from_rgba_premultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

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
