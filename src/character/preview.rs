//! Preview.

use super::*;

impl Character {
    pub fn draw(
        &mut self,
        gem_meta: Option<&crate::booth::SpriteMeta>,
    ) -> Option<(macroquad::prelude::Rect, f32)> {
        self.draw_faded(gem_meta, 1.0)
    }

    pub fn draw_faded(
        &mut self,
        gem_meta: Option<&crate::booth::SpriteMeta>,
        opacity: f32,
    ) -> Option<(macroquad::prelude::Rect, f32)> {
        let (screen_width, screen_height) = (screen_width(), screen_height());
        let (gui_w, gui_h, gui_scale) = crate::gui_scale::dimensions(screen_width, screen_height);
        let (preview, _) = crate::gui_scale::regions(macroquad::prelude::vec2(gui_w, gui_h));
        let mut renderables = self.controller.combined_renderables();
        let world = self.world_matrix(1.0);
        let reference = self.bounds.transformed(world);
        let mut bounds = reference;
        // Unity uses SkeletonData scale 0.01 and Transform scale 0.9.
        // Keep the platform in the same framing as the character, at its feet.
        let platform_world = Mat4::from_translation(Vec3::new(
            self.placement.position[0],
            self.placement.height - 0.10 * self.placement.scale,
            0.0,
        )) * Mat4::from_scale(Vec3::splat(0.009 * self.placement.scale));
        let mut platform_renderables = self
            .preview_platform
            .as_mut()
            .map(|p| p.combined_renderables())
            .unwrap_or_default();
        if let Some(current) = bounds_of(&renderables) {
            bounds.include(current.transformed(world));
        }
        let pet_world = self.pet_matrix(self.pet_position(1.0), 1.0);
        let mut pet_renderables = if self.has_pet() {
            self.pet.combined_renderables()
        } else {
            Vec::new()
        };
        if let Some(pet_bounds) = bounds_of(&pet_renderables) {
            bounds.include(pet_bounds.transformed(pet_world));
        }
        let gem = self
            .gem(1.0)
            .zip(gem_meta)
            .map(|((pos, scale, alpha), meta)| {
                let width = meta.size[0] as f32 / meta.pixels_per_unit * scale[0].abs();
                let height = meta.size[1] as f32 / meta.pixels_per_unit * scale[1].abs();
                let gem_bounds = Bounds {
                    min_x: pos[0] - width * meta.pivot[0],
                    max_x: pos[0] + width * (1.0 - meta.pivot[0]),
                    min_y: pos[1] - height * meta.pivot[1],
                    max_y: pos[1] + height * (1.0 - meta.pivot[1]),
                };
                bounds.include(gem_bounds);
                (gem_bounds, alpha)
            });
        // Fade generated vertices without changing the entity's persistent color.
        // Premultiplied-alpha meshes also need their RGB faded.
        for mesh in renderables
            .iter_mut()
            .chain(pet_renderables.iter_mut())
            .chain(platform_renderables.iter_mut())
        {
            for color in &mut mesh.colors {
                color[3] *= opacity;
                if mesh.premultiplied_alpha {
                    for channel in &mut color[..3] {
                        *channel *= opacity;
                    }
                }
            }
        }
        let (framing, scale) = preview_framing(
            reference,
            bounds,
            [screen_width, screen_height],
            preview,
            gui_scale,
            crate::gui_scale::compact(),
        );
        // Frame-rate-independent easing, anchored at the feet so zooming does
        // not make the character slide. Initialize directly on first display.
        let previous_scale = self.preview_scale.unwrap_or(scale);
        let blend = 1.0 - (-2.0_f32 * macroquad::prelude::get_frame_time().min(0.1)).exp();
        let smoothed_scale = previous_scale + (scale - previous_scale) * blend;
        self.preview_scale = Some(smoothed_scale);
        let anchor = framing.transform_point3(Vec3::new(
            (reference.min_x + reference.max_x) * 0.5,
            reference.min_y,
            0.0,
        ));
        let framing = Mat4::from_translation(anchor)
            * Mat4::from_scale(Vec3::splat(smoothed_scale / scale.max(0.000001)))
            * Mat4::from_translation(-anchor)
            * framing;
        let scale = smoothed_scale;
        let offset = crate::gui::widgets::paint::offset();
        let shifted_framing =
            Mat4::from_translation(Vec3::new(offset.x * gui_scale, -offset.y * gui_scale, 0.0))
                * framing;
        let view = Mat4::orthographic_rh_gl(
            -screen_width * 0.5,
            screen_width * 0.5,
            -screen_height * 0.5,
            screen_height * 0.5,
            -1.0,
            1.0,
        );

        let physical = macroquad::miniquad::window::screen_size();
        let sx = physical.0 / screen_width;
        let sy = physical.1 / screen_height;
        let clip = Some([
            ((preview.x + offset.x) * gui_scale * sx) as i32,
            ((preview.y + offset.y) * gui_scale * sy) as i32,
            (preview.w * gui_scale * sx) as i32,
            (preview.h * gui_scale * sy) as i32,
        ]);
        let viewport = [physical.0 as i32, physical.1 as i32];
        self.renderer().draw_to(
            view * shifted_framing,
            platform_world,
            &platform_renderables,
            None,
            viewport,
            clip,
        );
        self.renderer().draw_to(
            view * shifted_framing,
            world,
            &renderables,
            None,
            viewport,
            clip,
        );
        if self.has_pet() {
            self.renderer().draw_to(
                view * shifted_framing,
                pet_world,
                &pet_renderables,
                None,
                viewport,
                clip,
            );
        }
        gem.map(|(b, alpha)| {
            let top_left = framing.transform_point3(Vec3::new(b.min_x, b.max_y, 0.0));
            (
                macroquad::prelude::Rect::new(
                    (top_left.x + screen_width * 0.5) / gui_scale,
                    (screen_height * 0.5 - top_left.y) / gui_scale,
                    (b.max_x - b.min_x) * scale / gui_scale,
                    (b.max_y - b.min_y) * scale / gui_scale,
                ),
                alpha,
            )
        })
    }
}
