use super::*;
use crate::{
    character::Character,
    model::{Action, ReferenceFrame},
};

pub(super) fn view(f: &mut Frame, b: &Booth, area: Rect, section: Section, o: &Offsets) {
    let n = b.active_count();
    let rows = n.clamp(1, 10);
    let r = Rect {
        h: 98. + rows as f32 * 42.,
        ..area
    };
    f.panel(r, Shape::Booth);
    f.title(row(r, GAP), "人物");
    f.button(row(r, 46.), "＋  添加人物", Msg::Add, Tone::Plain);
    let window = f.list(
        List::Actors,
        Rect {
            y: r.y + 86.,
            h: r.h - 94.,
            ..r
        },
        n,
        42.,
        1,
        o,
    );
    for (i, c) in b
        .characters
        .iter()
        .take(n)
        .enumerate()
        .skip(window.first)
        .take(window.count)
    {
        f.button(
            row(r, 88. + (i - window.first) as f32 * 42. - window.shift),
            c.name(),
            Msg::Actor(i),
            selected(b.selected == Some(i)),
        );
    }
    f.end_list(window);
    let Some(c) = b.selected() else {
        f.label(row(r, 88.), "画面中还没有人物", SMALL, f.palette.muted);
        return;
    };
    let r = Rect::new(f.size.x - EDGE - PANEL - GAP, TOP, PANEL + GAP, 586.);
    f.panel(r, Shape::Booth);
    f.title(row(r, GAP), "编辑人物");
    f.button(
        row(r, 46.),
        format!("换装   ·   {}", c.name()),
        Msg::Dress,
        Tone::Accent,
    );
    for (i, (name, m)) in [
        ("镜像", Msg::Mirror),
        ("装备", Msg::Dialog(Modal::Equipment)),
        ("表情", Msg::Dialog(Modal::Emote)),
    ]
    .into_iter()
    .enumerate()
    {
        f.button(
            Rect::new(r.x + PAD + i as f32 * 60., r.y + 86., 57., ROW),
            name,
            m,
            Tone::Plain,
        );
    }
    for (i, (name, s)) in [
        ("动作", Section::Motion),
        ("高级", Section::Transform),
        ("宠物", Section::Pet),
    ]
    .into_iter()
    .enumerate()
    {
        f.button(
            Rect::new(r.x + PAD + i as f32 * 60., r.y + 128., 57., ROW),
            name,
            Msg::Section(s),
            selected(s == section),
        );
    }
    match section {
        Section::Motion => motion(f, r, c),
        Section::Transform => transform(f, r, c),
        Section::Pet => pet(f, r, c),
    }
}
fn motion(f: &mut Frame, r: Rect, c: &Character) {
    let names = [
        "闲置动作",
        "奔跑",
        "蹑爪蹑掌（潜行）",
        "潜行（移动中）",
        "跳滚",
        "跳滚（后退）",
        "跳伞",
        "下落",
        "表情动作",
    ];
    for (i, (a, name)) in Action::ALL.into_iter().zip(names).enumerate() {
        f.button(
            Rect {
                h: 28.,
                ..row(r, 172. + i as f32 * 30.)
            },
            name,
            Msg::Preset(a),
            if a == c.animation.action {
                Tone::Primary
            } else {
                Tone::Plain
            },
        );
    }
    let Some(t) = c.animation.tracks.get(c.animation.control_track) else {
        return;
    };
    let duration = c.duration().max(0.001);
    f.slider(
        row(r, 446.),
        "进度",
        Field::Time,
        if t.looping {
            t.time.rem_euclid(duration)
        } else {
            t.time.min(duration)
        },
        0.,
        duration,
    );
    f.slider(row(r, 486.), "速度", Field::Speed, t.speed, 0., 4.);
    f.button(
        Rect {
            w: 86.,
            ..row(r, 536.)
        },
        if c.animation.paused {
            "播放"
        } else {
            "暂停"
        },
        Msg::Pause,
        Tone::Plain,
    );
    f.button(
        Rect::new(r.x + 104., r.y + 536., 86., ROW),
        "循环",
        Msg::Loop,
        selected(t.looping),
    );
}
fn transform(f: &mut Frame, r: Rect, c: &Character) {
    let p = &c.placement;
    for (i, (name, key, v, min, max)) in [
        ("左右", Field::X, p.position[0], -8.88, 8.88),
        ("远近", Field::Depth, p.position[1], -5., 4.5),
        (
            "离地高度",
            Field::Height,
            p.height - p.position[1],
            -5. - p.position[1],
            8. - p.position[1],
        ),
        ("大小", Field::Size, p.scale, 0.05, 3.),
        ("旋转", Field::Angle, p.rotation, -180., 180.),
        ("相对角度", Field::Target, p.target_angle, -180., 180.),
        ("阴影浓度", Field::Shadow, p.shadow_alpha, 0., 1.),
        ("等级", Field::Level, c.level as f32, 0., 999.),
    ]
    .into_iter()
    .enumerate()
    {
        f.slider(row(r, 170. + i as f32 * 40.), name, key, v, min, max);
    }
    f.button(
        row(r, 498.),
        "调整颜色",
        Msg::Dialog(Modal::Color),
        Tone::Plain,
    );
    f.button(
        row(r, 538.),
        "移除人物",
        Msg::Dialog(Modal::Delete),
        Tone::Accent,
    );
}
fn pet(f: &mut Frame, r: Rect, c: &Character) {
    let p = &c.placement;
    f.button(
        row(r, 180.),
        "宠物镜像",
        Msg::PetMirror,
        selected(!p.pet_face_right),
    );
    f.button(
        row(r, 226.),
        if p.pet_reference == ReferenceFrame::World {
            "位置固定在场景"
        } else {
            "跟随人物"
        },
        Msg::Reference,
        Tone::Plain,
    );
    f.slider(
        row(r, 280.),
        "左右",
        Field::PetX,
        p.pet_position[0],
        -12.,
        12.,
    );
    f.slider(
        row(r, 332.),
        "远近",
        Field::PetY,
        p.pet_position[1],
        -8.,
        8.,
    );
}
