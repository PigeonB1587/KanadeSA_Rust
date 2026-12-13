//! Preview owns an independent animated copy until the overlay finishes fading.
use super::{booth::BoothUi, layout, notifications, widgets};
use crate::{booth::Booth, character::Character, model::Action};
use macroquad::prelude::*;

mod catalog;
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
            let mut mannequin = match source.preview_copy() {
                Ok(copy) => copy,
                Err(error) => {
                    notifications::error(error);
                    self.session = None;
                    ui.preview = false;
                    self.transition = Default::default();
                    return false;
                }
            };
            mannequin.set_action(Action::Idle);
            self.session = Some(Session {
                source: source.id.clone(),
                mannequin,
                grid: Default::default(),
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
        let character = &mut session.mannequin;
        character.set_language(&booth.language);
        character.update(get_frame_time());
        let size = layout::size();
        let _opacity = self.transition.scope();
        widgets::paint::draw_rectangle(0.0, 0.0, size.x, size.y, widgets::PREVIEW_BACKDROP);
        let _slide = self.transition.slide();
        session.grid.draw(ui.preview, self.opacity, font);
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
