//! Keep the loading view responsive while preparing the first editor frame.
use crate::{
    assets,
    booth::Booth,
    character::{CHARACTERS, Character},
    gui::{background::Background, layout, theme, widgets::paint},
};
use macroquad::prelude::*;
use std::{collections::BTreeSet, path::PathBuf, sync::mpsc, thread};

#[derive(Clone, Copy)]
pub enum Stage {
    Fonts,
    Character,
    Scene,
    Textures,
    Failed,
}

pub struct Loading {
    pub background: Background,
    bold: Option<Font>,
    icon: Texture2D,
}

impl Loading {
    pub fn new(light: bool) -> Self {
        theme::set_theme(light);
        Self {
            background: Background::new(),
            bold: load_ttf_font_from_bytes(assets::FONT_BOLD).ok(),
            icon: Texture2D::from_file_with_format(assets::APP_ICON, Some(ImageFormat::Png)),
        }
    }

    pub async fn frame(&self, stage: Stage) {
        let (status, active) = match stage {
            Stage::Fonts => ("Loading fonts", Some(0)),
            Stage::Character => ("Preparing character", Some(1)),
            Stage::Scene => ("Opening workspace", Some(2)),
            Stage::Textures => ("Loading scene textures", Some(2)),
            Stage::Failed => ("Startup failed. See logs. Press Esc to exit.", None),
        };
        clear_background(theme::surface(Color::from_rgba(24, 24, 32, 255)));
        self.background.draw();
        layout::begin();
        let size = layout::size();
        let w = (size.x - layout::MARGIN * 2.0).clamp(1.0, 360.0);
        let h = 112.0;
        let x = ((size.x - w) * 0.5).round();
        let y = ((size.y - h) * 0.5).round();
        let pad = (w * 0.08).min(18.0);
        let inner = w - 2.0 * pad;
        let edge = Color::new(0.23, 0.235, 0.27, 1.0);
        paint::draw_swatch(x, y + 3.0, w, h, Color::new(0.0, 0.0, 0.0, 0.14));
        paint::draw_rectangle(x, y, w, h, edge);
        paint::draw_rectangle(
            x + 1.0,
            y + 1.0,
            (w - 2.0).max(0.0),
            h - 2.0,
            theme::SURFACE,
        );
        paint::draw_rectangle(
            x + 1.0,
            y + 1.0,
            (w - 2.0).max(0.0),
            46.0,
            Color::new(0.12, 0.125, 0.16, 1.0),
        );
        let icon_space = if w >= 180.0 {
            draw_texture_ex(
                &self.icon,
                x + pad,
                y + 10.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(28.0, 28.0)),
                    ..Default::default()
                },
            );
            38.0
        } else {
            0.0
        };
        self.text(
            "KanadeSA Rust",
            x + pad + icon_space,
            y + 30.0,
            inner - icon_space,
            18,
        );
        self.text(status, x + pad, y + 73.0, inner, 14);
        if let Some(active) = active {
            let gap = (inner * 0.02).min(4.0);
            let segment = (inner - 2.0 * gap) / 3.0;
            let accent = theme::icon_color(Color::new(0.925, 0.604, 0.361, 1.0));
            for i in 0..3 {
                let left = x + pad + i as f32 * (segment + gap);
                let bar_y = y + 90.0;
                paint::draw_rectangle(left, bar_y, segment, 3.0, edge);
                if i < active {
                    paint::draw_swatch(left, bar_y, segment, 3.0, accent);
                } else if i == active {
                    let span = segment * 0.38;
                    let phase = ((get_time() * 3.2).cos() as f32 + 1.0) * 0.5;
                    paint::draw_swatch(left + phase * (segment - span), bar_y, span, 3.0, accent);
                }
            }
        }
        set_default_camera();
        next_frame().await;
    }

    fn text(&self, text: &str, x: f32, y: f32, width: f32, size: u16) {
        let font = self.bold.as_ref();
        let measured = measure_text(text, font, size, 1.0).width;
        paint::draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font,
                font_size: size,
                font_scale: (width / measured.max(1.0)).clamp(0.0, 1.0),
                color: WHITE,
                ..Default::default()
            },
        );
    }

    async fn receive<T>(&self, receiver: &mpsc::Receiver<T>, stage: Stage) -> Result<T, String> {
        loop {
            match receiver.try_recv() {
                Ok(value) => return Ok(value),
                Err(mpsc::TryRecvError::Empty) => self.frame(stage).await,
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err("Startup worker stopped unexpectedly".into());
                }
            }
        }
    }

    pub async fn load(&self) -> Result<(Booth, [Font; 4]), String> {
        let (tx, rx) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("startup-character".into())
            .spawn(move || {
                let _ = tx.send(Character::load(&CHARACTERS[0]));
            })
            .map_err(|e| e.to_string())?;
        let (font_tx, font_rx) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("startup-fonts".into())
            .spawn(move || {
                for path in [
                    assets::FONT_REGULAR,
                    assets::FONT_MULTILINGUAL,
                    assets::FONT_MULTILINGUAL_BOLD,
                ] {
                    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"));
                    if font_tx.send((path, bytes)).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let mut fonts = Vec::with_capacity(3);
        for _ in 0..3 {
            let (path, bytes) = self.receive(&font_rx, Stage::Fonts).await?;
            fonts.push(load_ttf_font_from_bytes(&bytes?).map_err(|e| format!("{path}: {e}"))?);
            self.frame(Stage::Fonts).await;
        }
        let character = self.receive(&rx, Stage::Character).await??;
        tracing::info!(
            "Loaded {}; skin: {}; animation: {}",
            character.name(),
            character.skin_name(),
            character.animation_name()
        );
        self.frame(Stage::Scene).await;
        let booth = Booth::new(character)?;
        crate::gui::audio::init().await;
        let [regular, multilingual, multilingual_bold] =
            fonts.try_into().ok().expect("three startup fonts");
        let bold = self
            .bold
            .clone()
            .ok_or("Cannot load embedded Rubik Bold font")?;
        Ok((booth, [regular, bold, multilingual, multilingual_bold]))
    }

    pub async fn prepare_scene(&self, booth: &mut Booth) {
        booth.update(0.0);
        let count = booth.active_count();
        let pets = booth.render_options.pets;
        let parts: Vec<_> = booth
            .characters
            .iter_mut()
            .take(count)
            .flat_map(|c| c.startup_renderables(pets))
            .collect();
        let sprites: BTreeSet<_> = booth
            .sprite_paths(false)
            .into_iter()
            .map(|path| (false, path))
            .collect();
        let mut spine = BTreeSet::new();
        // The booth keeps the controllers and their atlas pages alive until preloading finishes.
        unsafe {
            crate::spine_renderer::visit_pending(&parts, |path| {
                spine.insert((true, path.to_owned()));
                None
            });
        }
        let total = sprites.len() + spine.len();
        let (tx, rx) = mpsc::sync_channel(0);
        if let Err(error) = thread::Builder::new()
            .name("startup-textures".into())
            .spawn(move || {
                for (spine, path) in sprites.into_iter().chain(spine) {
                    let file = if spine {
                        PathBuf::from(&path)
                    } else {
                        assets::path(&path)
                    };
                    if tx.send((spine, path, assets::decode_png(file))).is_err() {
                        break;
                    }
                }
            })
        {
            tracing::warn!("Cannot start texture worker: {error}");
            return;
        }
        for _ in 0..total {
            let (spine, path, image) = match self.receive(&rx, Stage::Textures).await {
                Ok(item) => item,
                Err(error) => {
                    tracing::warn!("{error}");
                    break;
                }
            };
            if spine {
                unsafe {
                    crate::spine_renderer::visit_pending(&parts, |page| {
                        (page == path).then_some(&image)
                    });
                }
            } else if let Err(error) = image.and_then(|image| booth.upload_sprite(path, &image)) {
                tracing::warn!("Cannot preload scene sprite: {error}");
            }
            self.frame(Stage::Textures).await;
        }
    }
}
