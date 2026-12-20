use crate::{action::Action, controls::Controls};
use alloc::{collections::BTreeMap, format, string::String};
use mltg::{
    Brush, DrawCommand, Factory, Font, Rect, Result, TextAlignment, TextFormat, TextLayout,
};

mod diagram;
mod picker;
mod welcome;
use crate::theme::{Theme, rgb};
pub(super) struct Painter {
    theme: Theme,
    factory: Factory,
    font: TextFormat,
    cache: BTreeMap<String, TextLayout>,
    paper: Brush,
    panel: Brush,
    band: Brush,
    focus: Brush,
    ink: Brush,
    muted: Brush,
    accent: Brush,
    mint: Brush,
    control: Brush,
}

impl Painter {
    pub(super) fn theme(&self) -> Theme {
        self.theme
    }
    pub(super) fn new(factory: Factory, theme: Theme) -> Result<Self> {
        Ok(Self {
            theme,
            font: factory.create_text_format(
                Font::System("Meiryo"),
                15_f32,
                None,
                Some("ja-JP"),
            )?,
            paper: factory.create_solid_color_brush(rgb(theme.paper()))?,
            panel: factory.create_solid_color_brush(rgb(theme.panel()))?,
            band: factory.create_solid_color_brush(rgb(theme.band()))?,
            focus: factory.create_solid_color_brush(rgb(theme.focus()))?,
            ink: factory.create_solid_color_brush(rgb(theme.ink()))?,
            muted: factory.create_solid_color_brush(rgb(theme.muted()))?,
            accent: factory.create_solid_color_brush(rgb(theme.old()))?,
            control: factory.create_solid_color_brush(rgb(theme.control()))?,
            mint: factory.create_solid_color_brush(rgb(theme.new_side()))?,
            cache: BTreeMap::new(),
            factory,
        })
    }

    fn text(
        &mut self,
        cmd: &DrawCommand,
        at: (i32, i32),
        label: (&str, fn(&Self) -> &Brush),
    ) -> Result<()> {
        let (s, color) = label;
        if s.is_empty() {
            return Ok(());
        }
        if self.cache.len() > 320 {
            self.cache.clear()
        }
        if !self.cache.contains_key(s) {
            let layout =
                self.factory
                    .create_text_layout(s, &self.font, TextAlignment::Leading, None)?;
            self.cache.insert(s.into(), layout);
        }
        if let Some(layout) = self.cache.get(s) {
            cmd.fill(&layout.position((at.0 as f32, at.1 as f32)), color(self));
        }
        Ok(())
    }

    fn logo(&self, cmd: &DrawCommand) {
        for (a, b) in [
            ((20., 34.), (20., 14.)),
            ((20., 14.), (26., 14.)),
            ((26., 14.), (36., 34.)),
            ((36., 34.), (42., 34.)),
            ((42., 34.), (42., 14.)),
            ((20., 24.), (26., 24.)),
            ((36., 24.), (42., 24.)),
        ] {
            cmd.stroke(&mltg::line(a, b), &self.control, 2.5, None);
        }
    }
    pub(super) fn draw(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let w = state.width;
        let h = state.height;
        cmd.clear(rgb(self.theme.paper()));
        if state.preview.is_some() {
            return self.picker(cmd, state);
        }
        cmd.fill(&rect([0, 0, w, 48]), &self.band);
        cmd.fill(&rect([0, 48, w, 136]), &self.panel);
        let dh = state.diagram_height();

        cmd.fill(&rect([0, h - 34, w, 34]), &self.band);
        self.logo(cmd);
        self.text(cmd, (54, 13), ("NeNe Flow", |p| &p.control))?;
        let title = if w >= 780 {
            "BPMN 変更レビュー"
        } else {
            "比較・読取専用"
        };
        self.text(cmd, (146, 13), (title, |p| &p.ink))?;
        if w >= 780 {
            self.text(cmd, (w - 204, 13), ("読取専用", |p| &p.muted))?;
        }
        if state.welcome {
            for &action in state.actions() {
                self.button(cmd, state, action)?;
            }
            return self.welcome(cmd, state);
        }
        cmd.fill(&rect([0, 184 + dh, 194, h - 218 - dh]), &self.panel);
        self.text(cmd, (26, 201 + dh), ("変更表", |p| &p.ink))?;
        if let Some(data) = &state.diagrams {
            for (i, line) in data.summary.iter().enumerate() {
                self.text(cmd, (22, 232 + dh + i as i32 * 26), (line, |p| &p.muted))?;
            }
        } else if h - dh >= 510 {
            self.text(cmd, (26, 304 + dh), ("操作", |p| &p.muted))?;
            for (i, s) in [
                "Tab　移動",
                "Enter　決定",
                "Esc　中止",
                "← →　横移動",
                "Home　先頭",
            ]
            .iter()
            .enumerate()
            {
                self.text(cmd, (26, 334 + dh + 26 * i as i32), (s, |p| &p.muted))?;
            }
        }
        for &action in state.actions() {
            self.button(cmd, state, action)?;
        }
        if let Some(data) = &state.diagrams
            && dh > 0
        {
            self.diagrams(cmd, data, state)?;
        }
        self.report(cmd, state)?;
        self.status(cmd, state)
    }

