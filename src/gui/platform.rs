//! Window-system operations stay outside the declarative views.
use super::design::MIN;
use macroquad::prelude::*;

use std::{
    cell::Cell,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct WindowSize(Cell<Resize>);

#[derive(Default, Clone, Copy)]
struct Resize {
    observed: Option<(Vec2, f32)>,
    pending: Option<Instant>,
}

impl WindowSize {
    pub fn enforce(&self) {
        let mut state = self.0.get();
        let (w, h) = miniquad::window::screen_size();
        if let Some((width, height)) = state.observe(vec2(w, h), screen_dpi_scale(), Instant::now())
        {
            miniquad::window::set_window_size(width, height);
        }
        self.0.set(state);
    }
}

impl Resize {
    fn observe(&mut self, pixels: Vec2, dpi: f32, now: Instant) -> Option<(u32, u32)> {
        if self.observed != Some((pixels, dpi)) {
            // Apply the initial DPI correction immediately. During interactive resize
            // let the compositor own the bounds until configure events settle.
            let initial = self.observed.is_none();
            self.observed = Some((pixels, dpi));
            self.pending = Some(if initial {
                now
            } else {
                now + Duration::from_millis(220)
            });
        }
        if now < self.pending? {
            return None;
        }
        // Consume even if the compositor refuses the request.
        self.pending = None;
        if dpi <= 0. || !dpi.is_finite() {
            return None;
        }
        let logical = pixels / dpi;
        let target = correction(logical.x, logical.y)?;
        // Keep untouched axes pixel-exact and round minimum bounds outwards.
        let physical = (target * dpi).round().max((MIN * dpi).ceil());
        (physical != pixels).then_some((physical.x as u32, physical.y as u32))
    }
}

fn correction(w: f32, h: f32) -> Option<Vec2> {
    if w <= 0. || h <= 0. || (w >= MIN.x && h >= MIN.y && w > h) {
        return None;
    }
    let width = w.max(MIN.x);
    // Limit height on portrait monitors, where growing the width can be refused.
    let height = if h >= width {
        (width * MIN.y / MIN.x).round()
    } else {
        h
    };
    Some(vec2(width, height.max(MIN.y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_drag_settles_once_even_if_resize_is_refused() {
        let mut state = Resize::default();
        let t = Instant::now();
        assert_eq!(state.observe(vec2(1280., 720.), 1.25, t), Some((1600, 900)));
        for i in 0..40 {
            assert_eq!(
                state.observe(
                    vec2(1600. - i as f32, 937.),
                    1.25,
                    t + Duration::from_millis(i * 25)
                ),
                None
            );
        }
        let last = vec2(1561., 937.);
        assert_eq!(
            state.observe(last, 1.25, t + Duration::from_secs(2)),
            Some((1600, 937))
        );
        assert_eq!(state.observe(last, 1.25, t + Duration::from_secs(3)), None);
    }
    #[test]
    fn resize_converges_and_leaves_minimized_windows_alone() {
        for (w, h) in [(480., 640.), (1600., 1600.), (1280., 2100.), (1500., 640.)] {
            let size = correction(w, h).unwrap();
            assert!(size.x >= MIN.x && size.y >= MIN.y && size.x > size.y);
            assert_eq!(correction(size.x, size.y), None);
        }
        assert_eq!(correction(0., 0.), None);
        assert_eq!(correction(3440., 1440.), None);
    }
}
