use super::{design::*, frame::*, message::*};
use crate::project::Project;
use macroquad::prelude::*;

#[derive(Default)]
pub(super) enum Library {
    #[default]
    Loading,
    Empty,
    Cancelled,
    Ready(Vec<Project>),
    Error,
}
#[derive(Default)]
pub(super) struct Hub {
    pub library: Library,
    pub index: usize,
    pub query: String,
}
impl Hub {
    pub fn current(&self) -> Option<&Project> {
        if let Library::Ready(items) = &self.library {
            items.get(self.index)
        } else {
            None
        }
    }
    pub fn load(&mut self, items: Vec<Project>, recent: Option<&str>) {
        self.query.clear();
        self.index = items
            .iter()
            .position(|p| Some(p.id.as_str()) == recent)
            .unwrap_or(0);
        self.library = if items.is_empty() {
            Library::Empty
        } else {
            Library::Ready(items)
        };
    }
    fn matches(&self, p: &Project) -> bool {
        self.query.is_empty() || p.name.to_lowercase().contains(&self.query)
    }
    pub fn find(&mut self, query: String) {
        self.query = query.trim().to_lowercase();
        if let Library::Ready(items) = &self.library {
            self.index = items
                .iter()
                .position(|p| self.matches(p))
                .unwrap_or(items.len());
        }
    }
    pub fn view(&self, f: &mut Frame, offsets: &Offsets) {
        let s = f.size;
        f.paint.push((
            Rect::new(0., 0., s.x, s.y),
            Paint::Solid(Color { a: 0.25, ..INK }),
        ));
        f.label(Rect::new(36., 30., 214., 52.), "KanadeSA", HERO, WHITE);
        let settings = Rect::new(s.x - 176., 34., 120., 44.);
        f.button(
            settings,
            "      设置",
            Msg::Dialog(Modal::Settings(Page::General)),
            Tone::Plain,
        );
        f.art(
            Rect::new(settings.x + 14., settings.y + 10., 24., 24.),
            "assets/ui/lobby/NewMenuSideMenuGear.png",
            f.palette.text,
            0.,
        );
        let r = Rect::new(54., 110., 354., s.y - 218.);
        f.panel(r, Shape::Panel);
        f.title(row(r, 14.), "我的项目");
        f.button(
            row(r, 58.),
            if self.query.is_empty() {
                "搜索项目"
            } else {
                &self.query
            },
            Msg::Prompt(Prompt::Find),
            Tone::Plain,
        );
        match &self.library {
            Library::Ready(items) => self.list(f, r, items, offsets),
            Library::Loading => f.title(row(r, 160.), "正在读取项目…"),
            Library::Empty => f.title(row(r, 160.), "还没有项目"),
            Library::Cancelled => {
                f.button(row(r, 160.), "已取消，重新加载", Msg::Refresh, Tone::Plain)
            }
            Library::Error => f.button(
                row(r, 160.),
                "读取失败，重新加载",
                Msg::Refresh,
                Tone::Accent,
            ),
        }
        self.overview(f);
        let dock = Rect::new(s.x * 0.5 - 192., s.y - 86., 384., 62.);
        f.panel(dock, Shape::Panel);
        for (i, (label, prompt)) in [
            ("＋   新建项目", Prompt::Create),
            ("导入项目", Prompt::Import),
        ]
        .into_iter()
        .enumerate()
        {
            f.button(
                Rect::new(dock.x + PAD + i as f32 * 184., dock.y + 10., 176., 42.),
                label,
                Msg::Prompt(prompt),
                if i == 0 { Tone::Primary } else { Tone::Plain },
            );
        }
    }
    fn list(&self, f: &mut Frame, r: Rect, items: &[Project], offsets: &Offsets) {
        let area = Rect::new(r.x + PAD, r.y + 106., r.w - 2. * PAD, r.h - 124.);
        let rows = (area.h / 60.) as usize;
        let found: Vec<_> = items
            .iter()
            .enumerate()
            .filter(|(_, p)| self.matches(p))
            .collect();
        if found.is_empty() {
            f.title(row(r, 154.), "没有匹配的项目");
        }
        let start = f.list(List::Projects, area, found.len(), rows, 1, offsets);
        for (j, (i, p)) in found.into_iter().skip(start).take(rows).enumerate() {
            let b = Rect::new(area.x, area.y + j as f32 * 60., area.w - PAD, 52.);
            f.shape(
                b,
                Shape::Button,
                if self.index == i {
                    SELECTION
                } else {
                    f.palette.control
                },
            );
            f.image(Rect::new(b.x + GAP, b.y + 6., 68., 40.), thumb(p));
            f.label(
                Rect {
                    x: b.x + 80.,
                    w: b.w - 86.,
                    ..b
                },
                &p.name,
                BODY,
                if self.index == i {
                    WHITE
                } else {
                    f.palette.text
                },
            );
            f.hit(b, Msg::Select(i));
        }
    }
    fn overview(&self, f: &mut Frame) {
        let x = f.size.x - 490.;
        let y = f.size.y * 0.5 - 196.;
        let Some(p) = self.current() else { return };
        let r = Rect::new(x, y, 434., 390.);
        f.panel(r, Shape::Panel);
        f.title(row(r, 16.), &p.name);
        f.image(Rect::new(x + 25., y + 60., 384., 216.), thumb(p));
        let date = p.updated_at.get(..10).unwrap_or_default();
        f.label(
            row(r, 282.),
            format!(
                "{}   ·   {} 位角色   ·   {}",
                p.canvas_ratio, p.character_count, date
            ),
            SMALL,
            f.palette.text,
        );
        f.button(
            Rect::new(x + 24., y + 326., 386., 44.),
            "打开项目",
            Msg::Open,
            Tone::Primary,
        );
    }
}
fn thumb(p: &Project) -> String {
    p.directory()
        .join("thumbnail.png")
        .to_string_lossy()
        .into_owned()
}
