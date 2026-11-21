//! Interaction.

use super::*;

impl BoothUi {
    pub fn preview_close(&mut self, font: &Font, blocked: bool) {
        let size = crate::gui::layout::size();
        let r = crate::gui::layout::preview_back_button(size, crate::gui::layout::compact());
        let mouse = if blocked {
            vec2(-10000.0, -10000.0)
        } else {
            crate::gui::layout::mouse()
        };
        let clicked = button_with_fill(
            "",
            r,
            font,
            mouse,
            true,
            false,
            Color::from_rgba(30, 31, 40, 255),
        );
        control_label(
            "Back to booth",
            r,
            13,
            font,
            if r.contains(mouse) {
                Color::from_rgba(236, 154, 92, 255)
            } else {
                Color::new(0.90, 0.91, 0.94, 1.0)
            },
            true,
        );
        if clicked || (!blocked && is_key_pressed(KeyCode::Escape)) {
            self.preview = false;
        }
    }
    pub(super) fn handle_drag(&mut self, booth: &mut Booth, mouse: Vec2, blocked: bool) {
        let (canvas, _) = self.rects();
        let size = vec2(canvas.w, canvas.h);
        if blocked {
            self.actor_drag = None;
            return;
        }
        if is_mouse_button_pressed(MouseButton::Left)
            && canvas.contains(mouse)
            && !crate::gui::equipment::EquipmentPicker::bar(canvas).contains(mouse)
        {
            let mut candidates = vec![];
            for (i, c) in booth
                .characters
                .iter()
                .take(booth.active_count())
                .enumerate()
            {
                let scale = perspective(
                    &booth.backgrounds[booth.background],
                    c.placement.position[1],
                );
                let foot = world_to_canvas([c.placement.position[0], c.placement.height], size)
                    + vec2(canvas.x, canvas.y);
                let h = 3.7 * scale * c.placement.scale * size.y / 10.0;
                let bounds = Rect::new(foot.x - h * 0.5, foot.y - h, h, h + 12.0);
                if bounds.contains(mouse) {
                    candidates.push((c.placement.position[1], i, false, c.placement.position));
                }
                if c.has_pet() {
                    let pos = c.pet_position(scale);
                    let foot = world_to_canvas(pos, size) + vec2(canvas.x, canvas.y);
                    let h =
                        1.7 * perspective(&booth.backgrounds[booth.background], pos[1]) * size.y
                            / 10.0;
                    if Rect::new(foot.x - h * 0.6, foot.y - h, h * 1.2, h + 10.0).contains(mouse) {
                        candidates.push((pos[1], i, true, pos));
                    }
                }
            }
            candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, i, pet, pos)) = candidates.first() {
                booth.selected = Some(*i);
                let world = canvas_to_world(mouse - vec2(canvas.x, canvas.y), size);
                self.actor_drag = Some((*i, *pet, vec2(pos[0] - world[0], pos[1] - world[1])));
            }
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.actor_drag = None;
            return;
        }
        if let Some((i, pet, offset)) = self.actor_drag {
            let world = canvas_to_world(mouse - vec2(canvas.x, canvas.y), size);
            let x = (world[0] + offset.x).clamp(-8.88, 8.88);
            let y = (world[1] + offset.y).clamp(-5.0, 4.5);
            if let Some(c) = booth.characters.get_mut(i) {
                if pet {
                    let scale = perspective(
                        &booth.backgrounds[booth.background],
                        c.placement.position[1],
                    );
                    c.placement.pet_position = if c.placement.pet_reference == ReferenceFrame::World
                    {
                        [x, y]
                    } else {
                        [
                            (x - c.placement.position[0]) / scale,
                            (y - c.placement.position[1]) / scale,
                        ]
                    };
                } else {
                    let delta = y - c.placement.position[1];
                    c.placement.position = [x, y];
                    c.placement.height += delta;
                }
            }
        }
    }
}
