use super::*;
use std::path::Path;

async fn finish_job(app: &mut App, b: &mut Booth) -> Result<(), String> {
    let start = Instant::now();
    while app.job.busy() {
        if start.elapsed().as_secs() > 60 {
            return Err("Project operation timed out".into());
        }
        app.tick(b)?;
        next_frame().await;
    }
    Ok(())
}
/// Run only in a clean scratch working directory with an assets link.
pub(crate) async fn verify_projects(b: &mut Booth) -> Result<(), String> {
    if Path::new(crate::project::ROOT)
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Err("Use a clean verification directory".into());
    }
    let mut app = App::new(b, Preferences::default());
    app.refresh()?;
    finish_job(&mut app, b).await?;
    app.submit(b, Prompt::Create, "测试工程".to_owned())?;
    finish_job(&mut app, b).await?;
    let original = b.project_directory()?;
    if b.background != 0 || app.studio.mode != Mode::Actors {
        return Err("Unexpected new project defaults".into());
    }
    app.update(b, Msg::Scene(1), 0.)?;
    app.update(b, Msg::Mode(Mode::Capture), 0.)?;
    app.update(b, Msg::Add, 0.)?;
    app.studio.ratio = 7;
    app.submit(b, Prompt::Rename, "竖屏合影".to_owned())?;
    finish_job(&mut app, b).await?;
    let path = "exports/check.kanade-project.json";
    app.submit(b, Prompt::Export, path.into())?;
    finish_job(&mut app, b).await?;
    app.update(b, Msg::Delete, 0.)?;
    app.update(b, Msg::Discard, 0.)?;
    finish_job(&mut app, b).await?;
    if !matches!(app.screen, Screen::Hub) {
        return Err("Expected hub after discard".into());
    }
    app.update(b, Msg::Open, 0.)?;
    finish_job(&mut app, b).await?;
    if b.active_count() != 2
        || b.project_directory()? != original
        || app.studio.ratio != 7
        || b.background != 1
        || app.studio.mode != Mode::Capture
    {
        return Err("Reopened project mismatch".into());
    }
    app.update(b, Msg::SaveLeave, 0.)?;
    finish_job(&mut app, b).await?;
    app.submit(b, Prompt::Import, path.into())?;
    finish_job(&mut app, b).await?;
    if b.active_count() != 2
        || b.project_directory()? == original
        || app.studio.ratio != 7
        || b.background != 1
    {
        return Err("Import mismatch".into());
    }
    app.update(b, Msg::Photo, 0.)?;
    finish_job(&mut app, b).await?;
    tracing::info!(
        "Project creation, rename, export, discard, reopen, save, import and photo passed"
    );
    Ok(())
}

