use super::*;
use crate::equipment::CategoryKind;

const BASE: [&str; 6] = ["动物", "颈饰", "服装", "眼镜", "帽子", "胡须"];
impl Style {
    pub fn view(&self, f: &mut Frame, o: &Offsets) {
        let (preview, grid) = layout::regions(f.size);
        let c = &self.mannequin;
        f.label(Rect::new(38., 34., 202., 62.), "更衣室", HERO, WHITE);
        f.button(
            Rect::new(48., f.size.y - 64., 168., 42.),
            "Esc   返回照相亭",
            Msg::Back,
            Tone::Accent,
        );
        if self.textures.is_some() {
            f.label(preview, "正在加载人物…", TITLE, WHITE);
            return;
        }
        let categories = Rect::new(48., 118., 242., f.size.y - 202.);
        self.categories(f, o, categories);
        f.button(
            Rect::new(grid.x, grid.y - 56., grid.w - 136., 42.),
            if self.search.is_empty() {
                "搜索物品名称或 ID"
            } else {
                &self.search
            },
            Msg::Prompt(Prompt::Search),
            Tone::Plain,
        );
        f.button(
            Rect::new(grid.right() - 126., grid.y - 56., 126., 42.),
            "清空装扮",
            Msg::Clear,
            Tone::Plain,
        );
        f.panel(layout::inset(grid, -GAP), Shape::Booth);
        self.grid(f, o, grid);
        let name = self.name(self.current);
        f.label(
            Rect::new(grid.x, grid.bottom() + 10., grid.w, ROW),
            format!("{name}    ·    {} / {}", self.items.len(), self.total),
            BODY,
            WHITE,
        );
        let title = Rect::new(preview.x, 96., preview.w, 44.);
        f.button(
            Rect::new(title.right() - 126., 42., 126., 40.),
            "搭配详情",
            Msg::Dialog(Modal::Outfit),
            Tone::Plain,
        );
        f.shape(title, Shape::Button, GLASS);
        f.label(title, c.name(), TITLE, WHITE);
        let y = f.size.y - 74.;
        let x = preview.center().x;
        f.button(
            Rect::new(x - 158., y, 48., 42.),
            "<",
            Msg::Pose(-1),
            Tone::Plain,
        );
        f.label(
            Rect::new(x - 110., y, 220., 42.),
            format!(
                "{}   {} / {}",
                c.animation_name(),
                c.animation_index(),
                c.animation_count()
            ),
            BODY,
            WHITE,
        );
        f.button(
            Rect::new(x + 110., y, 48., 42.),
            ">",
            Msg::Pose(1),
            Tone::Plain,
        );
    }
    pub fn summary(&self, f: &mut Frame) {
        let c = &self.mannequin;
        let w = c.wardrobe();
        let r = f.dialog(540., 486.);
        f.title(row(r, 18.), c.name());
        f.label(
            row(r, 58.),
            format!("{}    ·    {}", c.skin_name(), c.animation_name()),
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
        let count = BASE.len() + cats.len();
        let n = (r.h / 42.) as usize;
        let first = f.list(List::Categories, r, count, n, 1, o);
        for i in first..(first + n).min(count) {
            let label = if let Some(v) = BASE.get(i) {
                *v
            } else {
                let cat = &cats[i - 6];
                match cat.kind {
                    CategoryKind::Pet => "宠物",
                    CategoryKind::Emote => "表情动作",
                    CategoryKind::Umbrella => "降落伞",
                    CategoryKind::Weapon if i == 6 => "近战外观",
                    CategoryKind::Weapon => cat.label.trim_start_matches("Weapon-"),
                }
            };
            let cell = Rect::new(r.x, r.y + 42. * (i - first) as f32, r.w - 14., 38.);
            f.button(
                cell,
                label,
                Msg::Category(i),
                if self.tab == i {
                    Tone::Primary
                } else {
                    Tone::Plain
                },
            );
            let index = if i == 0 {
                w.current_character
            } else if i < 6 {
                w.selected[i - 1]
            } else {
                w.equipment_catalog.selected(&w.equipment, i - 6)
            };
            if !catalog::is_empty_cosmetic(i, index) {
                let (icon, _) = catalog::entry(w, i, index);
                f.image(
                    Rect::new(cell.x + 6., cell.y + 2., 34., 34.),
                    format!("@{icon}"),
                );
            }
        }
    }
    fn name(&self, index: usize) -> &str {
        let w = self.mannequin.wardrobe();
        if catalog::is_empty_cosmetic(self.tab, index) {
            w.none_name()
        } else {
            w.display_name(catalog::entry(w, self.tab, index).1)
        }
    }
    fn grid(&self, f: &mut Frame, o: &Offsets, r: Rect) {
        let w = self.mannequin.wardrobe();
        let cols = ((r.w - 10.) / 82.) as usize;
        let rows = (r.h / 90.) as usize;
        let step = (r.w - 10.) / cols as f32;
        let h = r.h / rows as f32;
        let n = cols * rows;
        let start = f.list(List::Items, r, self.items.len(), n, cols, o);
        if self.items.is_empty() {
            f.title(r, "没有匹配的物品");
        }
        for (j, &index) in self.items.iter().skip(start).take(n).enumerate() {
            let rect = Rect::new(
                r.x + (j % cols) as f32 * step,
                r.y + (j / cols) as f32 * h,
                step,
                h,
            );
            let (icon, id) = catalog::entry(w, self.tab, index);
            let (path, color) = rarity::lookup(id).background();
            let d = (h - 21.).min(step - 4.);
            let tile = Rect::new(rect.center().x - d / 2., rect.y + 2., d, d);
            if index == self.current {
                f.shape(layout::inset(tile, -2.), Shape::Button, SUN);
            }
            f.art(tile, format!("assets/{path}"), color, 0.);
            if catalog::is_empty_cosmetic(self.tab, index) {
                f.label(tile, "×", HERO, WHITE);
            } else {
                f.image(layout::inset(tile, 4.), format!("@{icon}"));
            }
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
            f.label(
                Rect::new(rect.x, rect.bottom() - 19., step, 19.),
                self.name(index),
                SMALL,
                f.palette.text,
            );
            f.hit(rect, Msg::Item(index));
        }
    }
}
