use super::{design::*, frame::*, layout, message::*, settings};
use crate::{
    booth::{Booth, resource_path, world_to_canvas},
    model::Watermark,
    preferences::Preferences,
    project::RATIOS,
    recorder::Recorder,
};
use macroquad::prelude::*;
mod actor;
mod drag;
pub(super) use drag::Drag;

#[derive(Default)]
pub(super) struct Studio {
    pub mode: Mode,
    pub section: Section,
    pub format: Format,
    pub ratio: usize,
    pub recorder: Recorder,
    pub drag: Drag,
}
impl Studio {
    pub fn dimensions(&self, long: u32) -> (u32, u32) {
        let (w, h) = [
            (16, 9),
            (16, 10),
            (4, 3),
            (3, 2),
            (1, 1),
            (4, 5),
            (3, 4),
            (9, 16),
        ][self.ratio];
        (w * long / w.max(h), h * long / w.max(h))
    }
    pub fn live_canvas(s: Vec2) -> Rect {
        Rect::new(0., 0., s.x, s.y)
    }
    pub fn preview_canvas(&self, s: Vec2) -> Rect {
        if self.mode != Mode::Capture {
            return Self::live_canvas(s);
        }
        // The capture tab previews the actual export framing. The live
        // editor camera, by contrast, uses the window's own aspect ratio.
        let (w, h) = self.dimensions(1440);
        layout::fit(s, w as f32 / h as f32)
    }
    pub fn view(&self, f: &mut Frame, b: &Booth, p: &Preferences, o: &Offsets) {
        let s = f.size;
        if self.mode == Mode::Actors
            && let Some(c) = b.selected()
        {
            let canvas = Self::live_canvas(s);
            let pos = world_to_canvas(c.placement.position, canvas.size());
            f.move_marker = Some(Rect::new(pos.x - 65., pos.y - 52., 130., 104.));
        }
        self.tabs(f);
        let area = Rect::new(EDGE, 156. * UNIT, PANEL, s.y - 204. * UNIT);
        match self.mode {
            Mode::Background => backgrounds(f, b, area, o),
            Mode::Actors => actor::view(f, b, area, self.section, o),
            Mode::Capture => self.capture(f, b, p, area),
        }
        let can_leave = !self.recorder.busy();
        for (i, (title, msg)) in [
            ("项目", Msg::Dialog(Modal::Project)),
            ("保存", Msg::Save),
            ("设置", Msg::Dialog(Modal::Settings(Page::General))),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::new(s.x - EDGE - 254. + i as f32 * 88., s.y - 60., 78., ROW);
            f.button(
                r,
                title,
                msg,
                if can_leave {
                    Tone::Plain
                } else {
                    Tone::Disabled
                },
            );
        }
    }
    fn tabs(&self, f: &mut Frame) {
        let tabs = Rect::new(EDGE, TOP, 148. * UNIT, 52. * UNIT);
        f.image(tabs, "assets/ui/studio/BoothTabsBG.png");
        for (i, (mode, icon)) in [
            (Mode::Background, "Scene"),
            (Mode::Actors, "Animal"),
            (Mode::Capture, "Save"),
        ]
        .into_iter()
        .enumerate()
        {
            let rect = Rect::new(
                EDGE + 2. * UNIT + i as f32 * EDGE,
                TOP + 2. * UNIT,
                EDGE,
                EDGE,
            );
            if mode == self.mode {
                f.shape(rect, Shape::Card, SELECTION);
                f.image(
                    Rect::new(
                        rect.center().x - 14. * UNIT,
                        144. * UNIT,
                        28. * UNIT,
                        16. * UNIT,
                    ),
                    "assets/ui/studio/BoothTabPointer.png",
                );
            }
            f.image(
                layout::inset(rect, 5.),
                format!("assets/ui/studio/BoothTab{icon}.png"),
            );
            f.hit(rect, Msg::Mode(mode));
        }
        f.button(
            Rect::new(tabs.right() + GAP, TOP, 92., ROW),
            "隐藏界面",
            Msg::Hide,
            Tone::Plain,
        );
    }
    fn capture(&self, f: &mut Frame, b: &Booth, p: &Preferences, area: Rect) {
        let r = Rect { h: 530., ..area };
        f.panel(r, Shape::Booth);
        f.title(row(r, GAP), "拍摄与导出");
        let width = (r.w - 2. * PAD) / 3.;
        for (i, (fmt, name)) in [
            (Format::Photo, "照片"),
            (Format::Gif, "动图"),
            (Format::Psd, "PSD"),
        ]
        .into_iter()
        .enumerate()
        {
            f.button(
                Rect::new(r.x + PAD + i as f32 * width, r.y + 50., width - 2., ROW),
                name,
                Msg::Format(fmt),
                selected(fmt == self.format),
            );
        }
        f.button(
            row(r, 96.),
            format!("画面比例    {}", RATIOS[self.ratio]),
            Msg::Ratio,
            Tone::Plain,
        );
        let keys = if self.format == Format::Gif {
            &settings::OUTPUT[1..]
        } else {
            &settings::OUTPUT[..1]
        };
        for (i, &key) in keys.iter().chain(settings::VISIBLE.iter()).enumerate() {
            f.button(
                row(r, 136. + i as f32 * 39.),
                settings::caption(p, key),
                Msg::Set(key),
                Tone::Plain,
            );
        }
        let y = 136. + (keys.len() + 3) as f32 * 39.;
        let mark = match b.watermark {
            Watermark::Hidden => "隐藏",
            Watermark::Left => "左下角",
            Watermark::Right => "右下角",
        };
        f.button(
            row(r, y),
            format!("水印    {mark}"),
            Msg::Watermark,
            Tone::Plain,
        );
        f.button(
            row(r, y + 39.),
            format!("透明背景    {}", settings::switch(b.transparent)),
            Msg::Transparent,
            if b.backgrounds[b.background].transparency_option {
                selected(b.transparent)
            } else {
                Tone::Disabled
            },
        );
        if self.recorder.busy() {
            f.label(row(r, 448.), &self.recorder.progress, SMALL, f.palette.text);
            f.button(row(r, 486.), "取消录制", Msg::Gif, Tone::Accent);
            return;
        }
        match self.format {
            Format::Photo => f.button(row(r, 486.), "拍摄照片    F12", Msg::Photo, Tone::Primary),
            Format::Psd => {
                f.button(row(r, 440.), "舞台分层", Msg::Psd, Tone::Primary);
                f.button(row(r, 486.), "精细分层与图册", Msg::Layers, Tone::Primary);
            }
            Format::Gif => {
                let duration = b
                    .selected()
                    .and_then(|c| {
                        let speed = c.animation.tracks.get(c.animation.control_track)?.speed;
                        (speed > 0.).then(|| c.duration() / speed)
                    })
                    .unwrap_or_default();
                f.label(
                    row(r, 448.),
                    format!("时长   {duration:.2} 秒"),
                    SMALL,
                    f.palette.text,
                );
                f.button(row(r, 486.), "录制动图", Msg::Gif, enabled(duration > 0.));
            }
        }
    }
}
fn backgrounds(f: &mut Frame, b: &Booth, r: Rect, o: &Offsets) {
    f.panel(r, Shape::Booth);
    f.title(row(r, GAP), "背景");
    let area = Rect::new(r.x + PAD, r.y + 44., r.w - 2. * PAD, r.h - 52.);
    let window = f.list(List::Backgrounds, area, b.backgrounds.len(), 116., 1, o);
    for (i, bg) in b
        .backgrounds
        .iter()
        .enumerate()
        .skip(window.first)
        .take(window.count)
    {
        let cell = Rect::new(
            area.x + 4.,
            area.y + (i - window.first) as f32 * 116. - window.shift,
            228. * UNIT,
            132. * UNIT,
        );
        if i == b.background {
            f.art(
                cell,
                "assets/ui/studio/BoothSceneButtonHighlight.png",
                SELECTION,
                0.,
            );
        }
        f.art(
            layout::inset(cell, 3.),
            format!("assets/{}", resource_path(&bg.thumb)),
            Color::new(bg.color[0], bg.color[1], bg.color[2], 1.),
            0.,
        );
        let name = if bg.transparency_option {
            "绿布"
        } else {
            bg.img.split('/').nth(1).unwrap_or(&bg.img)
        };
        f.label(
            Rect {
                y: cell.bottom(),
                h: 24.,
                ..cell
            },
            name,
            SMALL,
            f.palette.text,
        );
        f.hit(
            Rect {
                h: cell.h + 24.,
                ..cell
            },
            Msg::Scene(i),
        );
    }
    f.end_list(window);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_viewport_uses_window_aspect_and_capture_previews_export_ratio() {
        for (ratio, label) in RATIOS.iter().enumerate() {
            let mut studio = Studio {
                ratio,
                ..Default::default()
            };
            let (w, h) = studio.dimensions(1440);
            let (a, b) = label.split_once(':').unwrap();
            assert_eq!(w * b.parse::<u32>().unwrap(), h * a.parse::<u32>().unwrap());
            assert_eq!(w.max(h), 1440);
            for screen in [vec2(1600., 720.), vec2(800., 900.)] {
                let (width, height, _) = layout::dimensions(screen.x, screen.y);
                let s = vec2(width, height);
                for mode in [Mode::Actors, Mode::Background] {
                    studio.mode = mode;
                    assert_eq!(studio.preview_canvas(s), Rect::new(0., 0., s.x, s.y));
                }
                studio.mode = Mode::Capture;
                let canvas = studio.preview_canvas(s);
                assert!(canvas.w <= s.x + 0.01 && canvas.h <= s.y + 0.01);
                assert!((canvas.w / canvas.h - w as f32 / h as f32).abs() < 0.001);
            }
        }
    }
}
