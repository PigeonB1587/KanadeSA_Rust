//! Touch-sized booth controls, a scrollable inspector and the retained Preview layer.
use super::drag_scroll::DragScroll;
use super::layout::{BoothLayout, CONTROL_HEIGHT, GAP, MARGIN, TOPBAR_HEIGHT};
use super::notifications;
use super::widgets::paint::{draw_line, draw_rectangle, draw_text_ex, draw_texture_ex};
use crate::{
    booth::{Booth, canvas_to_world, perspective, world_to_canvas},
    model::{ReferenceFrame, Watermark},
};
use macroquad::prelude::*;

const ACCENT: Color = Color::new(0.925, 0.604, 0.361, 1.0);
const SURFACE: Color = Color::new(0.078, 0.082, 0.11, 0.97);
const CONTROL: Color = Color::new(0.12, 0.125, 0.16, 1.0);
const PANEL_PADDING: f32 = super::layout::INSPECTOR_PADDING;
const INSPECTOR_CONTROL_HEIGHT: f32 = 36.0;
const ROW_STEP: f32 = INSPECTOR_CONTROL_HEIGHT + PANEL_PADDING;
const RATIOS: [(&str, u32, u32); 8] = [
    ("16:9", 16, 9),
    ("16:10", 16, 10),
    ("4:3", 4, 3),
    ("3:2", 3, 2),
    ("1:1", 1, 1),
    ("4:5", 4, 5),
    ("3:4", 3, 4),
    ("9:16", 9, 16),
];

pub struct BoothUi {
    recorder: crate::recorder::Recorder,
    photo_requested: bool,
    psd_requested: Option<crate::booth::PsdMode>,
    photo_size: usize,
    gif_size: usize,
    gif_fps: usize,
    gif_quality: usize,
    pub preview: bool,
    ratio: usize,
    ratio_open: bool,
    ratio_transition: super::widgets::Transition,
    ratio_scroll: f32,
    ratio_drag: DragScroll,
    tab: usize,
    inspector: bool,
    scroll: f32,
    inspector_heights: [f32; 3],
    scroll_drag: DragScroll,
    actor_drag: Option<(usize, bool, Vec2)>,
    slider: Option<String>,
    slider_start: Option<(Vec2, f32)>,
    content_tap: Option<Vec2>,
    modal_this_frame: bool,
    color_picker: super::color_picker::ColorPicker,
    scene_picker: bool,
    scene_transition: super::widgets::Transition,
    preset_transition: super::widgets::Transition,
    scene_gallery: super::scenes::SceneGallery,
    projects: super::projects::Projects,
    project_font: Option<Font>,
    clip_picker: bool,
    clip_scroll: f32,
    clip_drag: DragScroll,
    equipment: super::equipment::EquipmentPicker,
}
impl Default for BoothUi {
    fn default() -> Self {
        Self {
            recorder: Default::default(),
            photo_requested: false,
            psd_requested: None,
            photo_size: 1,
            gif_size: 1,
            gif_fps: 1,
            gif_quality: 1,
            preview: false,
            ratio: 0,
            ratio_open: false,
            ratio_transition: super::widgets::Transition::default(),
            ratio_scroll: 0.0,
            ratio_drag: DragScroll::default(),
            tab: 0,
            inspector: true,
            scroll: 0.0,
            inspector_heights: [0.0; 3],
            scroll_drag: DragScroll::default(),
            actor_drag: None,
            slider: None,
            slider_start: None,
            content_tap: None,
            modal_this_frame: false,
            color_picker: super::color_picker::ColorPicker::default(),
            scene_picker: false,
            scene_transition: super::widgets::Transition::default(),
            preset_transition: super::widgets::Transition::default(),
            scene_gallery: super::scenes::SceneGallery::default(),
            projects: super::projects::Projects::default(),
            project_font: None,
            clip_picker: false,
            clip_scroll: 0.0,
            clip_drag: DragScroll::default(),
            equipment: super::equipment::EquipmentPicker::default(),
        }
    }
}

