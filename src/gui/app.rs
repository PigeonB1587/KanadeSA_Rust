//! Frame coordinator for the booth and its Preview overlay.
use super::{
    booth::BoothUi, layout, notifications, settings::Settings, style::Style, widgets::paint,
};
use crate::{booth::Booth, preferences::Preferences};
use macroquad::prelude::*;

pub async fn run(
    mut booth: Booth,
    [font_regular, font_bold, multilingual, multilingual_bold]: [&Font; 4],
    loading: crate::startup::Loading,
) {
    let mut booth_ui = BoothUi::default();
    booth_ui.set_project_font(multilingual.clone());
    let mut editor_preferences = Preferences::load();
    booth_ui.apply_preferences(&mut booth, &editor_preferences);
    if let Some(id) = &editor_preferences.last_project {
        if let Err(error) = booth.open_project(id) {
            notifications::error(format!("Cannot restore last project: {error}"));
        }
    }
    booth_ui.select_project_ratio(&booth);
    if booth.project.is_none() {
        booth_ui.open_projects();
    } else {
        booth_ui.capture_preferences(&booth, &mut editor_preferences);
    }
    // Also migrates the old theme/VSync file and removes scene-only preferences.
    if let Err(error) = editor_preferences.save() {
        notifications::error(format!("Cannot save editor settings: {error}"));
    }

    let mut fps_started = std::time::Instant::now();
    let mut style = Style::default();
    loading.prepare_scene(&mut booth).await;
    let background = loading.background;
    let mut settings = Settings::default();
    let mut fps_frames = 0u32;

    loop {
        paint::update_theme(settings.light());
        clear_background(Color::from_rgba(24, 24, 32, 255));
        background.draw();

        booth_ui.tick_recorder();
        booth.update(get_frame_time());
        let (canvas_width, canvas_height) = booth_ui.output_size(1280);
        if let Err(error) = booth.render(canvas_width, canvas_height, false) {
            notifications::error(error);
        }

        layout::begin();
        booth_ui.draw_canvas(&booth);
        let cjk = matches!(
            booth.language.as_str(),
            "schinese" | "tchinese" | "japanese" | "koreana"
        );
        let regular = if cjk { multilingual } else { font_regular };
        let bold = if cjk { multilingual_bold } else { font_bold };
        settings.booth_mode = true;
        let settings_blocked = !booth_ui.preview && settings.blocks_input();
        let preview_visible = style.update(&booth, &mut booth_ui, settings_blocked);
        booth_ui.draw(
            &mut booth,
            regular,
            bold,
            preview_visible || settings_blocked,
        );
        let index = booth.selected.unwrap_or(0);
        settings.draw(
            &mut booth.characters[index],
            multilingual,
            font_bold,
            preview_visible || booth_ui.blocks_input(),
        );
        if preview_visible {
            style.draw(&mut booth, &mut booth_ui, regular, bold, settings_blocked);
        } else if !booth_ui.preview
            && !settings_blocked
            && !settings.blocks_input()
            && !booth_ui.blocks_input()
            && is_key_pressed(KeyCode::F12)
        {
            booth_ui.take_photo(&mut booth);
        }
        let language = booth.characters[index].wardrobe().language.clone();
        if language != booth.language {
            booth.set_language(language);
        }
        set_default_camera();
        remember_preferences(&mut editor_preferences, &settings, &booth_ui, &booth);
        // Fixed-color notifications are screen-space chrome, never captured in
        // photos/GIFs and never dimmed/recolored by Preview or modal transitions.
        layout::begin();
        notifications::draw(multilingual);
        set_default_camera();
        next_frame().await;

        fps_frames += 1;
        let elapsed = fps_started.elapsed().as_secs_f64();
        if elapsed >= 1.0 {
            tracing::info!(target: "kanade_sa::performance", "FPS {:.1} | frame {:.2} ms",
                f64::from(fps_frames) / elapsed, elapsed * 1000.0 / f64::from(fps_frames));
            fps_started = std::time::Instant::now();
            fps_frames = 0;
        }
    }
}

fn remember_preferences(
    editor_preferences: &mut Preferences,
    settings: &Settings,
    booth_ui: &BoothUi,
    booth: &Booth,
) {
    // Observe only durable editor choices, not animation, scene data, popup
    // transitions or scroll positions. Save in the same frame as each edit;
    // saving a project never participates in this path.
    let mut updated_preferences = editor_preferences.clone();
    settings.capture_preferences(&mut updated_preferences);
    booth_ui.capture_preferences(booth, &mut updated_preferences);
    if updated_preferences != *editor_preferences {
        *editor_preferences = updated_preferences;
        if let Err(error) = editor_preferences.save() {
            notifications::error(format!("Cannot save editor settings: {error}"));
        }
    }
}
