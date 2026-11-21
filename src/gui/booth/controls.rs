//! Shared booth labels, buttons and sliders.

use super::*;

pub fn label(text: &str, x: f32, y: f32, size: u16, font: &Font, color: Color, width: f32) {
    fitted_label(text, x, y, size, font, color, width, false);
}

pub fn selected_label(text: &str, x: f32, y: f32, size: u16, font: &Font, width: f32) {
    fitted_label(text, x, y, size, font, WHITE, width, true);
}

pub(super) fn fitted_label(
    text: &str,
    x: f32,
    y: f32,
    size: u16,
    font: &Font,
    color: Color,
    width: f32,
    fixed_color: bool,
) {
    let mut fitted = text.to_owned();
    while !fitted.is_empty() && measure_text(&fitted, Some(font), size, 1.0).width > width {
        fitted.pop();
    }
    let draw = if fixed_color {
        crate::gui::widgets::paint::draw_text_fixed_color
    } else {
        crate::gui::widgets::paint::draw_text_ex
    };
    draw(
        &fitted,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

pub fn control_label(text: &str, r: Rect, size: u16, font: &Font, color: Color, centered: bool) {
    let mut fitted = text.to_owned();
    let available = (r.w - if centered { 8.0 } else { 16.0 }).max(0.0);
    while !fitted.is_empty() && measure_text(&fitted, Some(font), size, 1.0).width > available {
        fitted.pop();
    }
    if fitted.is_empty() {
        return;
    }
    let text = measure_text(&fitted, Some(font), size, 1.0);
    draw_text_ex(
        &fitted,
        if centered {
            r.x + (r.w - text.width) * 0.5
        } else {
            r.x + 8.0
        },
        r.y + (r.h - text.height) * 0.5 + text.offset_y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

pub(super) fn button_text_color(enabled: bool, active: bool) -> Color {
    if active {
        ACCENT
    } else if enabled {
        WHITE
    } else {
        GRAY
    }
}

pub(super) fn centered_button(
    title: &str,
    r: Rect,
    size: u16,
    font: &Font,
    mouse: Vec2,
    enabled: bool,
    active: bool,
    fill: Color,
) -> bool {
    let clicked = button_with_fill("", r, font, mouse, enabled, active, fill);
    control_label(
        title,
        r,
        size,
        font,
        button_text_color(enabled, active),
        true,
    );
    clicked
}

pub(super) fn button(
    title: &str,
    r: Rect,
    font: &Font,
    mouse: Vec2,
    enabled: bool,
    active: bool,
) -> bool {
    button_with_fill(title, r, font, mouse, enabled, active, CONTROL)
}

pub(super) fn button_with_fill(
    title: &str,
    r: Rect,
    font: &Font,
    mouse: Vec2,
    enabled: bool,
    active: bool,
    fill: Color,
) -> bool {
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        if active {
            Color::from_rgba(53, 44, 41, 255)
        } else {
            fill
        },
    );
    if active {
        draw_rectangle(r.x, r.y + r.h - 2.0, r.w, 2.0, ACCENT);
    }
    control_label(
        title,
        r,
        12,
        font,
        button_text_color(enabled, active),
        false,
    );
    // Inspector content commits taps on release so vertical scrolling never
    // changes a property. Toolbar and modal headers remain press buttons.
    let trigger = if CONTENT_BUTTONS.with(|value| value.get()) {
        is_mouse_button_released(MouseButton::Left) && CONTENT_TAP.with(|value| value.get())
    } else {
        is_mouse_button_pressed(MouseButton::Left)
    };
    let clicked = enabled && r.contains(mouse) && trigger;
    if clicked {
        crate::gui::audio::click();
    }
    clicked
}
thread_local! { pub(super) static CONTENT_BUTTONS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
thread_local! { pub(super) static CONTENT_TAP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

#[allow(clippy::too_many_arguments)]
pub(super) fn slider(
    title: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    x: f32,
    y: &mut f32,
    w: f32,
    font: &Font,
    mouse: Vec2,
    active: &mut Option<String>,
    start: &mut Option<(Vec2, f32)>,
) -> bool {
    let mut changed = false;
    let value_text = format!("{value:.2}");
    let value_width = measure_text(&value_text, Some(font), 11, 1.0).width;
    label(
        title,
        x,
        *y + 15.0,
        11,
        font,
        GRAY,
        (w - value_width - PANEL_PADDING).max(0.0),
    );
    label(
        &value_text,
        x + w - value_width,
        *y + 15.0,
        11,
        font,
        WHITE,
        value_width + 1.0,
    );
    let hit = Rect::new(x, *y + 18.0, w, 26.0);
    let track_x = x + 3.0;
    let track_width = (w - 6.0).max(1.0);
    if is_mouse_button_pressed(MouseButton::Left) && hit.contains(mouse) {
        *active = Some(title.into());
        *start = Some((mouse, *value));
    }
    if active.as_deref() == Some(title) && mouse.x > -9999.0 {
        let scrolling = start.is_some_and(|(point, _)| {
            let movement = mouse - point;
            movement.y.abs() > 7.0 && movement.y.abs() > movement.x.abs()
        });
        *value = if scrolling {
            let original = start.unwrap().1;
            *active = None;
            *start = None;
            original
        } else {
            min + ((mouse.x - track_x) / track_width).clamp(0.0, 1.0) * (max - min)
        };
        changed = true;
    }
    let t = ((*value - min) / (max - min).max(0.00001)).clamp(0.0, 1.0);
    draw_rectangle(track_x, *y + 30.0, track_width, 2.0, CONTROL);
    draw_rectangle(track_x, *y + 30.0, track_width * t, 2.0, ACCENT);
    draw_rectangle(
        track_x + track_width * t - 3.0,
        *y + 24.0,
        6.0,
        14.0,
        ACCENT,
    );
    *y += 48.0;
    changed
}
