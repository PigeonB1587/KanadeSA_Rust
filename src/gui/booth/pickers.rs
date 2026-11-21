//! Pickers.

use super::*;

impl BoothUi {
    pub(super) fn draw_ratio_picker(
        &mut self,
        font: &Font,
        bold: &Font,
        mouse: Vec2,
        blocked: bool,
    ) {
        self.ratio_transition.update(self.ratio_open);
        if !self.ratio_open && !self.ratio_transition.visible() {
            return;
        }
        let size = crate::gui::layout::size();
        let opener = BoothLayout::new(size, self.inspector).ratio;
        let panel = self.ratio_transition.panel(
            self.ratio_open,
            Rect::new(
                opener.x,
                opener.bottom() + GAP,
                116.0,
                (size.y - opener.bottom() - GAP - MARGIN)
                    .min(RATIOS.len() as f32 * CONTROL_HEIGHT)
                    .max(1.0),
            ),
        );
        let mouse = self.ratio_transition.mouse(
            self.ratio_open,
            if blocked {
                vec2(-10000.0, -10000.0)
            } else {
                mouse
            },
        );
        if crate::gui::widgets::dismiss_except(
            panel,
            Rect::new(-10000.0, -10000.0, 0.0, 0.0),
            opener,
            mouse,
        ) {
            self.ratio_open = false;
            self.ratio_drag.cancel();
        }
        let tapped = crate::gui::widgets::scroll(
            panel,
            mouse,
            &mut self.ratio_scroll,
            (RATIOS.len() as f32 * CONTROL_HEIGHT - panel.h).max(0.0),
            &mut self.ratio_drag,
        );
        let _opacity = self.ratio_transition.scope();
        crate::gui::shadow::surface(panel, SURFACE, crate::gui::shadow::Elevation::Popup);
        crate::gui::layout::clip(panel);
        for (i, (title, _, _)) in RATIOS.iter().enumerate() {
            let r = Rect::new(
                panel.x,
                panel.y + i as f32 * CONTROL_HEIGHT - self.ratio_scroll,
                panel.w,
                CONTROL_HEIGHT,
            );
            if r.bottom() <= panel.y || r.y >= panel.bottom() {
                continue;
            }
            let hit = panel.contains(mouse) && r.contains(mouse);
            if i == self.ratio || hit {
                draw_rectangle(r.x, r.y, r.w, r.h, CONTROL);
            }
            control_label(
                title,
                r,
                12,
                bold,
                if i == self.ratio { ACCENT } else { WHITE },
                false,
            );
            if tapped && hit {
                self.ratio = i;
                self.ratio_open = false;
                self.actor_drag = None;
                crate::gui::audio::click();
            }
        }
        crate::gui::layout::end_clip();
        let _ = font;
    }
}

impl BoothUi {
    pub(super) fn draw_scene_picker(
        &mut self,
        booth: &mut Booth,
        font: &Font,
        bold: &Font,
        mouse: Vec2,
    ) {
        let size = crate::gui::layout::size();
        let panel = self.scene_transition.panel(
            self.scene_picker,
            crate::gui::scenes::SceneGallery::panel(size, booth.backgrounds.len()),
        );
        self.scene_transition.backdrop();
        let mut mouse = self.scene_transition.mouse(self.scene_picker, mouse);
        let _opacity = self.scene_transition.scope();
        crate::gui::shadow::surface(
            panel,
            crate::gui::widgets::SURFACE,
            crate::gui::shadow::Elevation::Popup,
        );
        let close = crate::gui::widgets::popup_header(panel, "Booth scenes", font, bold);
        if crate::gui::widgets::dismiss(panel, close, mouse) {
            self.scene_picker = false;
            self.scene_gallery.cancel();
            mouse = crate::gui::widgets::BLOCKED;
        }
        if let Some(index) = self.scene_gallery.draw(panel, booth, font, bold, mouse) {
            booth.switch_background(index);
            self.scene_picker = false;
            self.scene_gallery.cancel();
            crate::gui::audio::click();
        }
    }
    pub(super) fn draw_clip_picker(
        &mut self,
        booth: &mut Booth,
        font: &Font,
        bold: &Font,
        mouse: Vec2,
    ) {
        let Some(c) = booth.selected_mut() else {
            self.clip_picker = false;
            self.preset_transition.update(false);
            return;
        };
        let size = crate::gui::layout::size();
        let w = (size.x - 32.0).min(540.0);
        let h = (size.y - 56.0).max(1.0);
        let x = (size.x - w) * 0.5;
        let panel = self
            .preset_transition
            .panel(self.clip_picker, Rect::new(x, 28.0, w, h));
        let y = panel.y;
        self.preset_transition.backdrop();
        let mut mouse = self.preset_transition.mouse(self.clip_picker, mouse);
        let _opacity = self.preset_transition.scope();
        crate::gui::shadow::surface(
            panel,
            crate::gui::widgets::SURFACE,
            crate::gui::shadow::Elevation::Popup,
        );
        let close = crate::gui::widgets::popup_header(panel, "Animation presets", font, bold);
        if crate::gui::widgets::dismiss(panel, close, mouse) {
            self.clip_picker = false;
            self.clip_drag.cancel();
            mouse = crate::gui::widgets::BLOCKED;
        }
        let names = crate::model::Action::ALL;
        let area = Rect::new(x + 12.0, y + 50.0, w - 24.0, (h - 62.0).max(1.0));
        let max = (names.len() as f32 * 38.0 - area.h).max(0.0);
        let tap = crate::gui::widgets::scroll(
            area,
            mouse,
            &mut self.clip_scroll,
            max,
            &mut self.clip_drag,
        );
        let mut chosen = None;
        crate::gui::layout::clip(area);
        for (i, name) in names.iter().enumerate() {
            let r = Rect::new(
                area.x,
                area.y + i as f32 * 38.0 - self.clip_scroll,
                area.w,
                36.0,
            );
            if r.bottom() <= area.y || r.y >= area.bottom() {
                continue;
            }
            draw_rectangle(r.x, r.y, r.w, r.h, CONTROL);
            label(
                name.label(),
                r.x + 8.0,
                r.y + 24.0,
                12,
                font,
                WHITE,
                r.w - 16.0,
            );
            if tap && area.contains(mouse) && r.contains(mouse) {
                chosen = Some(*name);
            }
        }
        crate::gui::layout::end_clip();
        if let Some(name) = chosen {
            c.set_action(name);
            self.clip_picker = false;
            crate::gui::audio::click();
        }
    }
}
