//! Preview owns an independent animated copy until the overlay finishes fading.
use super::{booth::BoothUi, layout, notifications, widgets};
use crate::{assets, booth::Booth, character::Character, spine_renderer};
use macroquad::prelude::*;
use rusty_spine::controller::SkeletonCombinedRenderable;
use std::{collections::BTreeSet, sync::mpsc, thread};

mod catalog;
mod rarity;
mod view;
pub(crate) use view::info::Info;

enum Intent {
    Pose(isize),
    ClearOutfit,
    PreviewCategory(usize),
    Select { tab: usize, index: usize },
}

struct Session {
    source: String,
    mannequin: Character,
    grid: view::CoordinateGrid,
    textures: Option<PreviewTextures>,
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

#[derive(Default)]
pub struct Style {
    session: Option<Session>,
    transition: widgets::Transition,
    opacity: f32,
    controls: Controls,
    info: Info,
}

impl Style {
    pub(super) fn update(
        &mut self,
        booth: &Booth,
        ui: &mut BoothUi,
        settings_blocked: bool,
    ) -> bool {
        if settings_blocked {
            self.controls.browser.release_search();
        }
        self.opacity = self.transition.update(ui.preview);
        let Some(source) = booth.selected().filter(|_| self.transition.visible()) else {
            self.session = None;
            ui.preview = false;
            return false;
        };
        if self.session.as_ref().is_none_or(|s| s.source != source.id) {
            let result = source.preview_copy().and_then(|mut mannequin| {
                let textures = PreviewTextures::start(&mut mannequin)?;
                Ok((mannequin, textures))
            });
            let (mannequin, textures) = match result {
                Ok(preview) => preview,
                Err(error) => {
                    notifications::error(error);
                    self.session = None;
                    ui.preview = false;
                    self.transition = Default::default();
                    return false;
                }
            };
            self.session = Some(Session {
                source: source.id.clone(),
                mannequin,
                grid: Default::default(),
                textures,
            });
            self.controls.browser.begin_preview();
            self.info = Default::default();
        }
        true
    }

    pub(super) fn draw(
        &mut self,
        booth: &mut Booth,
        ui: &mut BoothUi,
        font: &Font,
        bold: &Font,
        blocked: bool,
    ) {
        let Some(session) = &mut self.session else {
            return;
        };
        let size = layout::size();
        let _opacity = self.transition.scope();
        widgets::paint::draw_rectangle(0.0, 0.0, size.x, size.y, widgets::PREVIEW_BACKDROP);
        let _slide = self.transition.slide();
        session.grid.draw(ui.preview, self.opacity, font);
        if let Some(textures) = &mut session.textures {
            let (region, _) = layout::regions(size);
            let label = "Loading Preview...";
            let text = measure_text(label, Some(bold), 14, 1.0);
            widgets::paint::draw_text_ex(
                label,
                region.center().x - text.width * 0.5,
                region.center().y,
                TextParams {
                    font: Some(bold),
                    font_size: 14,
                    color: WHITE,
                    ..Default::default()
                },
            );
            ui.preview_close(bold, blocked || !ui.preview);
            if ui.preview {
                match textures.upload_next() {
                    Ok(true) => session.textures = None,
                    Ok(false) => {}
                    Err(error) => {
                        notifications::error(error);
                        ui.preview = false;
                    }
                }
            }
            return;
        }
        let character = &mut session.mannequin;
        character.set_language(&booth.language);
        character.update(get_frame_time());
        set_default_camera();
        if let Err(error) = booth.draw_preview_entity(character, self.opacity) {
            notifications::error(error);
        }
        layout::begin();
        let blocked = blocked || !ui.preview || self.opacity < 0.999;
        self.controls
            .draw(character, font, bold, blocked || self.info.blocks_pointer());
        let blocked = blocked || self.controls.browser.captures_keyboard();
        ui.preview_close(bold, blocked || self.info.blocks_pointer());
        self.info.draw(character, font, bold, blocked);
        if ui.preview && !blocked && !self.info.blocks_pointer() {
            shortcuts(character);
        }
        if let Some(target) = booth.selected_mut().filter(|c| c.id == session.source)
            && let Err(error) = target.apply_preview(character)
        {
            notifications::error(error);
        }
    }
}

#[derive(Default)]
pub struct Controls {
    browser: view::Browser,
}

impl Controls {
    pub fn draw(&mut self, character: &mut Character, font: &Font, bold: &Font, blocked: bool) {
        view::draw(character, font, bold);
        if let Some(intent) = self.browser.draw(character, font, bold, blocked) {
            match intent {
                Intent::Pose(step) => character.cycle_animation(step),
                Intent::ClearOutfit => character.clear_outfit(),
                Intent::PreviewCategory(index) => character.preview_category(index),
                Intent::Select { tab, index } if tab >= 6 => {
                    if let Err(error) = character.choose_equipment(tab - 6, index) {
                        notifications::error(format!("Cannot equip: {error}"));
                    }
                    character.preview_category(tab - 6);
                }
                Intent::Select { tab, index } => character.choose(tab.checked_sub(1), index),
            }
        }
    }
}

fn shortcuts(character: &mut Character) {
    if is_key_pressed(KeyCode::Left) {
        character.cycle_animation(-1);
    }
    if is_key_pressed(KeyCode::Right) {
        character.cycle_animation(1);
    }
    if is_key_pressed(KeyCode::Tab) {
        character.select_wardrobe_category();
    }
    if is_key_pressed(KeyCode::Q) {
        character.cycle_outfit(-1);
    }
    if is_key_pressed(KeyCode::E) {
        character.cycle_outfit(1);
    }
    if is_key_pressed(KeyCode::Backspace) {
        character.clear_outfit();
    }
}
