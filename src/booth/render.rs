//! Render.

use super::*;

impl Booth {
    pub(super) fn load_sprite(&mut self, path: &str) -> Result<(), String> {
        let path = crate::assets::logical_key(path);
        if self.sprites.contains_key(&path) {
            return Ok(());
        }
        let meta = sprite_metadata(&mut self.metadata, &path)?;
        let image = Image::from_file_with_format(
            &std::fs::read(crate::assets::path(&path)).map_err(|e| format!("{path}: {e}"))?,
            Some(ImageFormat::Png),
        )
        .map_err(|e| e.to_string())?;
        if [image.width as u32, image.height as u32] != meta.size {
            return Err(format!("Sprite dimensions changed: {path}"));
        }
        let texture = Texture2D::from_image(&image);
        texture.set_filter(if meta.filter_mode == 0 {
            FilterMode::Nearest
        } else {
            FilterMode::Linear
        });
        self.sprites.insert(path, (texture, meta));
        Ok(())
    }
    pub(super) fn sprite(
        &self,
        path: &str,
        position: [f32; 2],
        scale: [f32; 2],
        color: Color,
        size: Vec2,
    ) {
        if let Some((texture, meta)) = self.sprites.get(path) {
            let r = sprite_rect(meta, position, scale, size);
            draw_texture_ex(
                texture,
                r.x,
                r.y,
                color,
                DrawTextureParams {
                    dest_size: Some(vec2(r.w, r.h)),
                    flip_x: scale[0] < 0.0,
                    flip_y: scale[1] < 0.0,
                    ..Default::default()
                },
            );
        }
    }
    pub fn render(&mut self, width: u32, height: u32, capture: bool) -> Result<(), String> {
        if self.target.texture.width() as u32 != width
            || self.target.texture.height() as u32 != height
        {
            self.target = render_target(width, height);
            self.target.texture.set_filter(FilterMode::Linear);
        }
        let bg = self.backgrounds[self.background].clone();
        let transparent = capture && self.transparent && bg.transparency_option;
        let hide_background = transparent || (capture && bg.go_solid_on_record);
        let mut paths = vec!["booth/shadow.png".into(), "booth/watermark.png".into()];
        if !hide_background {
            paths.push(resource_path(&bg.img));
            paths.extend(bg.layers.iter().map(|layer| resource_path(&layer.img)));
        }
        for c in &self.characters {
            if c.gem(1.0).is_some() {
                paths.push(format!("booth/gems/gem_{}.png", (c.level / 10).min(99)));
            }
        }
        for path in paths {
            self.load_sprite(&path)?;
        }
        let size = vec2(width as f32, height as f32);
        // With negative zoom, canvas Y is down inside the offscreen framebuffer.
        set_camera(&Camera2D {
            target: size * 0.5,
            zoom: vec2(2.0 / size.x, -2.0 / size.y),
            render_target: Some(self.target.clone()),
            ..Default::default()
        });
        clear_background(if transparent {
            Color::new(0.0, 0.0, 0.0, 0.0)
        } else if hide_background {
            Color::new(bg.color[0], bg.color[1], bg.color[2], 1.0)
        } else {
            BLACK
        });
        gl_use_material(&self.sprite_material);
        if !hide_background {
            self.sprite(
                &resource_path(&bg.img),
                [0.0, 0.0],
                [UNITY_SCALE; 2],
                Color::new(bg.color[0], bg.color[1], bg.color[2], 1.0),
                size,
            );
        }
        let count = self.active_count();
        // Shadows are the Unity Shadow sorting layer, below every default layer.
        for c in self.characters.iter().take(if self.render_options.shadows {
            count
        } else {
            0
        }) {
            let p = &c.placement;
            let scale = perspective(&bg, p.position[1]) * 0.9 * p.scale;
            let center = world_to_canvas(p.position, size);
            if let Some((texture, _)) = self.sprites.get("booth/shadow.png") {
                let extent = vec2(2.59, 0.62) * scale * size.y / (2.0 * camera_half_height(size));
                draw_texture_ex(
                    texture,
                    center.x - extent.x * 0.5,
                    center.y - extent.y * 0.5,
                    Color::new(1.0, 1.0, 1.0, p.shadow_alpha),
                    DrawTextureParams {
                        dest_size: Some(extent),
                        ..Default::default()
                    },
                );
            }
        }
        let mut sorted: Vec<(f32, DrawItem)> = vec![];
        if !hide_background {
            for (i, l) in bg.layers.iter().enumerate() {
                sorted.push(((l.offset_y + l.z_offset) * UNITY_SCALE, DrawItem::Layer(i)));
            }
        }
        for (i, c) in self.characters.iter().take(count).enumerate() {
            sorted.push((c.placement.position[1], DrawItem::Character(i)));
            if self.render_options.pets && c.has_pet() {
                sorted.push((
                    c.pet_position(perspective(&bg, c.placement.position[1]))[1],
                    DrawItem::Pet(i),
                ));
            }
        }
        // Stable ordering matches Unity at equal depth; smaller Z draws last.
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        sorted.reverse();
        let half_height = camera_half_height(size);
        let view = Mat4::orthographic_rh_gl(
            -half_height * size.x / size.y,
            half_height * size.x / size.y,
            -half_height,
            half_height,
            -1.0,
            1.0,
        );
        for (_, item) in sorted {
            match item {
                DrawItem::Layer(i) => {
                    let l = &bg.layers[i];
                    self.sprite(
                        &resource_path(&l.img),
                        [l.offset_x * UNITY_SCALE, l.offset_y * UNITY_SCALE],
                        [UNITY_SCALE; 2],
                        WHITE,
                        size,
                    );
                }
                DrawItem::Character(i) => {
                    let c = &mut self.characters[i];
                    let scale = perspective(&bg, c.placement.position[1]);
                    c.draw_world(view, scale, &self.target);
                    if let Some((pos, scale, alpha)) =
                        c.gem(scale).filter(|_| self.render_options.gems)
                    {
                        let path = format!("booth/gems/gem_{}.png", (c.level / 10).min(99));
                        self.sprite(&path, pos, scale, Color::new(1.0, 1.0, 1.0, alpha), size);
                    }
                }
                DrawItem::Pet(i) => {
                    let c = &mut self.characters[i];
                    let pos = c.pet_position(perspective(&bg, c.placement.position[1]));
                    c.draw_pet(view, pos, perspective(&bg, pos[1]), &self.target);
                }
            }
        }
        if self.watermark != Watermark::Hidden {
            let s = size.y / 1080.0;
            if let Some((texture, _)) = self.sprites.get("booth/watermark.png") {
                let x = if self.watermark == Watermark::Right {
                    size.x - 250.0 * s
                } else {
                    30.0 * s
                };
                draw_texture_ex(
                    texture,
                    x,
                    size.y - 153.0 * s,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(220.0, 128.0) * s),
                        ..Default::default()
                    },
                );
            }
        }
        unsafe {
            get_internal_gl().flush();
        }
        gl_use_default_material();
        set_default_camera();
        Ok(())
    }
}
