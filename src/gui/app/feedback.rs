use super::*;

#[derive(Default)]
pub(super) struct Motion {
    last: Vec<(Rect, Paint)>,
    level: f32,
    closing: bool,
}
impl Motion {
    pub fn closing(&self) -> bool {
        self.closing
    }
    pub fn update(&mut self, f: &mut Frame, dt: f32) {
        let delta = dt.min(0.05) / CLOSED;
        self.closing = !f.modal && self.level > 0.;
        if f.modal {
            self.level = (self.level + delta).min(1.);
            self.last.clear();
            self.last.extend_from_slice(&f.paint[f.overlay..]);
        } else if self.closing {
            self.level = (self.level - delta).max(0.);
            if self.level == 0. {
                self.last.clear();
                self.closing = false;
                return;
            }
            f.overlay = f.paint.len();
            f.paint.extend_from_slice(&self.last);
            f.hits.clear();
            f.scroll.clear();
            f.modal = true;
        } else {
            return;
        }
        let alpha = 1. - (1. - self.level).powi(3);
        for (_, paint) in &mut f.paint[f.overlay..] {
            match paint {
                Paint::Shape(_, color)
                | Paint::Image(_, color, _)
                | Paint::Solid(color)
                | Paint::Text(_, _, color) => color.a *= alpha,
            }
        }
    }
}
pub(super) fn pointer(f: &mut Frame) {
    let p = layout::mouse();
    if let Some(h) = f
        .hits
        .iter()
        .rev()
        .find(|h| h.contains(p) && h.slider.is_none())
    {
        let r = h.rect;
        let down = is_mouse_button_down(MouseButton::Left);
        let tint = if down {
            Color { a: 0.22, ..BLACK }
        } else {
            Color { a: 0.10, ..WHITE }
        };
        f.shape(r, Shape::Button, tint);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closing_traps_clicks_and_reopening_reverses_fade() {
        let mut motion = Motion::default();
        let mut f = Frame::new(MIN, false);
        f.dialog(400., 320.);
        motion.update(&mut f, 0.05);
        let initial = motion.level;
        let mut base = Frame::new(MIN, false);
        base.hit(Rect::default(), Msg::Save);
        motion.update(&mut base, 0.02);
        assert!(motion.closing() && base.hits.is_empty() && motion.level < initial);
        let mut reopened = Frame::new(MIN, false);
        reopened.dialog(400., 320.);
        motion.update(&mut reopened, 0.02);
        assert!(!motion.closing());
        assert!((motion.level - initial).abs() < 0.001);
    }
}
