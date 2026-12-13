//! Virtualized mouse-driven catalog. Only visible cells request textures.
use super::Intent;
use crate::character::Character;
use crate::gui::widgets::{
    self,
    paint::{draw_rectangle, draw_text_ex, draw_texture_ex},
};
use macroquad::prelude::*;
mod coordinates;
pub(super) use coordinates::CoordinateGrid;
mod grid;
pub(super) mod info;
pub(super) use info::draw;

const ACCENT: Color = Color::new(0.925, 0.604, 0.361, 1.0);

#[derive(Default)]
pub(super) struct Browser {
    tab: usize,
    scroll: Vec<f32>,
    category_scroll: f32,
    category_drag: crate::gui::drag_scroll::DragScroll,
    cache: crate::gui::icons::IconCache,
    background_cache: crate::gui::thumbnails::Cache,
    category_cache: crate::gui::icons::IconCache,
    sparkle_cache: crate::gui::icons::IconCache,
    preview_tab: Option<usize>,
    dragging: bool,
    content_drag: crate::gui::drag_scroll::DragScroll,
    query: String,
    search_focused: bool,
    capture_keyboard: bool,
    last_language: String,
    native_input: crate::gui::input::NativeInput,
}

fn text(s: &str, x: f32, y: f32, font: &Font, color: Color, size: u16) {
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

impl Browser {
    fn draw_categories(&mut self, character: &Character, rail: Rect, mouse: Vec2, font: &Font) {
        use crate::equipment::CategoryKind;
        let wardrobe = character.wardrobe();
        let mut icons: Vec<(String, bool, String)> = [
            ("Animal", "Characters"),
            ("Neck", "Neck"),
            ("Body", "Clothes"),
            ("Eyes", "Glasses"),
            ("Head", "Hats"),
            ("Face", "Beards"),
        ]
        .into_iter()
        .map(|(icon, title)| {
            (
                format!("ui/customizeicons/icon_{}", icon.to_lowercase()),
                false,
                title.into(),
            )
        })
        .collect();
        for category in &wardrobe.equipment_catalog.categories {
            let (icon, white) = match category.kind {
                CategoryKind::Weapon => (
                    category
                        .entries
                        .iter()
                        .find(|entry| !entry.icon.is_empty())
                        .map(|entry| entry.icon.clone())
                        .unwrap_or_default(),
                    true,
                ),
                CategoryKind::Umbrella => ("ui/customizeicons/icon_umbrella".into(), false),
                CategoryKind::Pet => ("ui/customizeicons/icon_pets".into(), false),
                CategoryKind::Emote => ("ui/customizeicons/icon_emote".into(), false),
            };
            icons.push((icon, white, category.label.clone()));
        }
        self.category_cache.begin_frame();
        let mut order: Vec<usize> = (0..icons.len()).collect();
        order.sort_by_key(|&index| icons[index].1);
        let step = 52.0;
        let max = (icons.len() as f32 * step - 6.0 - rail.h).max(0.0);
        let tapped = widgets::scroll(
            rail,
            mouse,
            &mut self.category_scroll,
            max,
            &mut self.category_drag,
        );
        let mut hovered = None;
        crate::gui::layout::clip(rail);
        for (position, &i) in order.iter().enumerate() {
            let (icon, white, title) = &icons[i];
            let r = Rect::new(
                rail.x,
                rail.y + position as f32 * step - self.category_scroll,
                rail.w,
                46.0,
            );
            if r.bottom() <= rail.y || r.y >= rail.bottom() {
                continue;
            }
            let hit = rail.contains(mouse) && r.contains(mouse);
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if self.tab == i {
                    Color::from_rgba(53, 44, 41, 255)
                } else {
                    widgets::PREVIEW_SURFACE
                },
            );
            if self.tab == i {
                draw_rectangle(r.x, r.y, 2.0, r.h, ACCENT);
            }
            if let Some(texture) = self.category_cache.get(icon, *white) {
                let scale = if *white {
                    (r.w - 12.0).min(r.h - 10.0) / texture.width().max(texture.height()).max(1.0)
                } else {
                    0.65
                };
                let dest = vec2(texture.width(), texture.height()) * scale;
                draw_texture_ex(
                    texture,
                    r.x + (r.w - dest.x) * 0.5,
                    r.y + (r.h - dest.y) * 0.5,
                    if self.tab == i {
                        ACCENT
                    } else {
                        widgets::paint::icon_color(WHITE)
                    },
                    DrawTextureParams {
                        dest_size: Some(dest),
                        ..Default::default()
                    },
                );
            }
            if hit {
                hovered = Some(title.as_str());
                if tapped && self.tab != i {
                    self.tab = i;
                    self.content_drag.cancel();
                    crate::gui::audio::click();
                }
            }
        }
        crate::gui::layout::end_clip();
        if let Some(title) = hovered {
            let width = measure_text(title, Some(font), 11, 1.0).width + 16.0;
            let x = (rail.x - width - 6.0).max(0.0);
            let y = mouse.y.min(rail.bottom() - 24.0);
            draw_rectangle(x, y, width, 24.0, widgets::PREVIEW_SURFACE);
            text(title, x + 8.0, y + 16.0, font, WHITE, 11);
        }
    }
    pub fn begin_preview(&mut self) {
        // Opening always starts Idle, even when an equipment category was retained.
        self.preview_tab = Some(self.tab);
        self.category_drag.cancel();
    }
    pub fn captures_keyboard(&self) -> bool {
        self.capture_keyboard || self.native_input.active()
    }
    pub fn release_search(&mut self) {
        self.search_focused = false;
        self.capture_keyboard = false;
    }
    pub(super) fn draw(
        &mut self,
        character: &Character,
        font: &Font,
        bold: &Font,
        pointer_blocked: bool,
    ) -> Option<Intent> {
        let modal_was_open = self.native_input.active();
        let categories = 6 + character.wardrobe().equipment_catalog.categories.len();
        self.scroll.resize(categories, 0.0);
        self.tab = self.tab.min(categories - 1);
        self.cache.begin_frame();
        self.background_cache.begin_frame();
        self.sparkle_cache.begin_frame();
        if let Some(query) = self.native_input.poll() {
            self.query = query.chars().filter(|c| !c.is_control()).take(80).collect();
            self.scroll.fill(0.0);
            self.content_drag.cancel();
        }
        let size = crate::gui::layout::size();
        let w = size.x;
        let compact = crate::gui::layout::compact();
        let mouse = if pointer_blocked || self.native_input.active() {
            vec2(-10000.0, -10000.0)
        } else {
            crate::gui::layout::mouse()
        };

        let click = is_mouse_button_pressed(MouseButton::Left);
        let (_, panel) = crate::gui::layout::regions(size);
        let stacked = panel.x < 32.0;
        let rail = Rect::new(
            if stacked { panel.x } else { panel.x - 56.0 },
            panel.y + panel.h * 0.04,
            48.0,
            panel.h * 0.92,
        );
        let inset = if stacked { 60.0 } else { 0.0 };
        let (x, top, width, bottom) =
            (panel.x + inset, panel.y, panel.w - inset, panel.y + panel.h);
        let mut intent = None;
        // Header animation controls remain available without reaching for the keyboard.
        for (offset, title, direction) in [(58.0, "<", -1), (28.0, ">", 1)] {
            let r = Rect::new(
                w - offset - 16.0,
                if compact { 48.0 } else { 64.0 },
                28.0,
                28.0,
            );
            text(
                title,
                r.x + 7.0,
                r.y + 19.0,
                bold,
                if r.contains(mouse) { ACCENT } else { GRAY },
                14,
            );
            if click && r.contains(mouse) {
                crate::gui::audio::click();
                intent = Some(Intent::Pose(direction));
            }
        }
        let search_offset = 12.0;
        let summary_offset = 46.0;

        let panel = Rect::new(x, top, width, bottom - top);
        crate::gui::shadow::surface(
            panel,
            widgets::PREVIEW_SURFACE,
            crate::gui::shadow::Elevation::Panel,
        );
        self.draw_categories(character, rail, mouse, font);
        let search = Rect::new(x + 12.0, top + search_offset, width - 24.0, 28.0);
        let reset = Rect::new(search.x + search.w - 28.0, search.y, 28.0, 28.0);
        if click && !pointer_blocked {
            if search.contains(mouse) && !reset.contains(mouse) {
                crate::gui::audio::click();
                self.native_input.open(&self.query);
            }
            self.search_focused = false;
        }
        self.search_focused = self.native_input.active();
        self.capture_keyboard = self.search_focused || modal_was_open;
        let previous = self.query.clone();
        if click && reset.contains(mouse) {
            self.query.clear();
        }
        // The native widget owns editing, composition, clipboard and keyboard handling.
        while get_char_pressed().is_some() {}
        if previous != self.query {
            self.content_drag.cancel();
            self.scroll.fill(0.0);
        }
        draw_rectangle(
            search.x,
            search.y,
            search.w,
            search.h,
            Color::from_rgba(30, 31, 40, 255),
        );
        if self.search_focused {
            draw_rectangle(search.x, search.y + search.h - 1.0, search.w, 1.0, ACCENT);
        }
        let mut shown = if self.query.is_empty() {
            "Search name or ID...".to_owned()
        } else {
            self.query.clone()
        };
        while !shown.is_empty() && measure_text(&shown, Some(font), 12, 1.0).width > search.w - 42.0
        {
            shown.remove(0);
        }
        text(
            &shown,
            search.x + 8.0,
            search.y + 19.0,
            font,
            if self.query.is_empty() { GRAY } else { WHITE },
            12,
        );
        text("x", reset.x + 9.0, reset.y + 19.0, font, GRAY, 14);
        let clear = Rect::new(x + width - 72.0, top + summary_offset, 60.0, 22.0);
        text(
            "Clear all",
            clear.x,
            clear.y + 15.0,
            font,
            if clear.contains(mouse) { ACCENT } else { GRAY },
            11,
        );
        if click && clear.contains(mouse) {
            crate::gui::audio::click();
            intent = Some(Intent::ClearOutfit);
        }
        let wardrobe = character.wardrobe();
        if self.last_language != wardrobe.language {
            self.scroll.fill(0.0);
            self.last_language.clone_from(&wardrobe.language);
        }
        let intent = self.draw_grid(character, panel, mouse, font).or(intent);
        if self.preview_tab != Some(self.tab) {
            self.preview_tab = Some(self.tab);
            if self.tab >= 6 && intent.is_none() {
                return Some(Intent::PreviewCategory(self.tab - 6));
            }
        }
        intent
    }
}
