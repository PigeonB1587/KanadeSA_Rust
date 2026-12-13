//! Inspector.

use super::controls::{CONTENT_BUTTONS, CONTENT_TAP};
use super::*;

impl BoothUi {
    pub(super) fn draw_inspector(
        &mut self,
        booth: &mut Booth,
        font: &Font,
        bold: &Font,
        mouse: Vec2,
    ) {
        let background = booth.backgrounds[booth.background].clone();
        let (_, panel) = self.rects();
        crate::gui::shadow::surface(panel, SURFACE, crate::gui::shadow::Elevation::Panel);
        let inner_width = panel.w - PANEL_PADDING * 2.0;
        let tab_width = (inner_width - GAP * 2.0) / 3.0;
        let titles = ["Transform", "Animation", "Recorder"];
        let font_size = [11, 10, 9]
            .into_iter()
            .find(|size| {
                titles.iter().enumerate().all(|(i, title)| {
                    measure_text(title, Some(font), *size, 1.0).width
                        + if i == 2 { 10.0 } else { 0.0 }
                        <= tab_width - 8.0
                })
            })
            .unwrap_or(9);
        for (i, title) in titles.iter().enumerate() {
            let rect = Rect::new(
                panel.x + PANEL_PADDING + i as f32 * (tab_width + GAP),
                panel.y + PANEL_PADDING,
                tab_width,
                CONTROL_HEIGHT,
            );
            if button("", rect, font, mouse, true, self.tab == i) {
                self.tab = i;
                self.scroll = 0.0;
                self.scroll_drag.cancel();
                self.slider = None;
                self.slider_start = None;
                self.content_tap = None;
            }
            let marker_width = if i == 2 { 10.0 } else { 0.0 };
            let text = measure_text(title, Some(font), font_size, 1.0);
            let start = rect.x + (rect.w - text.width - marker_width) * 0.5;
            if i == 2 {
                crate::gui::widgets::paint::draw_circle(
                    start + 3.0,
                    rect.y + rect.h * 0.5,
                    3.0,
                    RED,
                );
            }
            label(
                title,
                start + if i == 2 { 10.0 } else { 0.0 },
                rect.y + (rect.h - text.height) * 0.5 + text.offset_y,
                font_size,
                font,
                if self.tab == i { ACCENT } else { WHITE },
                rect.w,
            );
        }
        let area = Rect::new(
            panel.x + PANEL_PADDING,
            panel.y + CONTROL_HEIGHT + PANEL_PADDING * 2.0,
            inner_width,
            (panel.h - CONTROL_HEIGHT - PANEL_PADDING * 3.0).max(1.0),
        );
        let max = (self.inspector_heights[self.tab] - area.h).max(0.0);
        self.scroll = self.scroll.clamp(0.0, max);
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        let released = is_mouse_button_released(MouseButton::Left);
        if !area.contains(mouse) && mouse.x < -9999.0 {
            self.content_tap = None;
            self.slider = None;
            self.slider_start = None;
            self.scroll_drag.cancel();
        }
        if pressed && area.contains(mouse) {
            self.content_tap = Some(mouse);
        }
        if self
            .content_tap
            .is_some_and(|start| start.distance(mouse) > 7.0)
        {
            self.content_tap = None;
        }
        let tapped = released && self.content_tap.take().is_some();
        let scroll_gesture = self.slider_start.is_some_and(|(start, _)| {
            let movement = mouse - start;
            movement.y.abs() > 7.0 && movement.y.abs() > movement.x.abs()
        });
        // A vertical gesture that starts on a slider scrolls the panel and
        // restores the value touched on press. Horizontal movement edits it.
        if self.slider.is_none() || scroll_gesture {
            crate::gui::widgets::scroll(area, mouse, &mut self.scroll, max, &mut self.scroll_drag);
        }
        crate::gui::layout::clip(area);
        let hit_mouse = if self.slider.is_some() || (area.contains(mouse) && (tapped || pressed)) {
            mouse
        } else {
            vec2(-10000.0, -10000.0)
        };
        let x = area.x;
        let mut y = area.y - self.scroll;
        let w = area.w;
        CONTENT_BUTTONS.with(|value| value.set(true));
        CONTENT_TAP.with(|value| value.set(tapped));
        if self.tab == 2 {
            label("PHOTO, PSD & GIF", x, y + 19.0, 12, bold, GRAY, w);
            y += 32.0;
            if button(
                "Photo · PNG (F12)",
                Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                bold,
                hit_mouse,
                true,
                false,
            ) {
                self.photo_requested = true;
            }
            y += ROW_STEP;
            for (title, mode) in [
                ("PSD: Simple Stage", crate::booth::PsdMode::Stage),
                ("PSD: Adventure", crate::booth::PsdMode::Adventure),
            ] {
                if button(
                    title,
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    !self.recorder.busy(),
                    false,
                ) {
                    self.psd_requested = Some(mode);
                }
                y += ROW_STEP;
            }
            let can_record = booth.selected().is_some_and(|c| {
                c.duration() > 0.0 && c.animation.tracks[c.animation.control_track].speed > 0.0
            });
            if button(
                if self.recorder.busy() {
                    "Cancel recording"
                } else {
                    "Record GIF"
                },
                Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                font,
                hit_mouse,
                self.recorder.busy() || can_record,
                self.recorder.busy(),
            ) {
                if self.recorder.busy() {
                    self.recorder.cancel();
                } else {
                    let (width, height) = self.output_size([480, 720, 1080][self.gif_size]);
                    let options = crate::recorder::Options {
                        width,
                        height,
                        fps: [10, 20, 25, 50][self.gif_fps],
                        colors: [64, 128, 256][self.gif_quality],
                        dither: self.gif_quality > 0,
                    };
                    let result = booth.project_directory().and_then(|directory| {
                        self.recorder.start(booth, options, &directory.join("gifs"))
                    });
                    if let Err(error) = result {
                        notifications::error(error);
                    }
                }
            }
            y += 52.0;
            let duration = booth.selected().map_or(0.0, |c| {
                c.duration()
                    / c.animation.tracks[c.animation.control_track]
                        .speed
                        .max(0.00001)
            });
            label(
                &if self.recorder.busy() {
                    self.recorder.progress.clone()
                } else {
                    format!("Duration: {duration:.2}s · selected role control track")
                },
                x,
                y,
                11,
                font,
                GRAY,
                w,
            );
            y += 16.0;
            label(
                "GIF: ffmpeg required · project/gifs/",
                x,
                y,
                11,
                font,
                GRAY,
                w,
            );
            y += 20.0;
            let titles = [
                format!("Photo size: {} px", [1280, 1920, 2560][self.photo_size]),
                format!(
                    "GIF size: {} · {} px",
                    ["Small", "Balanced", "Large"][self.gif_size],
                    [480, 720, 1080][self.gif_size]
                ),
                format!("GIF frame rate: {} fps", [10, 20, 25, 50][self.gif_fps]),
                format!(
                    "GIF quality: {}",
                    ["Small file", "Balanced", "Best"][self.gif_quality]
                ),
                format!(
                    "Shadows: {}",
                    if booth.render_options.shadows {
                        "on"
                    } else {
                        "off"
                    }
                ),
                format!(
                    "Pets: {}",
                    if booth.render_options.pets {
                        "on"
                    } else {
                        "off"
                    }
                ),
                format!(
                    "Level gems: {}",
                    if booth.render_options.gems {
                        "on"
                    } else {
                        "off"
                    }
                ),
            ];
            for (i, title) in titles.iter().enumerate() {
                if button(
                    title,
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    !self.recorder.busy(),
                    false,
                ) {
                    match i {
                        0 => self.photo_size = (self.photo_size + 1) % 3,
                        1 => self.gif_size = (self.gif_size + 1) % 3,
                        2 => self.gif_fps = (self.gif_fps + 1) % 4,
                        3 => self.gif_quality = (self.gif_quality + 1) % 3,
                        4 => booth.render_options.shadows = !booth.render_options.shadows,
                        5 => booth.render_options.pets = !booth.render_options.pets,
                        _ => booth.render_options.gems = !booth.render_options.gems,
                    }
                }
                y += ROW_STEP;
            }
            label("SCENE & RENDER", x, y + 19.0, 12, bold, GRAY, w);
            y += 32.0;
            let name = crate::gui::scenes::name(&booth.backgrounds[booth.background]);
            if button(
                &format!("Background: {name}"),
                Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                font,
                hit_mouse,
                true,
                false,
            ) {
                self.scene_picker = true;
                self.scene_gallery.open();
            }
            y += ROW_STEP;
            if button(
                match booth.watermark {
                    Watermark::Hidden => "Watermark: hidden",
                    Watermark::Left => "Watermark: bottom left",
                    Watermark::Right => "Watermark: bottom right",
                },
                Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                font,
                hit_mouse,
                true,
                false,
            ) {
                booth.watermark = match booth.watermark {
                    Watermark::Hidden => Watermark::Right,
                    Watermark::Right => Watermark::Left,
                    Watermark::Left => Watermark::Hidden,
                };
            }
            y += ROW_STEP;
            if button(
                if booth.transparent {
                    "Transparent PNG / GIF: on"
                } else {
                    "Transparent PNG / GIF: off"
                },
                Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                font,
                hit_mouse,
                booth.backgrounds[booth.background].transparency_option,
                booth.transparent,
            ) {
                booth.transparent = !booth.transparent;
            }
            y += 52.0;
            label(
                "Green backdrop supports transparency",
                x,
                y,
                11,
                font,
                GRAY,
                w,
            );
            y += 20.0;
            let (width, height) = self.output_size([1280, 1920, 2560][self.photo_size]);
            label(
                &format!("Photo: {width} × {height} · excludes GUI"),
                x,
                y,
                11,
                font,
                GRAY,
                w,
            );
            y += 28.0;
            label("PROJECT OUTPUT", x, y + 19.0, 12, bold, GRAY, w);
            y += 44.0;
            label(
                &booth
                    .project_directory()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_else(|_| "Create a project to export".into()),
                x,
                y,
                11,
                font,
                GRAY,
                w,
            );
        } else if let Some(c) = booth.selected_mut() {
            if self.tab == 0 {
                label(c.name(), x, y + 20.0, 14, bold, WHITE, w);
                y += 32.0;
                let tint = Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT);
                if button("Color Tint", tint, font, hit_mouse, true, false) {
                    self.color_picker.open(c.id.clone(), c.placement.color);
                }
                crate::gui::widgets::paint::draw_swatch(
                    x + w - 34.0,
                    y + 5.0,
                    26.0,
                    26.0,
                    Color::new(
                        c.placement.color[0],
                        c.placement.color[1],
                        c.placement.color[2],
                        c.placement.color[3],
                    ),
                );
                y += ROW_STEP;
                let p = &mut c.placement;
                slider(
                    "Left / right (scene units)",
                    &mut p.position[0],
                    -8.88,
                    8.88,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                let old_y = p.position[1];
                slider(
                    "Near / far (higher = farther)",
                    &mut p.position[1],
                    -5.0,
                    4.5,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                p.height += p.position[1] - old_y;
                let mut elevation = p.height - p.position[1];
                slider(
                    "Height above ground (0 = grounded)",
                    &mut elevation,
                    -5.0 - p.position[1],
                    8.0 - p.position[1],
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                p.height = p.position[1] + elevation;
                slider(
                    "Character size",
                    &mut p.scale,
                    0.05,
                    3.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                slider(
                    "Character rotation",
                    &mut p.rotation,
                    -180.0,
                    180.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                slider(
                    "Target relative angle",
                    &mut p.target_angle,
                    -180.0,
                    180.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                slider(
                    "Shadow opacity",
                    &mut p.shadow_alpha,
                    0.0,
                    1.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                if button(
                    if p.face_right {
                        "Character mirror: off"
                    } else {
                        "Character mirror: on"
                    },
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    true,
                    !p.face_right,
                ) {
                    p.face_right = !p.face_right;
                }
                y += ROW_STEP;
                if button(
                    if p.pet_face_right {
                        "Pet mirror: off"
                    } else {
                        "Pet mirror: on"
                    },
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    true,
                    !p.pet_face_right,
                ) {
                    p.pet_face_right = !p.pet_face_right;
                }
                y += ROW_STEP;
                let scale = perspective(&background, p.position[1]);
                if button(
                    if p.pet_reference == ReferenceFrame::Character {
                        "Pet frame: character"
                    } else {
                        "Pet frame: world"
                    },
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    true,
                    false,
                ) {
                    p.pet_position = if p.pet_reference == ReferenceFrame::Character {
                        [
                            p.position[0] + p.pet_position[0] * scale,
                            p.position[1] + p.pet_position[1] * scale,
                        ]
                    } else {
                        [
                            (p.pet_position[0] - p.position[0]) / scale,
                            (p.pet_position[1] - p.position[1]) / scale,
                        ]
                    };
                    p.pet_reference = if p.pet_reference == ReferenceFrame::Character {
                        ReferenceFrame::World
                    } else {
                        ReferenceFrame::Character
                    };
                }
                y += ROW_STEP;
                slider(
                    "Pet X",
                    &mut p.pet_position[0],
                    -12.0,
                    12.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                slider(
                    "Pet Y",
                    &mut p.pet_position[1],
                    -8.0,
                    8.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                let mut level = c.level as f32;
                slider(
                    "Level / GEM",
                    &mut level,
                    0.0,
                    999.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                c.level = level.round() as u32;
            } else {
                if button(
                    &format!("Preset: {}  >", c.animation.action.label()),
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    true,
                    false,
                ) {
                    self.clip_picker = true;
                }
                y += ROW_STEP;
                if button(
                    if c.animation.paused { "Play" } else { "Pause" },
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    true,
                    c.animation.paused,
                ) {
                    c.animation.paused = !c.animation.paused;
                }
                y += ROW_STEP;
                let duration = c.duration();
                let mut time = c.animation.tracks[c.animation.control_track].time;
                if duration > 0.0 {
                    time = if c.animation.tracks[c.animation.control_track].looping {
                        time.rem_euclid(duration)
                    } else {
                        time.min(duration)
                    };
                }
                if slider(
                    "Progress (seconds)",
                    &mut time,
                    0.0,
                    duration.max(0.001),
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                ) {
                    c.seek(time);
                }
                let t = &mut c.animation.tracks[c.animation.control_track];
                slider(
                    "Playback speed",
                    &mut t.speed,
                    0.0,
                    4.0,
                    x,
                    &mut y,
                    w,
                    font,
                    hit_mouse,
                    &mut self.slider,
                    &mut self.slider_start,
                );
                if button(
                    if t.looping { "Loop: on" } else { "Loop: off" },
                    Rect::new(x, y, w, INSPECTOR_CONTROL_HEIGHT),
                    font,
                    hit_mouse,
                    true,
                    t.looping,
                ) {
                    t.looping = !t.looping;
                }
                y += ROW_STEP;
            }
        } else {
            label(
                "Add a role to edit its properties",
                x,
                y + 24.0,
                12,
                font,
                GRAY,
                w,
            );
            y += INSPECTOR_CONTROL_HEIGHT;
        }
        self.inspector_heights[self.tab] = (y + self.scroll - area.y + 12.0).max(0.0);
        self.scroll = self
            .scroll
            .clamp(0.0, (self.inspector_heights[self.tab] - area.h).max(0.0));
        crate::gui::layout::end_clip();
        CONTENT_BUTTONS.with(|value| value.set(false));
        CONTENT_TAP.with(|value| value.set(false));
        if !is_mouse_button_down(MouseButton::Left) {
            self.slider = None;
            self.slider_start = None;
        }
    }
}
