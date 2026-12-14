//! The preview owns an independent animated copy for the entire try-on session.
use super::{design::*, frame::*, layout, message::*};
use crate::{assets, booth::Booth, character::Character, spine_renderer};
use macroquad::prelude::*;
use rusty_spine::controller::SkeletonCombinedRenderable;
use std::{collections::BTreeSet, sync::mpsc, thread};

mod catalog;
mod rarity;
mod view;
pub(super) fn emote_color(id: &str) -> Color {
    rarity::lookup(id).color()
}
pub(crate) fn warm() {
    rarity::warm();
}
type DecodedPage = (String, Result<Image, String>);

struct PreviewTextures {
    parts: Vec<SkeletonCombinedRenderable>,
    receiver: mpsc::Receiver<DecodedPage>,
    remaining: usize,
}

impl PreviewTextures {
    fn start(mannequin: &mut Character) -> Result<Option<Self>, String> {
        let parts = mannequin.preview_renderables();
        let mut paths = BTreeSet::new();
        // The session keeps the mannequin and its atlas pages alive. Only paths
        // and CPU images cross threads, never Spine pointers or GPU resources.
        unsafe {
            spine_renderer::visit_pending(&parts, |path| {
                paths.insert(path.to_owned());
                None
            });
        }
        let remaining = paths.len();
        if remaining == 0 {
            return Ok(None);
        }
        let (sender, receiver) = mpsc::sync_channel(0);
        thread::Builder::new()
            .name("preview-textures".into())
            .spawn(move || {
                for path in paths {
                    let image = assets::decode_png(&path);
                    if sender.send((path, image)).is_err() {
                        break;
                    }
                }
            })
            .map_err(|error| format!("Cannot start Preview texture worker: {error}"))?;
        Ok(Some(Self {
            parts,
            receiver,
            remaining,
        }))
    }

    fn upload_next(&mut self) -> Result<bool, String> {
        match self.receiver.try_recv() {
            Ok((path, image)) => {
                // At most one page upload per frame. Shared pages already loaded
                // by the booth in the meantime are ignored by visit_pending.
                unsafe {
                    spine_renderer::visit_pending(&self.parts, |page| {
                        (page == path).then_some(&image)
                    });
                }
                self.remaining -= 1;
                Ok(self.remaining == 0)
            }
            Err(mpsc::TryRecvError::Empty) => Ok(false),
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("Preview texture worker stopped unexpectedly".into())
            }
        }
    }
}

pub(super) struct Style {
    source: String,
    mannequin: Character,
    textures: Option<PreviewTextures>,
    lab_phase: f32,
    tab: usize,
    last_outfit_tab: usize,
    pub search: String,
    items: Vec<usize>,
    total: usize,
    current: usize,
}
impl Style {
    pub fn new(source: &Character) -> Result<Self, String> {
        let mut mannequin = source.preview_copy()?;
        let textures = PreviewTextures::start(&mut mannequin)?;
        let (items, total, current) = catalog::filter(mannequin.wardrobe(), 0, "");
        Ok(Self {
            source: source.id.clone(),
            mannequin,
            textures,
            lab_phase: 1.,
            tab: 0,
            last_outfit_tab: 1,
            search: String::new(),
            items,
            total,
            current,
        })
    }
    pub fn lab(&self) -> f32 {
        let t = self.lab_phase;
        t * t * (3. - 2. * t)
    }
    pub fn tick(&mut self, dt: f32) -> Result<(), String> {
        let target = if self.tab == 0 { 1. } else { 0. };
        let step = dt / 0.32;
        self.lab_phase += (target - self.lab_phase).clamp(-step, step);
        if let Some(t) = &mut self.textures {
            if t.upload_next()? {
                self.textures = None;
            }
        } else {
            self.mannequin.update(dt);
        }
        Ok(())
    }
    pub fn render(&mut self, b: &mut Booth) -> Result<(), String> {
        if self.textures.is_none() {
            set_default_camera();
            b.draw_preview_entity(&mut self.mannequin, 1.)?;
        }
        Ok(())
    }
    pub fn find(&mut self, text: String) {
        self.search = text;
        (self.items, self.total, self.current) =
            catalog::filter(self.mannequin.wardrobe(), self.tab, &self.search);
    }
    fn category(&mut self, i: usize, offsets: &mut Offsets) -> Result<(), String> {
        if i >= 6 + self.mannequin.wardrobe().equipment_catalog.categories.len() {
            return Ok(());
        }
        if self.group(i) != self.group(self.tab) {
            offsets.set(List::Categories, 0);
        }
        self.tab = i;
        if i != 0 {
            self.last_outfit_tab = i;
        }
        if i >= 6 {
            self.mannequin.preview_category(i - 6);
            self.textures = PreviewTextures::start(&mut self.mannequin)?;
        } else if i > 0 {
            self.mannequin.select_wardrobe_category(i - 1);
        }
        self.find(String::new());
        offsets.set(List::Items, 0);
        offsets.set(List::Animals, 0);
        Ok(())
    }
    pub fn edit(&mut self, b: &mut Booth, msg: Msg, offsets: &mut Offsets) -> Result<(), String> {
        if self.textures.is_some() {
            return Ok(());
        }
        if let Msg::Group(i) = msg
            && self.group(i) == self.group(self.tab)
        {
            return Ok(());
        }
        let c = &mut self.mannequin;
        match msg {
            Msg::Room(lab) if lab == (self.tab == 0) => return Ok(()),
            Msg::Room(lab) => {
                return self.category(if lab { 0 } else { self.last_outfit_tab }, offsets);
            }
            Msg::Group(i) | Msg::Category(i) => return self.category(i, offsets),
            Msg::Item(i) if self.items.contains(&i) => {
                if self.tab >= 6 {
                    c.choose_equipment(self.tab - 6, i)?;
                    c.preview_category(self.tab - 6);
                } else {
                    c.choose(self.tab.checked_sub(1), i);
                }
            }
            Msg::Clear => c.clear_outfit(),
            Msg::Cycle(0) => {
                offsets.set(List::Categories, 0);
                let next = if (1..=5).contains(&self.tab) {
                    self.tab % 5 + 1
                } else {
                    1
                };
                return self.category(next, offsets);
            }
            Msg::Cycle(n) => c.cycle_outfit(n),
            Msg::Pose(n) => {
                c.cycle_animation(n);
                self.textures = PreviewTextures::start(c)?;
                return Ok(());
            }
            _ => return Ok(()),
        }
        let target = b
            .selected_mut()
            .filter(|t| t.id == self.source)
            .ok_or("预览人物已不存在")?;
        target.apply_preview(c)?;
        self.textures = PreviewTextures::start(c)?;
        self.find(self.search.clone());
        Ok(())
    }
}
