use super::design::*;
use macroquad::prelude::*;

pub(crate) fn dimensions(w: f32, h: f32) -> (f32, f32, f32) {
    let scale = (w / MIN.x).min(h / MIN.y).max(0.01);
    (w / scale, h / scale, scale)
}
pub(crate) fn size() -> Vec2 {
    let (w, h, _) = dimensions(screen_width(), screen_height());
    vec2(w, h)
}
pub(super) fn mouse() -> Vec2 {
    Vec2::from(mouse_position()) / dimensions(screen_width(), screen_height()).2
}
pub(crate) fn begin() {
    let s = size();
    set_camera(&Camera2D {
        target: s * 0.5,
        zoom: vec2(2. / s.x, 2. / s.y),
        ..Default::default()
    });
}
pub(super) fn center(s: Vec2, w: f32, h: f32) -> Rect {
    Rect::new((s.x - w) * 0.5, (s.y - h) * 0.5, w, h)
}
pub(super) fn fit(s: Vec2, ratio: f32) -> Rect {
    let h = s.y.min(s.x / ratio);
    center(s, h * ratio, h)
}
pub(super) fn inset(r: Rect, d: f32) -> Rect {
    Rect::new(r.x + d, r.y + d, r.w - 2. * d, r.h - 2. * d)
}
pub(crate) fn regions(s: Vec2) -> (Rect, Rect) {
    let split = s.x * 0.685;
    (
        Rect::new(split, 140., s.x - split - EDGE, s.y - 204.),
        Rect::new(320., 154., split - 350., s.y - 234.),
    )
}
pub(crate) fn preview_origin(area: Rect, s: Vec2) -> Vec2 {
    vec2(area.center().x, s.y * 0.80)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn landscape_fit_never_crops_even_portrait_exports() {
        for (w, h) in [
            (1280., 720.),
            (3440., 1440.),
            (1920., 1200.),
            (2560., 1440.),
        ] {
            let (x, y, k) = dimensions(w, h);
            let s = vec2(x, y);
            assert!((s * k - vec2(w, h)).length() < 0.001);
            let (a, b) = regions(s);
            assert!(!a.overlaps(&b));
            for ratio in [16. / 9., 1., 9. / 16.] {
                let r = fit(s, ratio);
                assert!(r.x >= -0.001 && r.y >= -0.001);
                assert!((r.w / r.h - ratio).abs() < 0.001);
            }
        }
    }
}
