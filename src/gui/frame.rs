//! Owned display list. Building it requires no GPU, clock, filesystem or input state.
use super::{design::*, layout, message::*};
use macroquad::prelude::*;

pub(super) const MOVE_ICON: &str = "assets/ui/studio/BoothMoveIcon.png";

#[derive(Clone)]
pub(super) enum Paint {
    Shape(Shape, Color),
    Text(String, u16, Color),
    Image(String, Color, f32),
    Solid(Color),
}
pub(super) struct Hit {
    pub rect: Rect,
    pub msg: Msg,
    pub slider: Option<f32>,
    sector: Option<(Vec2, usize)>,
}
impl Hit {
    pub fn contains(&self, p: Vec2) -> bool {
        let Some((center, index)) = self.sector else {
            return self.rect.contains(p);
        };
        let v = p - center;
        let sector = (v.x.atan2(-v.y) / std::f32::consts::FRAC_PI_4)
            .round()
            .rem_euclid(8.) as usize;
        (96.0..=218.0).contains(&v.length()) && sector == index
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Tone {
    #[default]
    Plain,
    Selected,
    Primary,
    Accent,
    Disabled,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum List {
    Projects,
    Backgrounds,
    Actors,
    Gear,
    Categories,
    Items,
}
#[derive(Clone, Copy)]
pub(super) struct Scroll {
    pub id: List,
    pub area: Rect,
    pub max: usize,
    pub step: usize,
    pub page: usize,
}
#[derive(Default)]
pub(super) struct Offsets([usize; 6]);
impl Offsets {
    pub fn get(&self, id: List) -> usize {
        self.0[id as usize]
    }
    pub fn set(&mut self, id: List, value: usize) {
        self.0[id as usize] = value;
    }
}
pub(super) struct Frame {
    pub size: Vec2,
    pub palette: Palette,
    pub paint: Vec<(Rect, Paint)>,
    pub move_marker: Option<Rect>,
    pub hits: Vec<Hit>,
    pub panels: Vec<Rect>,
    pub scroll: Vec<Scroll>,
    pub modal: bool,
    pub overlay: usize,
}
impl Frame {
    pub fn new(size: Vec2, light: bool) -> Self {
        Self {
            size,
            palette: Palette::new(light),
            paint: vec![],
            move_marker: None,
            hits: vec![],
            panels: vec![],
            scroll: vec![],
            modal: false,
            overlay: 0,
        }
    }
    pub fn shape(&mut self, r: Rect, s: Shape, c: Color) {
        self.paint.push((r, Paint::Shape(s, c)));
    }
    pub fn panel(&mut self, r: Rect, s: Shape) {
        self.panels.push(r);
        let mut color = self.palette.panel;
        if s == Shape::Booth && self.palette.text == WHITE {
            color = Color { a: 0.91, ..INK };
        }
        self.shape(r, s, color);
    }
    pub fn dialog(&mut self, w: f32, h: f32) -> Rect {
        self.overlay = self.paint.len();
        self.modal = true;
        self.hits.clear();
        self.scroll.clear();
        self.panels.clear();
        self.paint.push((
            Rect::new(0., 0., self.size.x, self.size.y),
            Paint::Solid(DIM),
        ));
        let r = layout::center(self.size, w, h);
        self.panel(r, Shape::Panel);
        r
    }
    pub fn label(&mut self, r: Rect, t: impl Into<String>, size: u16, c: Color) {
        self.paint.push((r, Paint::Text(t.into(), size, c)));
    }
    pub fn title(&mut self, r: Rect, t: impl Into<String>) {
        self.label(r, t, TITLE, self.palette.text);
    }
    pub fn image(&mut self, r: Rect, key: impl Into<String>) {
        self.art(r, key, WHITE, 0.);
    }
    pub fn art(&mut self, r: Rect, key: impl Into<String>, c: Color, rot: f32) {
        self.paint.push((r, Paint::Image(key.into(), c, rot)));
    }
    pub fn hit(&mut self, r: Rect, msg: Msg) {
        self.hits.push(Hit {
            rect: r,
            msg,
            slider: None,
            sector: None,
        });
    }
    pub fn wedge(&mut self, rect: Rect, center: Vec2, index: usize) {
        self.hits.push(Hit {
            rect,
            msg: Msg::Gear(index),
            slider: None,
            sector: Some((center, index % 8)),
        });
    }
    pub fn button(&mut self, r: Rect, text: impl Into<String>, msg: Msg, tone: Tone) {
        let (fill, ink) = match tone {
            Tone::Plain => (self.palette.control, self.palette.text),
            Tone::Disabled => (self.palette.control, self.palette.muted),
            Tone::Selected => (SELECTION, WHITE),
            Tone::Primary => (MINT, WHITE),
            Tone::Accent => (FLAME, WHITE),
        };
        self.shape(r, Shape::Button, fill);
        self.label(r, text, SMALL, ink);
        if tone != Tone::Disabled {
            self.hit(r, msg);
        }
    }
    pub fn slider(&mut self, r: Rect, name: &str, field: Field, value: f32, min: f32, max: f32) {
        let t = ((value - min) / (max - min)).clamp(0., 1.);
        self.label(
            Rect { h: r.h - 10., ..r },
            format!("{name}   {value:.2}"),
            SMALL,
            self.palette.text,
        );
        let track = Rect::new(r.x, r.bottom() - GAP, r.w, GAP);
        self.shape(track, Shape::Button, self.palette.control);
        self.shape(
            Rect {
                w: t * r.w,
                ..track
            },
            Shape::Button,
            MINT,
        );
        self.shape(
            Rect::new(r.x + t * r.w - 6., track.y - 2., 12., 12.),
            Shape::Button,
            self.palette.text,
        );
        self.hits.push(Hit {
            rect: r,
            msg: Msg::Adjust(field),
            slider: Some(t),
            sector: None,
        });
    }
    pub fn list(
        &mut self,
        id: List,
        area: Rect,
        count: usize,
        visible: usize,
        step: usize,
        offsets: &Offsets,
    ) -> usize {
        let max = count.saturating_sub(visible).div_ceil(step) * step;
        let start = offsets.get(id).min(max);
        if max > 0 {
            self.scroll.push(Scroll {
                id,
                area,
                max,
                step,
                page: visible.div_ceil(step).max(1),
            });
            let track = Rect::new(area.right() - 5., area.y, 5., area.h);
            self.shape(track, Shape::Button, DIM);
            let h = (area.h * visible as f32 / count as f32).max(24.);
            self.shape(
                Rect {
                    y: area.y + (area.h - h) * start as f32 / max as f32,
                    h,
                    ..track
                },
                Shape::Button,
                self.palette.text,
            );
        }
        start
    }
}
pub(super) fn selected(on: bool) -> Tone {
    if on { Tone::Selected } else { Tone::Plain }
}
pub(super) fn enabled(on: bool) -> Tone {
    if on { Tone::Primary } else { Tone::Disabled }
}
pub(super) fn row(r: Rect, y: f32) -> Rect {
    Rect::new(r.x + PAD, r.y + y, r.w - 2. * PAD, ROW)
}
