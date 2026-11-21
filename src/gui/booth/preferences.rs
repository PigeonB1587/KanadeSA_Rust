//! Preferences.

use super::*;

impl BoothUi {
    pub fn apply_preferences(
        &mut self,
        booth: &mut Booth,
        preferences: &crate::preferences::Preferences,
    ) {
        self.inspector = preferences.inspector_visible;
        self.tab = preferences.inspector_tab.min(2);
        self.photo_size = [1280, 1920, 2560]
            .iter()
            .position(|value| *value == preferences.photo_longest)
            .unwrap_or(1);
        self.gif_size = [480, 720, 1080]
            .iter()
            .position(|value| *value == preferences.gif_longest)
            .unwrap_or(1);
        self.gif_fps = [10, 20, 25, 50]
            .iter()
            .position(|value| *value == preferences.gif_fps)
            .unwrap_or(1);
        self.gif_quality = [64, 128, 256]
            .iter()
            .position(|value| *value == preferences.gif_colors)
            .unwrap_or(1);
        booth.render_options.shadows = preferences.show_shadows;
        booth.render_options.pets = preferences.show_pets;
        booth.render_options.gems = preferences.show_gems;
        if booth.characters[0]
            .wardrobe()
            .available_languages
            .contains(&preferences.language)
        {
            booth.set_language(preferences.language.clone());
        }
    }

    pub fn capture_preferences(
        &self,
        booth: &Booth,
        preferences: &mut crate::preferences::Preferences,
    ) {
        preferences.inspector_visible = self.inspector;
        preferences.inspector_tab = self.tab;
        preferences.photo_longest = [1280, 1920, 2560][self.photo_size];
        preferences.gif_longest = [480, 720, 1080][self.gif_size];
        preferences.gif_fps = [10, 20, 25, 50][self.gif_fps];
        preferences.gif_colors = [64, 128, 256][self.gif_quality];
        preferences.show_shadows = booth.render_options.shadows;
        preferences.show_pets = booth.render_options.pets;
        preferences.show_gems = booth.render_options.gems;
        preferences.language.clone_from(&booth.language);
        preferences.last_project = booth.project.as_ref().map(|p| p.id.clone());
    }
}
