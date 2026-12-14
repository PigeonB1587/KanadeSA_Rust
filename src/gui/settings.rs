//! The studio and settings edit the same validated Preferences, including output defaults.
use super::{design::*, frame::*, message::*};
use crate::preferences::Preferences;
use macroquad::prelude::*;

const LANGUAGES: [(&str, &str); 12] = [
    ("english", "English"),
    ("schinese", "简体中文"),
    ("tchinese", "繁體中文"),
    ("japanese", "日本語"),
    ("koreana", "한국어"),
    ("russian", "Русский"),
    ("german", "Deutsch"),
    ("italian", "Italiano"),
    ("french", "Français"),
    ("spanish", "Español"),
    ("latam", "Español (Latinoamérica)"),
    ("brazilian", "Português (Brasil)"),
];
pub(super) const OUTPUT: [Setting; 4] =
    [Setting::Photo, Setting::Gif, Setting::Fps, Setting::Colors];
pub(super) const VISIBLE: [Setting; 3] = [Setting::Shadows, Setting::Pets, Setting::Gems];
pub(super) fn switch(on: bool) -> &'static str {
    if on { "开启" } else { "关闭" }
}
fn next(value: &mut u32, values: &[u32]) {
    *value = values
        .iter()
        .position(|v| v == value)
        .map_or(values[0], |i| values[(i + 1) % values.len()]);
}
pub(super) fn change(p: &mut Preferences, key: Setting, languages: &[String]) {
    match key {
        Setting::Language(i) => {
            if let Some(v) = languages.get(i) {
                p.language.clone_from(v)
            }
        }
        Setting::Day => p.light = !p.light,
        Setting::Vsync => p.vsync = !p.vsync,
        Setting::Shadows => p.show_shadows = !p.show_shadows,
        Setting::Pets => p.show_pets = !p.show_pets,
        Setting::Gems => p.show_gems = !p.show_gems,
        Setting::Photo => next(&mut p.photo_longest, &[1280, 1920, 2560]),
        Setting::Gif => next(&mut p.gif_longest, &[480, 720, 1080]),
        Setting::Fps => next(&mut p.gif_fps, &[10, 20, 25, 50]),
        Setting::Colors => next(&mut p.gif_colors, &[64, 128, 256]),
    }
}
pub(super) fn caption(p: &Preferences, key: Setting) -> String {
    match key {
        Setting::Day => format!("界面主题    {}", if p.light { "日间" } else { "夜间" }),
        Setting::Vsync => format!("垂直同步    {}", switch(p.vsync)),
        Setting::Shadows => format!("角色阴影    {}", switch(p.show_shadows)),
        Setting::Pets => format!("显示宠物    {}", switch(p.show_pets)),
        Setting::Gems => format!("等级宝石    {}", switch(p.show_gems)),
        Setting::Photo => format!("照片 / PSD    {} px", p.photo_longest),
        Setting::Gif => format!("动图尺寸    {} px", p.gif_longest),
        Setting::Fps => format!("帧率    {} fps", p.gif_fps),
        Setting::Colors => format!("动图质量    {} 色", p.gif_colors),
        Setting::Language(_) => p.language.clone(),
    }
}
pub(super) fn view(
    f: &mut Frame,
    page: Page,
    p: &Preferences,
    languages: &[String],
    initial_vsync: bool,
) {
    f.begin_modal();
    let r = super::layout::center(f.size, 826., 472.);
    f.panel(Rect { w: 208., ..r }, Shape::Panel);
    f.panel(
        Rect {
            x: r.x + 220.,
            w: r.w - 220.,
            ..r
        },
        Shape::Panel,
    );
    f.title(Rect::new(r.x + EDGE, r.y + 22., 90., ROW), "设置");
    for (i, (tab, name)) in [
        (Page::General, "通用"),
        (Page::Display, "显示"),
        (Page::Studio, "照相亭"),
        (Page::Output, "输出"),
    ]
    .into_iter()
    .enumerate()
    {
        f.button(
            Rect::new(r.x + 19., r.y + 92. + i as f32 * 58., 170., 46.),
            name,
            Msg::Dialog(Modal::Settings(tab)),
            if tab == page {
                Tone::Accent
            } else {
                Tone::Plain
            },
        );
    }
    let body = Rect::new(r.x + 242., r.y + 76., 566., 305.);
    let keys: &[Setting] = match page {
        Page::General => {
            language_grid(f, body, p, languages);
            &[]
        }
        Page::Display => &[Setting::Day, Setting::Vsync],
        Page::Studio => &VISIBLE,
        Page::Output => &OUTPUT,
    };
    for (i, &key) in keys.iter().enumerate() {
        let toggle = match key {
            Setting::Day => Some(p.light),
            Setting::Vsync => Some(p.vsync),
            Setting::Shadows => Some(p.show_shadows),
            Setting::Pets => Some(p.show_pets),
            Setting::Gems => Some(p.show_gems),
            _ => None,
        };
        if let Some(on) = toggle {
            let r = row(body, 16. + i as f32 * 62.);
            let text = caption(p, key);
            f.title(
                Rect { w: 205., ..r },
                text.split_whitespace().next().unwrap_or_default(),
            );
            for j in 0..2 {
                let active = on == (j == 1);
                let b = Rect {
                    x: r.x + 230. + j as f32 * 146.,
                    w: 138.,
                    h: 40.,
                    ..r
                };
                let name = if key == Setting::Day {
                    if j == 1 { "日间" } else { "夜间" }
                } else {
                    switch(j == 1)
                };
                if active {
                    f.shape(b, Shape::Button, SELECTION);
                    f.label(b, name, BODY, INK);
                } else {
                    f.button(b, name, Msg::Set(key), Tone::Plain);
                }
            }
            continue;
        }
        f.button(
            Rect {
                h: 48.,
                ..row(body, 16. + i as f32 * 62.)
            },
            caption(p, key),
            Msg::Set(key),
            Tone::Plain,
        );
    }
    let hint = match page {
        Page::General => "选择角色和物品名称使用的语言",
        Page::Display if initial_vsync != p.vsync => "垂直同步已更改，重启应用后生效",
        Page::Display => "主题立即生效，调整垂直同步后需要重启",
        Page::Studio => "显示选项同时应用于画面和导出作品",
        Page::Output => "尺寸为画面长边，导出时保留画布比例",
    };
    f.label(
        Rect::new(r.x + 230., r.bottom() - 68., 410., ROW),
        hint,
        BODY,
        f.palette.text,
    );
    f.button(
        Rect::new(r.right() - 160., r.bottom() - 72., 126., 44.),
        "Esc   完成",
        Msg::Back,
        Tone::Primary,
    );
}
fn language_grid(f: &mut Frame, body: Rect, p: &Preferences, languages: &[String]) {
    for (i, key) in languages.iter().enumerate() {
        let name = LANGUAGES
            .iter()
            .find(|v| v.0 == key)
            .map_or(key.as_str(), |v| v.1);
        let rect = Rect::new(
            body.x + (i % 2) as f32 * 286.,
            body.y + (i / 2) as f32 * 50.,
            270.,
            42.,
        );
        f.button(
            rect,
            name,
            Msg::Set(Setting::Language(i)),
            selected(key == &p.language),
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsupported_language_and_output_wrap() {
        let mut p = Preferences {
            gif_fps: 50,
            ..Default::default()
        };
        let old = p.clone();
        change(&mut p, Setting::Language(3), &[]);
        assert_eq!(p, old);
        change(&mut p, Setting::Fps, &[]);
        assert_eq!(p.gif_fps, 10);
    }
}
