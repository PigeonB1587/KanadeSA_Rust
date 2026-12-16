use super::*;
use crate::equipment::CategoryKind;

const BASE: [&str; 6] = ["动物", "颈饰", "服装", "眼镜", "帽子", "胡须"];
const CHECKMARK: &str = "assets/ui/studio/NewMenuMilestonesDetailsCheckmark.png";
const NONE_ICON: &str = "@UI/InventoryIcons/inventory-none";
impl Style {
    pub(super) fn group(&self, i: usize) -> usize {
        match i {
            0 => 0,
            1..=5 => 1,
            _ => match self.mannequin.wardrobe().equipment_catalog.categories[i - 6].kind {
                CategoryKind::Weapon => 2,
                CategoryKind::Umbrella | CategoryKind::Pet => 3,
                CategoryKind::Emote => 5,
            },
        }
    }
    pub fn info(&self, f: &mut Frame, index: usize) {
        let preview = layout::regions(f.size).0;
        let w = self.mannequin.wardrobe();
        let id = catalog::entry(w, self.tab, index).1;
        let (category, icon) = match self.tab {
            0..=5 => (
                BASE[self.tab],
                Some(["animal", "neck", "body", "eyes", "head", "face"][self.tab]),
            ),
            i => match w.equipment_catalog.categories[i - 6].kind {
                CategoryKind::Pet => ("宠物", Some("pets")),
                CategoryKind::Umbrella => ("降落伞", Some("umbrella")),
                CategoryKind::Weapon => ("武器外观", None),
                CategoryKind::Emote => ("表情", Some("emote")),
            },
        };
        let sub = w.display_description(rarity::description(id));
        let r = Rect::new(
            preview.x,
            layout::ITEM_INFO_TOP,
            preview.w,
            if sub.is_empty() {
                100.
            } else {
                layout::ITEM_INFO_MAX_HEIGHT
            },
        );
        f.shape(r, Shape::Panel, color_u8!(17, 16, 25, 202));
        let x = r.x + 24.;
        let y = r.y + 54.;
        f.left(
            Rect::new(x, r.y + 15., r.w - 48., 32.),
            self.name(index),
            TITLE,
            WHITE,
        );
        let mut cx = x;
        if !catalog::is_empty_cosmetic(self.tab, index) {
            let (name, color) = rarity::lookup(id).badge();
            let badge = Rect::new(x, y, 54., 26.);
            f.shape(badge, Shape::Button, color);
            f.shape(
                layout::inset(badge, 1.6),
                Shape::Button,
                color_u8!(24, 22, 33, 255),
            );
            f.label(badge, name, BODY, color);
            cx += 66.;
        }
        if let Some(icon) = icon {
            f.image(
                Rect::new(cx, y + 2., 22., 22.),
                format!("assets/icons/ui/customizeicons/icon_{icon}.png"),
            );
            cx += 28.;
        }
        f.left(Rect::new(cx, y, 200., 26.), category, BODY, WHITE);
        if !sub.is_empty() {
            f.left(Rect::new(x, r.y + 98., r.w - 48., 30.), sub, BODY, WHITE);
        }
    }
    pub fn view(&self, f: &mut Frame, o: &Offsets) {
        let (preview, mut grid) = layout::regions(f.size);
        let lab = self.tab == 0;
        let count = 6 + self.mannequin.wardrobe().equipment_catalog.categories.len();
        let group = self.group(self.tab);
        for (i, title) in ["更衣室", "实验室"].into_iter().enumerate() {
            let active = lab == (i == 1);
            f.bold_button(
                Rect::new(38. + i as f32 * 120., 30., 112., 44.),
                title,
                Msg::Room(i == 1),
                selected(active),
            );
        }
        f.button(
            Rect::new(38., f.size.y - 64., 176., 42.),
            "Esc   返回照相亭",
            Msg::Back,
            Tone::Accent,
        );
        f.bold_button(
            Rect::new(preview.right() - 124., 30., 124., 42.),
            "搭配详情",
            Msg::Dialog(Modal::Outfit),
            Tone::Plain,
        );
        let start = f.paint.len();
        if lab {
            grid.w += grid.x - 46.;
            grid.x = 46.;
        } else {
            let width = (grid.w / 3.).min(158.);
            for (i, name) in ["服饰", "武器外观", "其他"].into_iter().enumerate() {
                let g = i + 1;
                if let Some(first) = (0..count).find(|&i| self.group(i) == g) {
                    f.bold_button(
                        Rect::new(grid.x + i as f32 * width, 32., width - 6., 40.),
                        name,
                        Msg::Group(first),
                        selected(g == group),
                    );
                }
            }
            let categories = Rect::new(38., 94., 216., grid.bottom() - 94.);
            self.categories(f, o, categories);
        }
        f.bold_button(
            Rect::new(grid.x, 94., grid.w - 130., 42.),
            if self.search.is_empty() {
                if lab {
                    "搜索动物名称或 ID"
                } else {
                    "搜索物品名称或 ID"
                }
            } else {
                &self.search
            },
            Msg::Prompt(Prompt::Search),
            Tone::Plain,
        );
        f.bold_button(
            Rect::new(grid.right() - 120., 94., 120., 42.),
            "清空装扮",
            Msg::Clear,
            Tone::Plain,
        );
        // Let the room show through the gaps between rarity tiles.
        f.shape(
            layout::inset(grid, -GAP),
            Shape::Panel,
            color_u8!(18, 14, 12, 72),
        );
        let progress = self.grid(f, o, grid);
        if lab {
            self.dots(f, grid, progress);
        }
        f.label(
            Rect::new(grid.x, grid.bottom() + 12., grid.w, ROW),
            format!("{} / {}", self.items.len(), self.total),
            BODY,
            WHITE,
        );
        let info_start = f.paint.len();
        self.info(f, self.current);
        f.item_info = Some(info_start..f.paint.len());
        if self.textures.is_some() {
            f.label(preview, "正在加载人物…", TITLE, WHITE);
        }
        f.inventory = Some((self.tab, start, f.paint.len()));
    }
    pub fn summary(&self, f: &mut Frame) {
        let c = &self.mannequin;
        let w = c.wardrobe();
        let r = f.dialog(540., 486.);
        f.title(row(r, 18.), c.name());
        f.label(
            row(r, 58.),
            format!(
                "{}    ·    {}   {} / {}",
                c.skin_name(),
                c.animation_name(),
                c.animation_index(),
                c.animation_count()
            ),
            BODY,
            f.palette.text,
        );
        for (i, category) in BASE[1..].iter().enumerate() {
            let index = w.selected[i];
            let rect = row(r, 110. + i as f32 * 60.);
            let (icon, _) = catalog::entry(w, i + 1, index);
            if index != 0 {
                f.image(
                    Rect::new(rect.x + 6., rect.y - 4., 42., 42.),
                    format!("@{icon}"),
                );
            }
            let label = format!("{category}  {} / {}", index + 1, w.items[i].len());
            f.label(
                Rect {
                    x: rect.x + 52.,
                    w: 142.,
                    ..rect
                },
                label,
                SMALL,
                f.palette.muted,
            );
            f.label(
                Rect {
                    x: rect.x + 198.,
                    w: rect.w - 198.,
                    ..rect
                },
                w.item_name(i),
                BODY,
                f.palette.text,
            );
        }
        f.button(row(r, 426.), "返回更衣室", Msg::Back, Tone::Primary);
    }
    fn categories(&self, f: &mut Frame, o: &Offsets, r: Rect) {
        let w = self.mannequin.wardrobe();
        let cats = &w.equipment_catalog.categories;
        let tabs: Vec<_> = (1..BASE.len() + cats.len())
            .filter(|&i| self.group(i) == self.group(self.tab))
            .collect();
        const PITCH: f32 = 48.;
        let panel = Rect {
            h: r.h.min(24. + PITCH * tabs.len() as f32),
            ..r
        };
        f.shape(panel, Shape::Panel, color_u8!(124, 109, 99, 166));
        let r = layout::inset(panel, 12.);
        let window = f.list(List::Categories, r, tabs.len(), PITCH, 1, o);
        for (j, &i) in tabs
            .iter()
            .skip(window.first)
            .take(window.count)
            .enumerate()
        {
            let label = if let Some(v) = BASE.get(i) {
                *v
            } else {
                let cat = &cats[i - 6];
                match cat.kind {
                    CategoryKind::Pet => "宠物",
                    CategoryKind::Emote => continue,
                    CategoryKind::Umbrella => "降落伞",
                    CategoryKind::Weapon if i == 6 => "近战外观",
                    CategoryKind::Weapon => cat.label.trim_start_matches("Weapon-"),
                }
            };
            let cell = Rect::new(
                r.x,
                r.y + PITCH * (j as f32 + 0.5) - 20. - window.shift,
                r.w,
                40.,
            );
            let active = self.tab == i;
            f.shape(
                cell,
                Shape::Button,
                if active {
                    SELECTION
                } else {
                    color_u8!(25, 26, 29, 255)
                },
            );
            f.left(
                Rect::new(cell.x + 46., cell.y, cell.w - 58., cell.h),
                label,
                BODY,
                WHITE,
            );
            f.hit(cell, Msg::Category(i));
            let icon = if i < 6 {
                Some(["animal", "neck", "body", "eyes", "head", "face"][i])
            } else {
                match cats[i - 6].kind {
                    CategoryKind::Umbrella => Some("umbrella"),
                    CategoryKind::Pet => Some("pets"),
                    _ => None,
                }
            };
            let icon_rect = Rect::new(cell.x + 14., cell.center().y - 12., 24., 24.);
            if let Some(icon) = icon {
                f.image(
                    icon_rect,
                    format!("assets/icons/ui/customizeicons/icon_{icon}.png"),
                );
            } else {
                let index = w.equipment_catalog.selected(&w.equipment, i - 6);
                let (icon, _) = catalog::entry(w, i, index);
                f.image(icon_rect, format!("@{icon}"));
            }
        }
        f.end_list(window);
    }
    fn name(&self, index: usize) -> &str {
        let w = self.mannequin.wardrobe();
        if catalog::is_empty_cosmetic(self.tab, index) {
            w.none_name()
        } else {
            w.display_name(catalog::entry(w, self.tab, index).1)
        }
    }
    fn grid(&self, f: &mut Frame, o: &Offsets, r: Rect) -> f32 {
        let w = self.mannequin.wardrobe();
        let lab = self.tab == 0;
        let pitch = if lab { r.h / 4. } else { (r.w / 6.).min(124.) };
        let window = if lab {
            f.list(List::Animals, r, self.items.len(), pitch, 4, o)
        } else {
            f.list(List::Items, r, self.items.len(), pitch, 6, o)
        };
        if self.items.is_empty() {
            f.title(r, "没有匹配的物品");
        }
        for (j, &index) in self
            .items
            .iter()
            .skip(window.first)
            .take(window.count)
            .enumerate()
        {
            let (x, y) = if lab {
                (
                    (j / 4) as f32 * pitch - window.shift,
                    (j % 4) as f32 * pitch,
                )
            } else {
                (
                    (j % 6) as f32 * r.w / 6. + (r.w / 6. - pitch) / 2.,
                    (j / 6) as f32 * pitch - window.shift,
                )
            };
            let tile = layout::inset(
                Rect::new(r.x + x, r.y + y, pitch, pitch),
                if lab { 5. } else { 8. },
            );
            let (icon, id) = catalog::entry(w, self.tab, index);
            let (path, color) = rarity::lookup(id).background();
            f.art(tile, format!("assets/{path}"), color, 0.);
            let icon = if catalog::is_empty_cosmetic(self.tab, index) {
                NONE_ICON.to_owned()
            } else {
                format!("@{icon}")
            };
            f.image(layout::inset(tile, 4.), icon);
            if match self.tab {
                0 => false,
                1..=5 => w.items[self.tab - 1][index].use_cosmetics_anim_track,
                _ => w.equipment_catalog.has_sparkle(self.tab - 6, index),
            } {
                f.image(
                    Rect::new(tile.x, tile.y, 24., 24.),
                    "assets/icons/ui/shopsparkle.png",
                );
            }
            if index == self.current {
                let size = (tile.w * 0.24).round();
                let inset = (tile.w * 0.035).round();
                f.image(
                    Rect::new(
                        tile.right() - size - inset,
                        tile.bottom() - size - inset,
                        size,
                        size,
                    ),
                    CHECKMARK,
                );
            }
            f.hit(tile, Msg::Item(index));
        }
        let progress = window.progress;
        f.end_list(window);
        progress
    }
    fn dots(&self, f: &mut Frame, r: Rect, progress: f32) {
        let pitch = r.h / 4.;
        let pages =
            ((self.items.len().div_ceil(4) as f32 * pitch / r.w).ceil() as usize).clamp(1, 32);
        for i in 0..pages {
            let x = r.center().x + (i as f32 - pages as f32 / 2.) * 16.;
            f.shape(
                Rect::new(x, r.bottom() + 51., 10., 10.),
                Shape::Button,
                if i == (progress * (pages - 1) as f32).round() as usize {
                    WHITE
                } else {
                    GLASS
                },
            );
        }
    }
}
