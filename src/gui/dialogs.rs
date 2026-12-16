use super::{design::*, frame::*, message::*};
use crate::{booth::Booth, wardrobe::Wardrobe};
use macroquad::prelude::*;

fn menu_row(panel: Rect, index: usize) -> Rect {
    row(panel, 58. + index as f32 * 43.)
}

pub(super) fn view(f: &mut Frame, b: &Booth, m: Modal, o: &Offsets, quitting: bool) {
    match m {
        Modal::Project => {
            let r = f.compact_dialog(346., 284.);
            f.title(row(r, 12.), b.project.as_ref().map_or("项目", |p| &p.name));
            for (i, (name, msg)) in [
                ("保存项目", Msg::Save),
                ("重命名", Msg::Prompt(Prompt::Rename)),
                ("导出项目文件", Msg::Prompt(Prompt::Export)),
                ("返回项目大厅", Msg::Dialog(Modal::Leave)),
                ("继续编辑", Msg::Back),
            ]
            .into_iter()
            .enumerate()
            {
                f.button(
                    menu_row(r, i),
                    name,
                    msg,
                    if i == 4 { Tone::Primary } else { Tone::Plain },
                );
            }
        }
        Modal::Leave | Modal::Delete => {
            let delete = m == Modal::Delete;
            let r = if delete {
                f.dialog(456., 222.)
            } else {
                f.compact_dialog(308., 198.)
            };
            f.title(
                row(r, if delete { 20. } else { 12. }),
                if delete {
                    "移除当前人物？"
                } else if quitting {
                    "退出前保存项目？"
                } else {
                    "返回大厅前保存项目？"
                },
            );
            f.button(
                if delete {
                    row(r, r.h - PAD - ROW)
                } else {
                    menu_row(r, 2)
                },
                "取消",
                Msg::Back,
                Tone::Plain,
            );
            if delete {
                f.button(row(r, 112.), "确认移除", Msg::Delete, Tone::Accent);
            } else {
                f.button(menu_row(r, 0), "保存后离开", Msg::SaveLeave, Tone::Primary);
                f.button(
                    menu_row(r, 1),
                    "放弃未保存的修改",
                    Msg::Discard,
                    Tone::Accent,
                );
            }
        }
        Modal::Color => {
            if let Some(c) = b.selected() {
                let r = f.dialog(400., 376.);
                let [red, green, blue, a] = c.placement.color;
                f.title(row(r, 12.), "人物颜色");
                f.shape(row(r, 58.), Shape::Button, Color::new(red, green, blue, a));
                for (i, name) in ["红", "绿", "蓝", "透明度"].into_iter().enumerate() {
                    f.slider(
                        row(r, 108. + i as f32 * 48.),
                        name,
                        Field::Tint(i),
                        c.placement.color[i],
                        0.,
                        1.,
                    );
                }
                f.button(row(r, 316.), "完成", Msg::Back, Tone::Primary);
            }
        }
        Modal::Equipment | Modal::Emote => {
            if let Some(c) = b.selected() {
                gear(f, c.wardrobe(), m == Modal::Emote, o);
            }
        }
        _ => {}
    }
}
fn gear(f: &mut Frame, w: &Wardrobe, emotes: bool, o: &Offsets) {
    let r = if emotes {
        f.begin_modal();
        let r = super::layout::center(f.size, 774., 536.);
        f.panels.push(r);
        f.shape(r, Shape::Panel, color_u8!(23, 27, 32, 158));
        r
    } else {
        f.dialog(774., 600.)
    };
    let catalog = &w.equipment_catalog;
    f.title(
        row(r, 16.),
        if emotes {
            "表情动作"
        } else {
            "人物装备"
        },
    );
    f.button(
        Rect::new(r.right() - 135., r.y + 18., 108., ROW),
        "Esc   返回",
        Msg::Back,
        Tone::Plain,
    );
    let area = Rect::new(r.x + 36., r.y + 74., 702., 440.);
    if emotes {
        let first = o.get(List::Gear) as usize;
        wheel(f, w, area.center(), first);
        let page = format!("{} / {}", first / 8 + 1, catalog.emotes.len().div_ceil(8));
        f.label(
            Rect::new(area.x, area.y, 110., ROW),
            page,
            BODY,
            f.palette.text,
        );
        for (i, dir) in [-1, 1].into_iter().enumerate() {
            let can = if i == 0 {
                first > 0
            } else {
                first + 8 < catalog.emotes.len()
            };
            f.button(
                Rect::new(area.x + 599. * i as f32, area.center().y, 88., ROW),
                if i == 0 { "上一页" } else { "下一页" },
                Msg::Cycle(dir),
                if can { Tone::Plain } else { Tone::Disabled },
            );
        }
    } else {
        let gear = catalog.booth_weapons(&w.equipment);
        let window = f.list(List::Gear, area, gear.len(), 108., 6, o);
        let first = window.first;
        for (i, e) in gear.iter().enumerate().skip(first).take(window.count) {
            let tile = Rect::new(
                area.x + ((i - first) % 6) as f32 * 114.,
                area.y + ((i - first) / 6) as f32 * 108. - window.shift,
                108.,
                102.,
            );
            let active = w.equipment.weapon.as_ref() == Some(&e.id);
            f.shape(
                tile,
                Shape::Button,
                if active { SELECTION } else { f.palette.control },
            );
            f.image(Rect { h: 72., ..tile }, format!("@{}", e.icon));
            f.label(
                Rect {
                    y: tile.y + 72.,
                    h: 28.,
                    ..tile
                },
                w.display_name(&e.id),
                SMALL,
                if active { ON_SELECTION } else { f.palette.text },
            );
            f.hit(tile, Msg::Gear(i));
        }
        f.end_list(window);
    }
    if !emotes {
        f.button(
            Rect::new(r.center().x - 154., r.bottom() - 58., 308., ROW),
            "空手",
            Msg::UseConfigured,
            Tone::Primary,
        );
    }
}
fn wheel(f: &mut Frame, w: &Wardrobe, center: Vec2, first: usize) {
    use std::f32::consts::FRAC_PI_4;
    let mut slices = Vec::with_capacity(8);
    for (i, e) in w
        .equipment_catalog
        .emotes
        .iter()
        .enumerate()
        .skip(first)
        .take(8)
    {
        let a = (i - first) as f32 * FRAC_PI_4;
        let axis = vec2(a.sin(), -a.cos());
        let pos = center + axis * 154.;
        let r = Rect::new(pos.x - 54., pos.y - 50., 108., 100.);
        let bg = center + axis * 157.;
        let tint = super::style::emote_color(&e.id);
        let shape = Rect::new(bg.x - 73., bg.y - 53., 146., 106.);
        let backing = f.paint.len();
        f.art(shape, "assets/ui/studio/EmoteWheelBackingMask.png", tint, a);
        let highlight = f.paint.len();
        f.art(
            super::layout::inset(shape, -OUTLINE_MARGIN),
            EMOTE_HOVER,
            Color { a: 0., ..WHITE },
            a,
        );
        slices.push(EmoteSlice {
            index: i,
            backing,
            highlight,
            name: w.display_name(&e.id).to_owned(),
        });
        f.image(super::layout::inset(r, 10.), format!("@{}", e.icon));
        f.wedge(r, center, i);
    }
    let caption = f.paint.len();
    f.label(
        Rect::new(center.x - 99., center.y - ROW * 0.5, 198., ROW),
        "选择表情",
        BODY,
        f.palette.text,
    );
    f.emote_wheel = Some(EmoteWheel { caption, slices });
}
