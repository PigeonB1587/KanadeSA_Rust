use super::*;

#[derive(Default)]
pub(super) struct Motion {
    page: Option<(Mode, Section, Option<usize>, bool)>,
    rooms: [Vec<(Rect, Paint)>; 2],
    room_size: Option<Vec2>,
    elapsed: f32,
    last: Vec<(Rect, Paint)>,
    level: f32,
    closing: bool,
}
impl Motion {
    pub fn navigate(&mut self, f: &mut Frame, studio: &Studio, screen: &Screen, dt: f32) {
        let tab = f.inventory.map(|i| i.0);
        let page = (
            studio.mode,
            studio.section,
            tab,
            matches!(screen, Screen::Hub),
        );
        if self.page != Some(page) {
            self.elapsed = 0.;
            self.page = Some(page);
        }
        self.elapsed += dt.min(0.05);
        if let (Some((id, start, end)), Screen::Wardrobe(style)) = (f.inventory, screen) {
            if self.room_size != Some(f.size) {
                self.rooms.iter_mut().for_each(Vec::clear);
                self.room_size = Some(f.size);
            }
            let room = usize::from(id != 0);
            self.rooms[room].clear();
            self.rooms[room].extend_from_slice(&f.paint[start..end]);
            let previous = &self.rooms[1 - room];
            let incoming = if id == 0 {
                style.lab()
            } else {
                1. - style.lab()
            };
            if incoming < 1. {
                fade_rooms(&mut f.paint, start..end, previous, incoming);
                if f.modal {
                    f.overlay += previous.len();
                } else {
                    f.hits.retain(|h| matches!(h.msg, Msg::Back | Msg::Room(_)));
                    f.scroll.clear();
                }
                return;
            }
        } else {
            self.rooms.iter_mut().for_each(Vec::clear);
            self.room_size = None;
        }
        if f.modal || self.elapsed >= CLOSED {
            return;
        }
        let (start, end) = f
            .inventory
            .map_or((0, f.paint.len()), |(_, start, end)| (start, end));
        let alpha = 1. - (1. - self.elapsed / CLOSED).powi(3);
        let dy = if tab.is_some() {
            0.
        } else {
            24. * (1. - alpha)
        };
        slide(&mut f.paint[start..end], vec2(0., dy), alpha);
        for h in &mut f.hits {
            if tab.is_none()
                || !matches!(
                    h.msg,
                    Msg::Room(_) | Msg::Group(_) | Msg::Back | Msg::Dialog(_)
                )
            {
                h.translate(vec2(0., dy));
            }
        }
        for s in &mut f.scroll {
            s.area.y += dy;
        }
        for r in &mut f.panels {
            r.y += dy;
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
                Paint::Clip(..) | Paint::EndClip => {}
                Paint::Shape(_, color)
                | Paint::Image(_, color, ..)
                | Paint::Solid(color)
                | Paint::Text(_, _, color, _) => color.a *= alpha,
            }
        }
    }
}
fn fade_rooms(
    paint: &mut Vec<(Rect, Paint)>,
    incoming_range: std::ops::Range<usize>,
    outgoing: &[(Rect, Paint)],
    incoming: f32,
) {
    let start = incoming_range.start;
    slide(&mut paint[incoming_range], Vec2::ZERO, incoming);
    paint.splice(start..start, outgoing.iter().cloned());
    slide(
        &mut paint[start..start + outgoing.len()],
        Vec2::ZERO,
        1. - incoming,
    );
}
fn slide(paint: &mut [(Rect, Paint)], delta: Vec2, alpha: f32) {
    for (r, p) in paint {
        if !matches!(p, Paint::Solid(_)) {
            r.x += delta.x;
            r.y += delta.y;
        }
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
            if let Some(range) = f.item_info.take() {
                f.paint.drain(range);
            }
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
    fn room_fade_preserves_both_layouts_and_modal_paint_order() {
        let old = Rect::new(2., 4., 6., 8.);
        let new = Rect::new(8., 6., 4., 2.);
        let mut paint = vec![(new, Paint::Solid(WHITE)), (new, Paint::Solid(WHITE))];
        fade_rooms(&mut paint, 0..1, &[(old, Paint::Solid(WHITE))], 0.25);
        assert_eq!(
            paint.iter().map(|(r, _)| *r).collect::<Vec<_>>(),
            [old, new, new]
        );
        for ((_, command), alpha) in paint.iter().zip([0.75, 0.25, 1.]) {
            assert!(matches!(command, Paint::Solid(color) if color.a == alpha));
        }
    }
    #[test]
    fn closing_traps_clicks_and_reopening_reverses_fade() {
        let mut motion = Motion::default();
        let mut f = Frame::new(MIN);
        f.dialog(400., 320.);
        motion.update(&mut f, 0.05);
        let initial = motion.level;
        let mut base = Frame::new(MIN);
        base.hit(Rect::default(), Msg::Save);
        motion.update(&mut base, 0.02);
        assert!(motion.closing() && base.hits.is_empty() && motion.level < initial);
        let mut reopened = Frame::new(MIN);
        reopened.dialog(400., 320.);
        motion.update(&mut reopened, 0.02);
        assert!(!motion.closing());
        assert!((motion.level - initial).abs() < 0.001);
    }
}
