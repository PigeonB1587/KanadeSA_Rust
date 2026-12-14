//! Window-system operations stay outside the declarative views.
use super::design::MIN;
use macroquad::prelude::*;

pub(crate) fn enforce_size() {
    if let Some(size) = correction(screen_width(), screen_height()) {
        request_new_screen_size(size.x, size.y);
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