impl BoothUi {
    pub fn tick_recorder(&mut self) {
        if let Some(result) = self.recorder.tick() {
            match result {
                Ok(path) => notifications::success(format!("GIF saved: {}", path.display())),
                Err(error) if error == "Recording cancelled" => notifications::info(error),
                Err(error) => notifications::error(error),
            }
        }
    }
    pub fn take_photo(&mut self, booth: &mut Booth) {
        let (width, height) = self.output_size([1280, 1920, 2560][self.photo_size]);
        match booth.capture(width, height) {
            Ok(path) => notifications::success(format!("Photo saved: {}", path.display())),
            Err(error) => notifications::error(error),
        }
    }
    pub fn blocks_input(&self) -> bool {
        self.color_picker.visible()
            || self.ratio_open
            || self.ratio_transition.visible()
            || self.scene_picker
            || self.scene_transition.visible()
            || self.preset_transition.visible()
            || self.clip_picker
            || self.equipment.is_open()
            || self.projects.visible()
            || self.modal_this_frame
    }
    pub fn rects(&self) -> (Rect, Rect) {
        let layout = BoothLayout::new(super::layout::size(), self.inspector);
        let (_, rw, rh) = RATIOS[self.ratio];
        (layout.canvas(rw as f32 / rh as f32), layout.inspector)
    }
    pub fn output_size(&self, longest: u32) -> (u32, u32) {
        let (_, w, h) = RATIOS[self.ratio];
        let max = w.max(h);
        ((longest * w / max).max(1), (longest * h / max).max(1))
    }
    pub fn draw_canvas(&self, booth: &Booth) {
        let (canvas, _) = self.rects();
        draw_rectangle(
            canvas.x - 1.0,
            canvas.y - 1.0,
            canvas.w + 2.0,
            canvas.h + 2.0,
            Color::from_rgba(55, 56, 68, 255),
        );
        draw_texture_ex(
            &booth.target.texture,
            canvas.x,
            canvas.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(canvas.w, canvas.h)),
                flip_y: true,
                ..Default::default()
            },
        );
        if let Some(c) = booth.selected() {
            let point = world_to_canvas(c.placement.position, vec2(canvas.w, canvas.h))
                + vec2(canvas.x, canvas.y);
            draw_line(
                point.x - 8.0,
                point.y + 5.0,
                point.x + 8.0,
                point.y + 5.0,
                2.0,
                ACCENT,
            );
        }
    }
    fn result<T>(&mut self, result: Result<T, String>, success: &str) -> Option<T> {
        match result {
            Ok(value) => {
                notifications::success(success);
                Some(value)
            }
            Err(error) => {
                notifications::error(error);
                None
            }
        }
    }
    pub fn draw(&mut self, booth: &mut Booth, font: &Font, bold: &Font, blocked: bool) {
        self.modal_this_frame = self.scene_picker
            || self.ratio_open
            || self.ratio_transition.visible()
            || self.color_picker.visible()
            || self.scene_transition.visible()
            || self.preset_transition.visible()
            || self.clip_picker
            || self.equipment.is_open()
            || self.projects.visible();
        let size = super::layout::size();
        let raw_mouse = super::layout::mouse();
        let modal = self.blocks_input();
        let mouse = if blocked || modal {
            vec2(-10000.0, -10000.0)
        } else {
            raw_mouse
        };
        let layout = BoothLayout::new(size, self.inspector);
        super::shadow::surface(
            Rect::new(0.0, 0.0, size.x, TOPBAR_HEIGHT),
            SURFACE,
            super::shadow::Elevation::Panel,
        );
        super::settings::Settings::draw_button(layout.settings, bold);
        let title_left = layout.ratio.right() + MARGIN;
        let title_right = if layout.wrapped {
            layout.output[0].x
        } else {
            layout.inspector.x
        };
        if title_right - title_left > 80.0 {
            control_label(
                booth
                    .project
                    .as_ref()
                    .map(|project| project.name.as_str())
                    .unwrap_or("Choose a project"),
                Rect::new(
                    title_left,
                    layout.ratio.y,
                    title_right - title_left - GAP,
                    CONTROL_HEIGHT,
                ),
                13,
                self.project_font.as_ref().unwrap_or(font),
                ACCENT,
                false,
            );
        }
        let actions = ["+ Role", "- Role", "Preview", "Scene", "Inspect"];
        let action_font_size = [12, 11, 10]
            .into_iter()
            .find(|size| {
                actions.iter().zip(&layout.actions).all(|(title, rect)| {
                    measure_text(title, Some(bold), *size, 1.0).width <= rect.w - 8.0
                })
            })
            .unwrap_or(10);
        for (i, title) in actions.iter().enumerate() {
            let r = layout.actions[i];
            let enabled = match i {
                1 | 2 => booth.selected.is_some(),
                _ => true,
            };
            let clicked = centered_button(
                title,
                r,
                action_font_size,
                bold,
                mouse,
                enabled,
                i == 4 && self.inspector,
                CONTROL,
            );
            if clicked {
                match i {
                    0 => {
                        let result = booth.add_or_restore();
                        self.result(result, "Independent role added");
                    }
                    1 => booth.remove(),
                    2 => self.preview = true,
                    3 => {
                        self.scene_picker = true;
                        self.scene_gallery.open();
                    }
                    4 => self.inspector = !self.inspector,
                    _ => {}
                }
            }
        }
        let mut deferred = None;
        let footer = layout.footer;
        let role_width = footer.w;
        let total = booth.active_count();
        if total > 0 {
            for (i, title) in ["<", ">"].iter().enumerate() {
                if centered_button(
                    title,
                    Rect::new(footer.x + i as f32 * (32.0 + GAP), footer.y, 32.0, footer.h),
                    12,
                    font,
                    mouse,
                    true,
                    false,
                    CONTROL,
                ) {
                    let current = booth.selected.unwrap_or(0);
                    booth.selected = Some((current + if i == 0 { total - 1 } else { 1 }) % total);
                }
            }
            let selected = booth.selected.unwrap_or(0);
            control_label(
                &format!(
                    "Role {} / {} · {}",
                    selected + 1,
                    total,
                    booth.characters[selected].name()
                ),
                Rect::new(
                    footer.x + 72.0,
                    footer.y,
                    (role_width - 72.0).max(1.0),
                    footer.h,
                ),
                12,
                font,
                WHITE,
                false,
            );
        } else {
            control_label(
                "No roles · tap + Role to add",
                Rect::new(footer.x, footer.y, role_width, footer.h),
                12,
                font,
                GRAY,
                false,
            );
        }
        // Small windows wrap output controls into the toolbar's second row.
        for (i, title) in ["Projects", "Save project"].iter().enumerate() {
            let r = layout.output[i];
            let clicked = centered_button(
                title,
                r,
                if layout.wrapped { 10 } else { 11 },
                bold,
                mouse,
                !self.recorder.busy(),
                false,
                if layout.wrapped { SURFACE } else { CONTROL },
            );
            if clicked {
                deferred = Some(i);
            }
        }
        self.equipment.toolbar(booth, self.rects().0, font, mouse);
        self.handle_drag(booth, mouse, blocked || modal || self.equipment.is_open());
        if self.inspector {
            self.draw_inspector(
                booth,
                font,
                bold,
                if self.equipment.is_open() {
                    vec2(-10000.0, -10000.0)
                } else {
                    mouse
                },
            );
        }
        let ratio_button = layout.ratio;
        if centered_button(
            &format!("{}  v", RATIOS[self.ratio].0),
            ratio_button,
            12,
            bold,
            mouse,
            true,
            false,
            SURFACE,
        ) {
            self.ratio_open = true;
        }
        self.draw_ratio_picker(font, bold, raw_mouse, blocked || self.projects.visible());
        self.color_picker
            .draw(booth, font, bold, blocked || self.projects.visible());
        if self.scene_picker || self.scene_transition.visible() {
            self.draw_scene_picker(
                booth,
                font,
                bold,
                if blocked || self.projects.visible() {
                    vec2(-10000.0, -10000.0)
                } else {
                    raw_mouse
                },
            );
        }
        if self.clip_picker || self.preset_transition.visible() {
            self.draw_clip_picker(
                booth,
                font,
                bold,
                if blocked || self.projects.visible() {
                    vec2(-10000.0, -10000.0)
                } else {
                    raw_mouse
                },
            );
        }
        if let Some(result) = self.equipment.draw(
            booth,
            font,
            bold,
            if blocked || self.projects.visible() {
                vec2(-10000.0, -10000.0)
            } else {
                raw_mouse
            },
        ) {
            self.result(result, "Booth selection updated");
        }
        if let Some(action) = deferred {
            match action {
                0 => {
                    self.projects.open();
                }
                1 => {
                    self.save_project(booth);
                }
                _ => {}
            }
            super::layout::begin();
        }
        if self.projects.visible() {
            if let Some((action, save_first)) = self.projects.draw(
                booth,
                font,
                bold,
                self.project_font.as_ref().unwrap_or(font),
                if blocked {
                    super::widgets::BLOCKED
                } else {
                    raw_mouse
                },
                self.recorder.busy(),
            ) {
                self.project_action(booth, action, save_first);
                super::layout::begin();
            }
        }
        self.modal_this_frame |= self.projects.visible();
        if self.photo_requested {
            self.photo_requested = false;
            self.take_photo(booth);
            super::layout::begin();
        }
        if let Some(mode) = self.psd_requested.take() {
            let (width, height) = self.output_size([1280, 1920, 2560][self.photo_size]);
            match booth.export_psd(width, height, mode) {
                Ok(path) => notifications::success(format!("PSD saved: {}", path.display())),
                Err(error) => notifications::error(error),
            }
            super::layout::begin();
        }
    }
}

mod inspector;
mod interaction;
mod pickers;
mod preferences;
mod projects;
#[cfg(test)]
mod tests;

mod controls;
use controls::{button, button_with_fill, centered_button, slider};
pub use controls::{control_label, label, selected_label};
