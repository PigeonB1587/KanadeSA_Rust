//! World.

use super::*;

impl Character {
    pub fn world_matrix(&self, perspective: f32) -> Mat4 {
        let p = &self.placement;
        Mat4::from_translation(Vec3::new(p.position[0], p.height, 0.0))
            * Mat4::from_rotation_z(p.rotation.to_radians() * if p.face_right { -1.0 } else { 1.0 })
            * Mat4::from_scale(
                Vec3::new(if p.face_right { 1.0 } else { -1.0 }, 1.0, 1.0)
                    * (0.009 * p.scale * perspective),
            )
    }
    pub fn pet_position(&self, perspective: f32) -> [f32; 2] {
        let p = &self.placement;
        if p.pet_reference == ReferenceFrame::World {
            p.pet_position
        } else {
            [
                p.position[0] + p.pet_position[0] * perspective,
                p.position[1] + p.pet_position[1] * perspective,
            ]
        }
    }
    pub fn has_pet(&self) -> bool {
        !self.pet_signature.is_empty()
    }
    pub fn draw_world(
        &mut self,
        view: Mat4,
        perspective: f32,
        target: &macroquad::prelude::RenderTarget,
    ) {
        let renderables = self.controller.combined_renderables();
        self.renderer.draw_to(
            view,
            self.world_matrix(perspective),
            &renderables,
            Some(target.render_pass.raw_miniquad_id()),
            [
                target.texture.width() as i32,
                target.texture.height() as i32,
            ],
            None,
        );
    }
    pub(super) fn pet_matrix(&self, position: [f32; 2], perspective: f32) -> Mat4 {
        Mat4::from_translation(Vec3::new(position[0], position[1], 0.0))
            * Mat4::from_scale(
                Vec3::new(
                    if self.placement.pet_face_right {
                        1.0
                    } else {
                        -1.0
                    },
                    1.0,
                    1.0,
                ) * (0.0072 * perspective),
            )
    }
    pub fn draw_pet(
        &mut self,
        view: Mat4,
        position: [f32; 2],
        perspective: f32,
        target: &macroquad::prelude::RenderTarget,
    ) {
        if !self.has_pet() {
            return;
        }
        let world = self.pet_matrix(position, perspective);
        let renderables = self.pet.combined_renderables();
        self.renderer.draw_to(
            view,
            world,
            &renderables,
            Some(target.render_pass.raw_miniquad_id()),
            [
                target.texture.width() as i32,
                target.texture.height() as i32,
            ],
            None,
        );
    }
    /// Position and bone scale for the external level gem (unrotated sibling sprite).
    pub fn gem(&self, perspective: f32) -> Option<([f32; 2], [f32; 2], f32)> {
        if self.animation.action != Action::Emote {
            return None;
        }
        let alpha = self
            .controller
            .skeleton
            .find_slot("gem_template")?
            .color()
            .a;
        if alpha <= 0.0 {
            return None;
        }
        let bone = self.controller.skeleton.find_bone("weapon_free")?;
        let world = self.world_matrix(perspective).transform_point3(Vec3::new(
            bone.world_x(),
            bone.world_y(),
            0.0,
        ));
        Some((
            [world.x, world.y],
            [
                bone.scale_x() * self.placement.scale * perspective,
                bone.scale_y() * self.placement.scale * perspective,
            ],
            alpha,
        ))
    }
}
