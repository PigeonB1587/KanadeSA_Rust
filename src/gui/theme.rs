//! Shared Day/Dark palette and transition.
use macroquad::prelude::*;
use std::cell::Cell;
pub const SURFACE: Color = Color::new(0.078, 0.082, 0.11, 0.98);
pub const PREVIEW_SURFACE: Color = SURFACE;
/// The fullscreen Preview backing lets 30% of the booth show through.
pub const PREVIEW_BACKDROP: Color = Color::new(0.13, 0.134, 0.16, 0.70);
thread_local! { static LIGHT: Cell<f32> = const { Cell::new(0.0) }; }
pub fn light_amount() -> f32 {
    LIGHT.with(Cell::get)
}
pub(crate) fn set_theme(light: bool) {
    LIGHT.with(|value| value.set(f32::from(light)));
}
pub fn update_theme(light: bool) {
    LIGHT.with(|value| {
        let target = f32::from(light);
        let blend = 1.0 - (-10.0 * get_frame_time().min(0.1)).exp();
        let next = value.get() + (target - value.get()) * blend;
        value.set(if (target - next).abs() < 0.001 {
            target
        } else {
            next
        });
    });
}
// Only semantic GUI chrome is recolored; artwork/textures and scene captures
// retain their original colors, including HSV picker/tint swatches.
pub fn surface(color: Color) -> Color {
    let amount = LIGHT.with(Cell::get);
    let max = color.r.max(color.g).max(color.b);
    let min = color.r.min(color.g).min(color.b);
    if max > 0.0 && max < 0.32 && max - min < 0.10 {
        // Keep panel surfaces light while separating controls, selected
        // fills and slider tracks with progressively stronger grays.
        let l = (1.04 - (color.r + color.g + color.b) / 3.0 * 1.35).clamp(0.60, 0.94);
        Color::new(
            color.r + (l - color.r) * amount,
            color.g + (l - color.g) * amount,
            color.b + (l - color.b) * amount,
            color.a,
        )
    } else {
        color
    }
}
pub(super) fn text_color(color: Color) -> Color {
    let amount = LIGHT.with(Cell::get);
    // Warm accents need a darker ink on Day's light-gray controls. Only
    // text/icons use this mapping; artwork, swatches and borders keep hue.
    if color.r > 0.6 && color.r > color.g && color.g > color.b + 0.12 && color.b < 0.5 {
        return Color::new(
            color.r + (0.48 - color.r) * amount,
            color.g + (0.20 - color.g) * amount,
            color.b + (0.055 - color.b) * amount,
            color.a,
        );
    }
    let neutral = color.r.max(color.g).max(color.b) - color.r.min(color.g).min(color.b) < 0.10;
    if neutral && color.r > 0.4 {
        let l = if color.r > 0.8 { 0.12 } else { 0.28 };
        Color::new(
            color.r + (l - color.r) * amount,
            color.g + (l - color.g) * amount,
            color.b + (l - color.b) * amount,
            color.a,
        )
    } else {
        color
    }
}
pub fn icon_color(color: Color) -> Color {
    text_color(color)
}