fn fonts(font: &Font, bold: &Font) -> Result<[Font; 4], String> {
    let load = |p: &str| {
        load_ttf_font_from_bytes(&std::fs::read(p).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    };
    Ok([
        font.clone(),
        bold.clone(),
        load(crate::assets::FONT_MULTILINGUAL)?,
        load(crate::assets::FONT_MULTILINGUAL_BOLD)?,
    ])
}
pub(crate) async fn studio_shot(b: &mut Booth, font: &Font, bold: &Font) -> Result<(), String> {
    let fonts = fonts(font, bold)?;
    let mut ui = Loading::new()?;
    let mut app = App::new(b, Preferences::default());
    app.screen = Screen::Studio;
    for _ in 0..8 {
        next_frame().await;
        let f = app.frame(b, layout::size(), None);
        app.render(b, &mut ui, &f, fonts.each_ref())?;
    }
    Ok(())
}
pub(crate) async fn verify(
    b: &mut Booth,
    directory: &Path,
    font: &Font,
    bold: &Font,
) -> Result<(), String> {
    let fonts = fonts(font, bold)?;
    let mut ui = Loading::new()?;
    let mut app = App::new(b, Preferences::default());
    app.hub.load(crate::project::list()?, None);
    for (width, height) in [(1280, 720), (1366, 768), (1500, 720)] {
        request_new_screen_size(width as f32, height as f32);
        for _ in 0..4 {
            next_frame().await;
        }
        tracing::info!(
            "Requested {width}x{height}, actual {}x{}, DPI {}",
            screen_width(),
            screen_height(),
            screen_dpi_scale()
        );
        for (name, modal) in [
            ("hub", Modal::Closed),
            ("hub-scroll", Modal::Closed),
            ("booth", Modal::Closed),
            ("backgrounds", Modal::Closed),
            ("portrait", Modal::Closed),
            ("settings", Modal::Settings(Page::General)),
            ("settings-scroll", Modal::Settings(Page::General)),
            ("settings-display", Modal::Settings(Page::Display)),
            ("settings-studio", Modal::Settings(Page::Studio)),
            ("settings-output", Modal::Settings(Page::Output)),
            ("picker-weapons", Modal::Equipment),
            ("picker-emotes", Modal::Emote),
            ("preview-umbrella", Modal::Closed),
            ("preview-gem", Modal::Closed),
            ("preview-hats", Modal::Closed),
            ("preview-other", Modal::Closed),
            ("preview-summary", Modal::Outfit),
        ] {
            app.modal = modal;
            app.offsets.set(
                List::Settings,
                if name == "settings-scroll" { 113 } else { 0 },
            );
            app.screen = Screen::Studio;
            app.studio.mode = match name {
                "portrait" => Mode::Capture,
                "backgrounds" => Mode::Background,
                _ => Mode::Actors,
            };
            app.studio.ratio = if name == "portrait" { 7 } else { 0 };
            app.studio.format = Format::Gif;
            if name.starts_with("hub") {
                app.screen = Screen::Hub;
                let scroll = name == "hub-scroll";
                app.offsets
                    .set(List::Projects, if scroll { 132 } else { 0 });
                if let Library::Ready(items) = &app.hub.library {
                    app.hub.index = if scroll { 3.min(items.len() - 1) } else { 0 };
                }
            }
            if name.starts_with("preview") {
                b.selected = Some(if name.ends_with("gem") { 2 } else { 1 });
                b.draw_preview()?;
                app.update(b, Msg::Dress, 0.)?;
            }
            for step in 0..if name == "preview-hats" { 76 } else { 36 } {
                next_frame().await;
                if name == "preview-other" && step == 8 {
                    let frame = app.frame(b, layout::size(), None);
                    let other = frame
                        .hits
                        .iter()
                        .rev()
                        .find(|h| matches!(h.msg, Msg::Group(_)))
                        .ok_or("Missing wardrobe group")?
                        .msg;
                    app.update(b, other, 0.)?;
                }
                if name == "preview-other" && step == 3 {
                    app.update(b, Msg::Room(false), 0.)?;
                }
                if let Screen::Wardrobe(s) = &mut app.screen {
                    s.tick(0.04)?;
                    if step == 8 && name == "preview-hats" {
                        s.edit(b, Msg::Category(4), &mut app.offsets)?;
                        app.offsets.set(List::Items, 43);
                    }
                    if name == "preview-hats" && matches!(step, 36 | 56) {
                        s.edit(b, Msg::Room(step == 36), &mut app.offsets)?;
                        if step == 56 {
                            app.offsets.set(List::Items, 43);
                        }
                    }
                }
                let mut f = app.frame(b, layout::size(), None);
                app.motion.navigate(&mut f, &app.studio, &app.screen, 0.04);
                app.motion.update(&mut f, 0.04);
                if name == "preview-hats" && step == 34 {
                    let pos = f
                        .hits
                        .iter()
                        .find(|h| matches!(h.msg, Msg::Item(_)) && h.rect.h > 70.)
                        .ok_or("Missing hat tile")?
                        .rect
                        .center();
                    feedback::pointer(&mut f, &app.screen, pos);
                }
                app.render(b, &mut ui, &f, fonts.each_ref())?;
                if name == "preview-hats" && matches!(step, 10 | 34 | 38) {
                    let shot = match step {
                        10 => "slide",
                        38 => "reverse",
                        _ => "hover",
                    };
                    crate::verification::screen(directory, &format!("{shot}-{width}x{height}"))?;
                }
            }
            crate::verification::screen(directory, &format!("{name}-{width}x{height}"))?;
        }
    }
    Ok(())
}
