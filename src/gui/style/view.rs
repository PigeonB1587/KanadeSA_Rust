use super::*;
use crate::equipment::CategoryKind;

const BASE: [&str; 6] = ["动物", "颈饰", "服装", "眼镜", "帽子", "胡须"];
impl Style {
    pub(super) fn group(&self, i: usize) -> usize {
        match i {
            0 => 0,
            1..=5 => 1,
            _ => match self.mannequin.wardrobe().equipment_catalog.categories[i - 6].kind {
                CategoryKind::Weapon => 2,
                CategoryKind::Umbrella => 3,
                CategoryKind::Pet => 4,
                CategoryKind::Emote => 5,
            },
        }
    }
    pub fn info(&self, f: &mut Frame, index: usize) {
        let preview = layout::regions(f.size).0;
        let id = catalog::entry(self.mannequin.wardrobe(), self.tab, index).1;
        let r = Rect::new(preview.x, 83., preview.w, 85.);
        f.shape(r, Shape::Button, INK);
        let sub = rarity::subtitle(id);
        f.label(
            Rect {
                h: if sub.is_empty() { 85. } else { 53. },
                ..r
            },
            self.name(index),
            TITLE,
            WHITE,
        );
        if !sub.is_empty() {
            f.label(
                Rect {
                    y: r.y + 43.,
                    h: 32.,
                    ..r
                },
                sub,
                SMALL,
                SELECTION,
            );
        }
    }
    pub fn view(&self, f: &mut Frame, o: &Offsets) {
        let (preview, mut grid) = layout::regions(f.size);
        let lab = self.tab == 0;
        let count = 6 + self.mannequin.wardrobe().equipment_catalog.categories.len();
        let group = self.group(self.tab);
        for (i, title) in ["实验室", "更衣室"].into_iter().enumerate() {
            let active = lab == (i == 0);
            f.button(
                Rect::new(38. + i as f32 * 136., 28., 128., 48.),
                title,
                Msg::Room(i == 0),
                if active { Tone::Accent } else { Tone::Plain },
            );
        }
        let width = grid.w / 4.;
        for (i, name) in ["服饰", "武器外观", "降落伞", "宠物"].iter().enumerate() {
            if lab {
                break;
            }
            let g = i + 1;
            if let Some(first) = (0..count).find(|&i| self.group(i) == g) {
                f.button(
                    Rect::new(grid.x + i as f32 * width, 32., width - 6., 40.),
                    *name,
                    Msg::Group(first),
                    if g == group {
                        Tone::Selected
                    } else {
                        Tone::Plain
                    },
                );
            }
        }
        f.button(
            Rect::new(38., f.size.y - 64., 176., 42.),
            "Esc   返回照相亭",
            Msg::Back,
            Tone::Accent,
        );
        f.button(
            Rect::new(preview.right() - 144., 30., 144., 42.),
            "搭配详情",
            Msg::Dialog(Modal::Outfit),
            Tone::Plain,
        );
        let start = f.paint.len();
        if lab {
            grid.w += grid.x - 46.;
            grid.x = 46.;
        } else {
            let categories = Rect::new(38., 98., 252., grid.bottom() - 98.);
            f.panel(categories, Shape::Panel);
            self.categories(f, o, layout::inset(categories, 12.));
        }
        f.button(
            Rect::new(grid.x, 94., grid.w - 146., 42.),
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
        f.button(
            Rect::new(grid.right() - 136., 94., 136., 42.),
            "清空装扮",
            Msg::Clear,
            Tone::Plain,
        );
        f.panel(layout::inset(grid, -GAP), Shape::Panel);
        let progress = self.grid(f, o, grid);
        f.inventory = Some((self.tab, start, f.paint.len()));
        if lab {
            self.dots(f, grid, progress);
        }
        f.label(
            Rect::new(grid.x, grid.bottom() + 12., grid.w, ROW),
            format!("{} / {}", self.items.len(), self.total),
            BODY,
            WHITE,
        );
        self.info(f, self.current);
        if self.textures.is_some() {
            f.label(preview, "正在加载人物…", TITLE, WHITE);
        }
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
        let window = f.list(List::Categories, r, tabs.len(), 56., 1, o);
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
            let cell = Rect::new(r.x, r.y + 56. * j as f32 - window.shift, r.w, 48.);
            f.button(
                cell,
                label,
                Msg::Category(i),
                if self.tab == i {
                    Tone::Accent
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
                    Rect::new(cell.x + 6., cell.y + 7., 34., 34.),
                    format!("@{icon}"),
                );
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
            let tile = layout::inset(Rect::new(r.x + x, r.y + y, pitch, pitch), 5.);
            let (icon, id) = catalog::entry(w, self.tab, index);
            let (path, color) = rarity::lookup(id).background();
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
            if index == self.current {
                f.shape(layout::inset(tile, -3.), Shape::Outline, WHITE);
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
