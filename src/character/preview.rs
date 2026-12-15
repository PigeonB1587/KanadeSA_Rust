//! Fixed room props and animals viewed through the shared Preview camera.

use super::*;
use crate::gui::layout::{self, PREVIEW_STAGE, PreviewCamera};
use macroquad::prelude::{Rect, vec2};

impl Character {
    pub(crate) fn draw_in_room(
        &mut self,
        gem_meta: Option<&crate::booth::SpriteMeta>,
        camera: PreviewCamera,
        lab: bool,
    ) -> Option<(Rect, f32)> {
        let room = camera.visible_room(lab)?;
        let stage = self.preview_stage_matrix(lab);
        let view = camera.view() * stage;
        let world = self.world_matrix(1.);
        let (width, height) = macroquad::miniquad::window::screen_size();
        let (sx, sy) = (width / screen_width(), height / screen_height());
        let (x, y) = ((room.x * sx).round(), (room.y * sy).round());
        let clip = Some([
            x as i32,
            y as i32,
            ((room.right() * sx).round() - x) as i32,
            ((room.bottom() * sy).round() - y) as i32,
        ]);
        let viewport = [width as i32, height as i32];

        if let Some(platform) = &mut self.preview_platform {
            let renderables = platform.combined_renderables();
            let platform_world = Mat4::from_translation(Vec3::new(
                self.placement.position[0],
                self.placement.height - 0.10 * self.placement.scale,
                0.,
            )) * Mat4::from_scale(Vec3::splat(0.009 * self.placement.scale));
            self.renderer()
                .draw_to(view, platform_world, &renderables, None, viewport, clip);
        }
        let renderables = self.controller.combined_renderables();
        self.renderer()
            .draw_to(view, world, &renderables, None, viewport, clip);
        if self.has_pet() {
            let pet_world = self.pet_matrix(self.pet_position(1.), 1.);
            let renderables = self.pet.combined_renderables();
            self.renderer()
                .draw_to(view, pet_world, &renderables, None, viewport, clip);
        }

        let ((pos, scale, alpha), meta) = self.gem(1.).zip(gem_meta)?;
        let width = meta.size[0] as f32 / meta.pixels_per_unit * scale[0].abs();
        let height = meta.size[1] as f32 / meta.pixels_per_unit * scale[1].abs();
        let corner = stage.transform_point3(Vec3::new(
            pos[0] - width * meta.pivot[0],
            pos[1] + height * (1. - meta.pivot[1]),
            0.,
        ));
        let (_, _, gui_scale) = layout::dimensions(screen_width(), screen_height());
        let origin = camera.project(vec2(corner.x, -corner.y)) / gui_scale;
        let size = vec2(width, height) * stage.x_axis.x * camera.zoom() / gui_scale;
        Some((Rect::new(origin.x, origin.y, size.x, size.y), alpha))
    }

    pub(super) fn preview_stage_matrix(&self, lab: bool) -> Mat4 {
        // Use the same neutral animal reference for both rooms. The live pose,
        // pod, pet and held equipment can never move or resize the stage root.
        let reference = self.bounds.transformed(self.world_matrix(1.));
        let (area, _) = layout::regions(PREVIEW_STAGE);
        let anchor = layout::preview_origin(area, PREVIEW_STAGE);
        let scale = PREVIEW_STAGE.y * 0.34 / (reference.max_y - reference.min_y).max(0.01);
        Mat4::from_translation(Vec3::new(
            anchor.x + if lab { PREVIEW_STAGE.x } else { 0. },
            -anchor.y,
            0.,
        )) * Mat4::from_scale(Vec3::splat(scale))
            * Mat4::from_translation(Vec3::new(
                -(reference.min_x + reference.max_x) * 0.5,
                -reference.min_y,
                0.,
            ))
    }
}