    fn status(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let (w, h) = (state.width, state.height);
        if state.selection.count() > 0 {
            let index = format!("{} / {}", state.selection.number(), state.selection.count());
            self.text(cmd, (384, 13), (&index, |p| &p.ink))?;
            if w >= 980 {
                self.text(cmd, (572, 13), ("Shift+F8 前へ　F8 次へ", |p| &p.muted))?;
            }
        }
        self.text(
            cmd,
            (22, h - 28),
            (
                "旧版 / 新版　　式は未評価。文書全体の一致は判定しません。",
                |p| &p.muted,
            ),
        )?;
        let pos = format!("{} / {} 行", state.top + 1, state.lines.len());
        self.text(cmd, (w - 164, h - 28), (&pos, |p| &p.ink))
    }

    fn report(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let bar = crate::scroll_bar::ScrollBar::for_state(state);
        let count = bar.page();
        if let Some([track, thumb]) = bar.shapes() {
            cmd.fill(&rect(track), &self.panel);
            cmd.fill(
                &mltg::rounded_rect(rect(thumb), (5_f32, 5_f32)),
                &self.muted,
            );
        }
        cmd.push_clip(rect([
            210,
            194 + state.diagram_height(),
            state.width - 278,
            state.height - 232 - state.diagram_height(),
        ]));
        for (i, line) in state.lines.iter().skip(state.top).take(count).enumerate() {
            let fragment: String = line
                .chars()
                .skip(state.left)
                .take(state.width as usize / 4)
                .collect();
            let y = 202 + state.diagram_height() + 26 * i as i32;
            if state.selection.start() == Some(state.top + i) {
                cmd.fill(&rect([211, y - 2, state.width - 282, 25]), &self.focus);
                cmd.fill(&rect([211, y - 2, 3, 25]), &self.control);
            }
            if line.starts_with("   旧版") {
                self.text(cmd, (218, y), (&fragment, |p| &p.accent))?;
            } else if line.starts_with("   新版") {
                self.text(cmd, (218, y), (&fragment, |p| &p.mint))?;
            } else if state.selection.start() == Some(state.top + i) {
                self.text(cmd, (218, y), (&fragment, |p| &p.control))?;
            } else {
                self.text(cmd, (218, y), (&fragment, |p| &p.ink))?;
            }
        }
        cmd.pop_clip();
        Ok(())
    }

