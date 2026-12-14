use super::*;

#[derive(Default)]
pub(super) struct Motion {
    page: Option<(Mode, Section, Modal, Option<usize>, bool)>,
    rooms: [Vec<(Rect, Paint)>; 2],
    elapsed: f32,
    last: Vec<(Rect, Paint)>,
    level: f32,
    closing: bool,
}
impl Motion {
    pub fn navigate(
        &mut self,
        f: &mut Frame,
        studio: &Studio,
        modal: Modal,
        screen: &Screen,
        dt: f32,
    ) {
        let tab = f.inventory.map(|i| i.0);
        let page = (
            studio.mode,
            studio.section,
            modal,
            tab,
            matches!(screen, Screen::Hub),
        );
        if self.page != Some(page) {
            self.elapsed = 0.;
            self.page = Some(page);
        }
        self.elapsed += dt.min(0.05);
        if let (Some((id, start, end)), Screen::Wardrobe(style)) = (f.inventory, screen) {
            let room = usize::from(id != 0);
            self.rooms[room].clear();
            self.rooms[room].extend_from_slice(&f.paint[start..end]);
            let previous = &self.rooms[1 - room];
            let offset = style.lab() - if id == 0 { 1. } else { 0. };
            if offset != 0. {
                let incoming = 1. - offset.abs();
                let span = layout::regions(f.size).0.x;
                slide(&mut f.paint[start..end], offset * span, 1.);
                let n = f.paint.len();
                f.paint.extend_from_slice(previous);
                slide(&mut f.paint[n..], -offset.signum() * incoming * span, 1.);
                f.paint[start..].rotate_right(previous.len());
                f.paint
                    .insert(start, (Rect::default(), Paint::Viewport(true)));
                f.paint.insert(
                    end + previous.len() + 1,
                    (Rect::default(), Paint::Viewport(false)),
                );
                if f.modal {
                    f.overlay += previous.len() + 2;
                } else {
                    f.hits.retain(|h| matches!(h.msg, Msg::Back | Msg::Room(_)));
                    f.scroll.clear();
                }
                return;
            }
        } else {
            self.rooms.iter_mut().for_each(Vec::clear);
        }
        if self.elapsed >= CLOSED {
            return;
        }
        let start = if f.modal && matches!(modal, Modal::Settings(_)) {
            f.overlay + 1
        } else if f.modal {
            return;
        } else if let Some((_, start, _)) = f.inventory {
            start
        } else {
            0
        };
        let dx = 18. * (1. - self.elapsed / CLOSED).powi(3);
        slide(&mut f.paint[start..], dx, 1.);
        for h in &mut f.hits {
            if tab.is_none()
                || f.modal
                || !matches!(
                    h.msg,
                    Msg::Room(_) | Msg::Group(_) | Msg::Back | Msg::Dialog(_)
                )
            {
                h.translate(vec2(dx, 0.));
            }
        }
        for s in &mut f.scroll {
            s.area.x += dx;
        }
        for r in &mut f.panels {
            r.x += dx;
        }
    }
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
        let dy = 24. * (1. - alpha);
        for h in &mut f.hits {
            h.translate(vec2(0., dy));
        }
        for s in &mut f.scroll {
            s.area.y += dy;
        }
        for r in &mut f.panels {
            r.y += dy;
        }
        for (r, paint) in &mut f.paint[f.overlay..] {
            if !matches!(paint, Paint::Solid(_)) {
                r.y += dy;
            }
            match paint {
                Paint::Clip(..) | Paint::EndClip | Paint::Viewport(_) => {}
                Paint::Shape(_, color)
                | Paint::Image(_, color, ..)
                | Paint::Solid(color)
                | Paint::Text(_, _, color, _) => color.a *= alpha,
            }
        }
    }
}
fn slide(paint: &mut [(Rect, Paint)], dx: f32, alpha: f32) {
    for (r, p) in paint {
        r.x += dx;
        match p {
            Paint::Shape(_, c)
            | Paint::Image(_, c, ..)
            | Paint::Text(_, _, c, _)
            | Paint::Solid(c) => c.a *= alpha,
            _ => {}
        }
    }
}
pub(super) fn pointer(f: &mut Frame, screen: &Screen, p: Vec2) {
    if let Some(h) = f
        .hits
        .iter()
        .rev()
        .find(|h| h.contains(p) && h.slider.is_none())
    {
        let r = h.rect;
        if let (Screen::Wardrobe(style), Msg::Item(i)) = (screen, h.msg) {
            style.info(f, i);
            f.shape(r, Shape::Outline, WHITE);
            return;
        }
        if matches!(h.msg, Msg::Gear(_)) {
            f.shape(r, Shape::Outline, WHITE);
            return;
        }
        let down = is_mouse_button_down(MouseButton::Left);
        let tint = if down {
            Color { a: 0.22, ..BLACK }
        } else {
            Color { a: 0.10, ..WHITE }
        };
        f.shape(
            r,
            if matches!(h.msg, Msg::Select(_)) {
                Shape::Card
            } else {
                Shape::Button
            },
            tint,
        );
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
