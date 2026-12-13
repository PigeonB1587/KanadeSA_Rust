//! Virtualized inventory cells and scrollbar.
use super::super::{
    Intent,
    catalog::{entry, filter, is_empty_cosmetic},
    rarity,
};
use super::{ACCENT, Browser, text};
use crate::character::Character;
use crate::gui::widgets::{
    self,
    paint::{draw_rectangle, draw_texture_ex},
};
use macroquad::prelude::*;

impl Browser {
    pub(super) fn draw_grid(
        &mut self,
        character: &Character,
        panel: Rect,
        mouse: Vec2,
        font: &Font,
    ) -> Option<Intent> {
        let (x, top, width, bottom) = (panel.x, panel.y, panel.w, panel.bottom());
        let summary_offset = 46.0;
        let grid_offset = 72.0;
        let click = is_mouse_button_pressed(MouseButton::Left);
        let wardrobe = character.wardrobe();
        let (filtered, total, selected) = filter(wardrobe, self.tab, &self.query);
        let count = filtered.len();
        text(
            &format!("{} / {} items", count, total),
            x + 12.0,
            top + summary_offset + 15.0,
            font,
            GRAY,
            11,
        );
        let grid = Rect::new(
            x + 12.0,
            top + grid_offset,
            width - 34.0,
            (bottom - top - grid_offset - 32.0).max(1.0),
        );
        let columns = ((grid.w + 8.0) / 82.0).floor().max(2.0) as usize;
        let cell = (grid.w + 8.0) / columns as f32;
        let rows = count.div_ceil(columns);
        let max_scroll = (rows as f32 * cell - grid.h).max(0.0);
        let tapped = widgets::scroll(
            grid,
            mouse,
            &mut self.scroll[self.tab],
            max_scroll,
            &mut self.content_drag,
        );
        if mouse.x <= -9999.0 {
            self.dragging = false;
        }
        let track = Rect::new(x + width - 14.0, grid.y, 4.0, grid.h);
        if click && Rect::new(track.x - 6.0, track.y, 16.0, track.h).contains(mouse) {
            self.dragging = true;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.dragging = false;
        }
        let thumb_h = (grid.h * grid.h / (rows as f32 * cell).max(grid.h))
            .max(24.0)
            .min(grid.h);
        if self.dragging && max_scroll > 0.0 {
            self.scroll[self.tab] = ((mouse.y - grid.y - thumb_h * 0.5) / (grid.h - thumb_h))
                .clamp(0.0, 1.0)
                * max_scroll;
        }
        self.scroll[self.tab] = self.scroll[self.tab].clamp(0.0, max_scroll);
        draw_rectangle(
            track.x,
            track.y,
            track.w,
            track.h,
            Color::from_rgba(42, 43, 53, 255),
        );
        draw_rectangle(
            track.x,
            grid.y
                + if max_scroll > 0.0 {
                    self.scroll[self.tab] / max_scroll * (grid.h - thumb_h)
                } else {
                    0.0
                },
            track.w,
            thumb_h,
            ACCENT,
        );
        let first_row = (self.scroll[self.tab] / cell).floor() as usize;
        let last_row = ((self.scroll[self.tab] + grid.h) / cell).ceil() as usize;
        let mut chosen = None;
        let mut hovered_name = None;
        if count == 0 {
            text("No matches", grid.x, grid.y + 24.0, font, GRAY, 13);
        }
        crate::gui::layout::clip(grid);
        for position in first_row * columns..((last_row * columns).min(count)) {
            let index = filtered[position];
            let row = position / columns;
            let r = Rect::new(
                grid.x + (position % columns) as f32 * cell,
                grid.y + row as f32 * cell - self.scroll[self.tab],
                cell - 8.0,
                cell - 8.0,
            );
            let clip_top = r.y.max(grid.y);
            let clip_bottom = (r.y + r.h).min(grid.y + grid.h);
            if clip_bottom <= clip_top {
                continue;
            }
            let hit = Rect::new(r.x, clip_top, r.w, clip_bottom - clip_top).contains(mouse);
            let (icon, id) = entry(wardrobe, self.tab, index);
            if hit {
                hovered_name = Some(wardrobe.display_name(id).to_owned());
                if tapped {
                    chosen = Some(index);
                }
            }
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if index == selected {
                    ACCENT
                } else if hit {
                    Color::from_rgba(84, 86, 101, 255)
                } else {
                    Color::from_rgba(44, 46, 58, 255)
                },
            );
            if self.tab < 6 && !is_empty_cosmetic(self.tab, index) {
                let (path, tint) = rarity::lookup(id).background();
                if let Some(texture) = self.background_cache.get(path, false, || {
                    match crate::assets::decode_png(crate::assets::path(path)) {
                        Ok(image) => {
                            let texture = Texture2D::from_image(&image);
                            texture.set_filter(FilterMode::Linear);
                            Some(texture)
                        }
                        Err(error) => {
                            tracing::warn!("Cannot load Preview cosmetic background: {error}");
                            None
                        }
                    }
                }) {
                    let inset = if index == selected || hit { 2.0 } else { 0.0 };
                    draw_texture_ex(
                        texture,
                        r.x + inset,
                        r.y + inset,
                        tint,
                        DrawTextureParams {
                            dest_size: Some(vec2(r.w - 2.0 * inset, r.h - 2.0 * inset)),
                            ..Default::default()
                        },
                    );
                }
            }
            if let Some(texture) = self.cache.get(icon, false) {
                let inset = 3.0;
                let image = Rect::new(
                    r.x + inset,
                    r.y + inset,
                    r.w - inset * 2.0,
                    r.h - inset * 2.0,
                );
                draw_texture_ex(
                    texture,
                    image.x,
                    image.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(image.w, image.h)),
                        ..Default::default()
                    },
                );
            }
            let sparkle = if self.tab == 0 {
                false
            } else if self.tab < 6 {
                wardrobe.items[self.tab - 1][index].use_cosmetics_anim_track
            } else {
                wardrobe.equipment_catalog.has_sparkle(self.tab - 6, index)
            };
            if sparkle && let Some(texture) = self.sparkle_cache.get("ui/shopsparkle", false) {
                let side = (r.w * 0.23).clamp(12.0, 20.0);
                draw_texture_ex(
                    texture,
                    r.x + 4.0,
                    r.y + 4.0,
                    widgets::paint::icon_color(WHITE),
                    DrawTextureParams {
                        dest_size: Some(vec2(side, side)),
                        ..Default::default()
                    },
                );
            }
        }
        crate::gui::layout::end_clip();
        let name = hovered_name.unwrap_or_else(|| {
            if self.tab == 0 {
                character.name().to_owned()
            } else if self.tab < 6 {
                wardrobe.item_name(self.tab - 1).to_owned()
            } else {
                wardrobe
                    .display_name(entry(wardrobe, self.tab, selected).1)
                    .to_owned()
            }
        });
        let mut name = name;
        while measure_text(&name, Some(font), 12, 1.0).width > width - 24.0 {
            name.pop();
        }
        text(&name, x + 12.0, bottom - 10.0, font, WHITE, 12);
        chosen.map(|index| {
            crate::gui::audio::click();
            Intent::Select {
                tab: self.tab,
                index,
            }
        })
    }
}