    fn checkbox(&self, cmd: &DrawCommand, state: &Controls, action: Action) {
        let [start, top, _, height] = action.bounds(state.width, state.height);
        let (x, y) = (start + 12, top + height / 2 - 7);
        let checked = if action == Action::Origin {
            state.confirmed
        } else {
            state.hidden
        };
        cmd.stroke(
            &mltg::rounded_rect(rect([x, y, 15, 15]), (3_f32, 3_f32)),
            &self.control,
            1.5,
            None,
        );
        if checked {
            let at = |a: i32, b: i32| ((x + a) as f32, (y + b) as f32);
            cmd.stroke(&mltg::line(at(3, 7), at(6, 11)), &self.control, 2., None);
            cmd.stroke(&mltg::line(at(6, 11), at(12, 4)), &self.control, 2., None);
        }
    }

    fn button_label(state: &Controls, action: Action) -> String {
        match action {
            Action::Themes => "テーマ".into(),
            Action::Base(i) => state.theme.with_base(i).base_name().into(),
            Action::Accent(i) => state.theme.with_accent(i).accent_name().into(),
            Action::Reset => "既定に戻す".into(),
            Action::Back => "キャンセル".into(),
            Action::Apply => "適用".into(),
            Action::Old => path_label("旧版", &state.old),
            Action::New => path_label("新版", &state.new),
            Action::Swap => "⇄".into(),
            Action::Origin => "同じ由来の版です".into(),
            Action::Filter => "配置を隠す".into(),
            Action::Compare => "比較する".into(),
            Action::Cancel => "中止".into(),
            Action::Up => "↑".into(),
            Action::Down => "↓".into(),
            Action::Previous => "前へ".into(),
            Action::Next => "次へ".into(),
        }
    }
    fn label_offset(&self, cmd: &DrawCommand, state: &Controls, action: Action) -> i32 {
        if matches!(
            action,
            Action::Apply | Action::Back | Action::Reset | Action::Themes
        ) {
            (action.bounds(state.width, state.height)[2]
                - Self::button_label(state, action).chars().count() as i32 * 15)
                / 2
        } else if matches!(action, Action::Origin | Action::Filter) {
            self.checkbox(cmd, state, action);
            38
        } else {
            11
        }
    }
    fn button(&mut self, cmd: &DrawCommand, state: &Controls, action: Action) -> Result<()> {
        let area = action.bounds(state.width, state.height);
        let [x, y, _, h] = area;
        let label = Self::button_label(state, action);
        let r = rect(area);
        let rounded = mltg::rounded_rect(r, (5_f32, 5_f32));
        if !state.enabled(action) {
            cmd.stroke(&rounded, &self.panel, 1., None);
            return self.text(cmd, (x + 11, y + h / 2 - 11), (&label, |p| &p.muted));
        }
        let primary = action == Action::Apply
            || action == Action::Compare
                && state.confirmed
                && !state.old.is_empty()
                && !state.new.is_empty();
        cmd.fill(
            &rounded,
            if primary {
                &self.control
            } else if action == state.focus || state.hover == Some(action) {
                &self.focus
            } else {
                &self.paper
            },
        );
        if state.is_pressed(action) {
            cmd.stroke(&rounded, &self.ink, 3., None);
        } else if action == state.focus {
            cmd.stroke(&rounded, &self.ink, 2., None);
        }
        cmd.push_clip(r);
        let offset = self.label_offset(cmd, state, action);
        let at = (x + offset, y + h / 2 - 11);
        if primary {
            self.text(cmd, at, (&label, |p| &p.paper))?
        } else if action == Action::New {
            self.text(cmd, at, (&label, |p| &p.mint))?
        } else if action == Action::Old {
            self.text(cmd, at, (&label, |p| &p.accent))?
        } else {
            self.text(cmd, at, (&label, |p| &p.ink))?
        }
        cmd.pop_clip();
        Ok(())
    }
}

fn rect([x, y, w, h]: [i32; 4]) -> Rect<f32> {
    Rect::new((x as f32, y as f32), (w as f32, h as f32))
}

fn path_label(side: &str, path: &str) -> String {
    if path.is_empty() {
        format!("＋　{side}を選択")
    } else {
        format!(
            "{side}　{}",
            path.rsplit(['/', '\\']).next().unwrap_or(path)
        )
    }
}
