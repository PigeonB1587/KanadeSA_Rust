mod animation;
mod assets;
mod booth;
mod character;
mod equipment;
mod gui;
mod logging;
mod model;
mod persistence;
mod preferences;
mod project;
mod psd;
mod recorder;
mod spine_renderer;
mod sprite_material;
mod verification;
mod version;
mod wardrobe;

use character::{CHARACTERS, Character};
use gui::{drag_scroll, layout as gui_scale};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "KanadeSA_Rust".to_owned(),
        window_width: 1280,
        window_height: 720,
        icon: assets::window_icon(),
        high_dpi: true,
        platform: miniquad::conf::Platform {
            swap_interval: Some(if preferences::Preferences::load().vsync {
                1
            } else {
                0
            }),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    simulate_mouse_with_touch(true);
    // Keep the guard alive so queued file logs are flushed on normal exit.
    let _log_guard = logging::init();
    tracing::info!("Starting KanadeSA_Rust");
    tracing::info!(
        "Requested VSync: {} (driver/compositor may override)",
        preferences::Preferences::load().vsync
    );
    gui::audio::init().await;
    let font_regular = load_ttf_font(assets::FONT_REGULAR)
        .await
        .expect("failed to load Rubik Regular font");
    let font_bold = load_ttf_font(assets::FONT_BOLD)
        .await
        .expect("failed to load Rubik Bold font");

    let character = Character::load(&CHARACTERS[0]).unwrap_or_else(|err| {
        panic!("failed to load character: {err}");
    });
    let multilingual = load_ttf_font(assets::FONT_MULTILINGUAL)
        .await
        .expect("Failed to load multilingual font");
    let multilingual_bold = load_ttf_font(assets::FONT_MULTILINGUAL_BOLD)
        .await
        .expect("Failed to load multilingual bold font");
    tracing::info!(
        "Loaded {}; skin: {}; animation: {}",
        character.name(),
        character.skin_name(),
        character.animation_name()
    );
    let mut booth = booth::Booth::new(character).expect("Cannot create booth");
    if let Some(directory) = std::env::args().skip_while(|arg| arg != "--verify-psd").nth(1) {
        verification::psd(&mut booth, std::path::Path::new(&directory))
            .expect("PSD verification failed");
        return;
    }
    if let Some(directory) = std::env::args()
        .skip_while(|arg| arg != "--verify-recorder")
        .nth(1)
    {
        verification::recorder(
            &mut booth,
            std::path::Path::new(&directory),
            &font_regular,
            &font_bold,
        )
        .await
        .expect("Recorder verification failed");
        return;
    }
    if let Some(directory) = std::env::args()
        .skip_while(|arg| arg != "--verify-booth")
        .nth(1)
    {
        match verification::run(
            &mut booth,
            std::path::Path::new(&directory),
            &font_regular,
            &font_bold,
        )
        .await
        {
            Ok(()) => tracing::info!("Booth rendering verification passed: {directory}"),
            Err(error) => panic!("Booth rendering verification failed: {error}"),
        }
        return;
    }
    gui::app::run(
        booth,
        [&font_regular, &font_bold, &multilingual, &multilingual_bold],
    )
    .await;
}
