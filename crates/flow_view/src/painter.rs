use crate::{action::Action, controls::Controls};
use alloc::{collections::BTreeMap, format, string::String};
use mltg::{
    Brush, DrawCommand, Factory, Font, Rect, Result, TextAlignment, TextFormat, TextLayout,
};

mod diagram;
mod editor;
mod guides;
mod library;
mod maintenance;
mod modal;
mod picker;
mod welcome;
use crate::theme::{Theme, rgb};
pub(super) struct Painter {
    theme: Theme,
    tab_title: (String, String),
    factory: Factory,
    font: TextFormat,
    heading: TextFormat,
    task: TextFormat,
    small_task: TextFormat,
    group_dash: mltg::StrokeStyle,
    association_dash: mltg::StrokeStyle,
    message_dash: mltg::StrokeStyle,
    rule: Brush,
    shade: Brush,
    cache: BTreeMap<String, TextLayout>,
    route_cache: core::cell::RefCell<BTreeMap<String, alloc::rc::Rc<TextLayout>>>,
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
    fn dashed(factory: &Factory, pattern: &[f32]) -> Result<mltg::StrokeStyle> {
        factory.create_stroke_style(&mltg::StrokeStyleProperties {
            dash: Some(mltg::Dash {
                style: mltg::DashStyle::Custom(pattern),
                ..Default::default()
            }),
            ..Default::default()
        })
    }

    pub(super) fn new(factory: Factory, theme: Theme) -> Result<Self> {
        Ok(Self {
            theme,
            tab_title: (String::new(), String::new()),
            group_dash: Self::dashed(&factory, &[7., 2.5, 1., 2.5])?,
            association_dash: Self::dashed(&factory, &[1., 2.5])?,
            message_dash: Self::dashed(&factory, &[5., 3.])?,
            font: factory.create_text_format(
                Font::System("Yu Gothic UI"),
                13_f32,
                None,
                Some("ja-JP"),
            )?,
            heading: factory.create_text_format(
                Font::System("Yu Gothic UI"),
                12_f32,
                Some(&mltg::TextStyle {
                    weight: mltg::FontWeight::SemiBold,
                    ..Default::default()
                }),
                Some("ja-JP"),
            )?,
            task: factory.create_text_format(
                Font::System("Yu Gothic UI"),
                14_f32,
                Some(&mltg::TextStyle {
                    weight: mltg::FontWeight::Medium,
                    ..Default::default()
                }),
                Some("ja-JP"),
            )?,
            small_task: factory.create_text_format(
                Font::System("Yu Gothic UI"),
                10_f32,
                None,
                Some("ja-JP"),
            )?,
            rule: factory.create_solid_color_brush({
                let (r, g, b, _) = rgb(theme.muted());
                (r, g, b, 0.26_f32)
            })?,
            shade: factory.create_solid_color_brush((0_f32, 0_f32, 0_f32, 0.4_f32))?,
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
            route_cache: Default::default(),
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

    fn caption(&self, cmd: &DrawCommand, (x, y): (i32, i32), text: &str) -> Result<()> {
        let layout =
            self.factory
                .create_text_layout(text, &self.heading, TextAlignment::Leading, None)?;
        cmd.fill(&layout.position((x as f32, y as f32)), &self.muted);
        Ok(())
    }
    fn centered(
        &self,
        cmd: &DrawCommand,
        [x, y, w, h]: [i32; 4],
        (text, color): (&str, fn(&Self) -> &Brush),
    ) -> Result<()> {
        let layout = self.factory.create_text_layout(
            text,
            &self.font,
            TextAlignment::Center,
            Some((w as f32, h as f32).into()),
        )?;
        cmd.push_clip(rect([x, y, w, h]));
        cmd.fill(&layout.position((x as f32, y as f32)), color(self));
        cmd.pop_clip();
        Ok(())
    }

    fn logo(&self, cmd: &DrawCommand) {
        for (a, b) in [
            ((12., 25.), (12., 9.)),
            ((12., 9.), (17., 9.)),
            ((17., 9.), (25., 25.)),
            ((25., 25.), (30., 25.)),
            ((30., 25.), (30., 9.)),
            ((12., 17.), (17., 17.)),
            ((25., 17.), (30., 17.)),
        ] {
            cmd.stroke(&mltg::line(a, b), &self.control, 2., None);
        }
    }
    pub(super) fn draw(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        cmd.clear(rgb(self.theme.paper()));
        if state.preview.is_none() || Action::drawer_left(state.width) > 0 {
            self.content(cmd, state)?;
        }
        if state.preview.is_some() {
            self.picker(cmd, state)?;
        }
        if let Some(modal) = &state.modal {
            self.modal(cmd, state, modal)?;
        }
        Ok(())
    }
    fn content(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        if let Some(editor) = state.editor.as_ref().filter(|e| e.active) {
            return self.editor(cmd, state, editor);
        }
        let (w, h) = (state.width, state.height);
        cmd.fill(&rect([0, 0, w, 34]), &self.band);
        cmd.fill(&rect([0, 34, w, Controls::TOOL_BOTTOM - 34]), &self.panel);
        let dh = state.diagram_height();

        cmd.fill(
            &rect([0, h - Controls::STATUS_HEIGHT, w, Controls::STATUS_HEIGHT]),
            &self.band,
        );
        self.logo(cmd);
        self.text(cmd, (39, 7), ("NeNe Flow", |p| &p.control))?;
        let title = if w >= 780 {
            "BPMN 変更レビュー"
        } else {
            "比較・読取専用"
        };
        self.text(cmd, (122, 7), (title, |p| &p.ink))?;

        if state.welcome {
            for &action in state.review_actions() {
                self.button(cmd, state, action)?;
            }
            return self.welcome(cmd, state);
        }
        self.summary(cmd, state)?;
        for &action in state.review_actions() {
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

    fn summary(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let (h, dh) = (state.height, state.diagram_height());
        let top = Controls::TOOL_BOTTOM + dh;
        cmd.fill(
            &rect([0, top, 164, h - top - Controls::STATUS_HEIGHT]),
            &self.panel,
        );
        self.text(cmd, (12, top + 6), ("変更表", |p| &p.ink))?;
        if let Some(data) = &state.diagrams {
            for (i, line) in data.summary.iter().enumerate() {
                self.text(
                    cmd,
                    (12, top + 32 + i as i32 * Controls::LINE_HEIGHT),
                    (line, |p| &p.muted),
                )?;
            }
        } else if h - dh >= 510 {
            self.text(cmd, (12, top + 52), ("操作", |p| &p.muted))?;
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
                self.text(
                    cmd,
                    (12, top + 76 + Controls::LINE_HEIGHT * i as i32),
                    (s, |p| &p.muted),
                )?;
            }
        }
        Ok(())
    }
    fn status(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let (w, h) = (state.width, state.height);
        if state.selection.count() > 0 {
            let index = format!("{} / {}", state.selection.number(), state.selection.count());
            self.text(cmd, (326, 7), (&index, |p| &p.ink))?;
            if w >= 876 {
                self.text(cmd, (488, 7), ("Shift+F8 前へ　F8 次へ", |p| &p.muted))?;
            }
        }
        self.text(
            cmd,
            (12, h - 24),
            (
                "旧版 / 新版　　式は未評価。文書全体の一致は判定しません。",
                |p| &p.muted,
            ),
        )?;
        let pos = format!("{} / {} 行", state.top + 1, state.lines.len());
        self.text(cmd, (w - 142, h - 24), (&pos, |p| &p.ink))
    }

    fn report(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let bar = crate::scroll_bar::ScrollBar::for_state(state);
        let count = bar.page();
        if let Some([track, thumb]) = bar.shapes() {
            cmd.fill(&rect(track), &self.panel);
            cmd.fill(
                &mltg::rounded_rect(rect(thumb), (2_f32, 2_f32)),
                &self.muted,
            );
        }
        let bounds = state.report_bounds();
        let [x, top, width, _] = bounds;
        cmd.push_clip(rect(bounds));
        for (i, line) in state.lines.iter().skip(state.top).take(count).enumerate() {
            let fragment: String = line
                .chars()
                .skip(state.left)
                .take(state.width as usize / 4)
                .collect();
            let y = top + 1 + Controls::LINE_HEIGHT * i as i32;
            if state.selection.start() == Some(state.top + i) {
                cmd.fill(&rect([x, y - 1, width, Controls::LINE_HEIGHT]), &self.focus);
                cmd.fill(&rect([x, y - 1, 2, Controls::LINE_HEIGHT]), &self.control);
            }
            if line.starts_with("   旧版") {
                self.text(cmd, (x + 6, y), (&fragment, |p| &p.accent))?;
            } else if line.starts_with("   新版") {
                self.text(cmd, (x + 6, y), (&fragment, |p| &p.mint))?;
            } else if state.selection.start() == Some(state.top + i) {
                self.text(cmd, (x + 6, y), (&fragment, |p| &p.control))?;
            } else {
                self.text(cmd, (x + 6, y), (&fragment, |p| &p.ink))?;
            }
        }
        cmd.pop_clip();
        Ok(())
    }

    fn checkbox(&self, cmd: &DrawCommand, state: &Controls, action: Action) {
        let [start, top, _, height] = action.bounds(state.width, state.height);
        let (x, y) = (start + 5, top + height / 2 - 7);
        let checked = if action == Action::Origin {
            state.confirmed
        } else {
            state.hidden
        };
        cmd.stroke(
            &mltg::rounded_rect(rect([x, y, 15, 15]), (1_f32, 1_f32)),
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
            Action::Draw(tool) => tool.label(state.text()).into(),
            Action::Keep
            | Action::ListRow(_)
            | Action::IoTab(_)
            | Action::Set(_)
            | Action::AddReference
            | Action::IoLocate
            | Action::IoLinks
            | Action::IoDelete
            | Action::Properties
            | Action::IoDetails
            | Action::ListPage(_)
            | Action::StoreDelete
            | Action::StoreSetting(_)
            | Action::BooleanChoice(_)
            | Action::Field
            | Action::Dismiss
            | Action::Accept => String::new(),
            Action::Resume if state.prior_files.is_some() => "一覧に戻る".into(),
            Action::Resume => "作図に戻る".into(),
            Action::Themes => state.text().themes.into(),
            Action::Base(i) => state.picker.label(i).into(),
            Action::Search => state.picker.query.clone(),
            Action::ClearSearch => "×".into(),
            Action::PageBack => "←".into(),
            Action::PageNext => "→".into(),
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
            Action::Apply
                | Action::PageBack
                | Action::ClearSearch
                | Action::PageNext
                | Action::Back
                | Action::Reset
                | Action::Next
                | Action::Previous
                | Action::Compare
                | Action::Cancel
                | Action::Up
                | Action::Down
                | Action::Swap
        ) {
            (action.bounds(state.width, state.height)[2]
                - Self::button_label(state, action).chars().count() as i32 * 13)
                / 2
        } else if matches!(action, Action::Origin | Action::Filter) {
            self.checkbox(cmd, state, action);
            26
        } else {
            7
        }
    }
    fn button(&mut self, cmd: &DrawCommand, state: &Controls, action: Action) -> Result<()> {
        let area = action.bounds(state.width, state.height);
        let [x, y, _, h] = area;
        let label = Self::button_label(state, action);
        let r = rect(area);
        let rounded = mltg::rounded_rect(r, (2_f32, 2_f32));
        if !state.available(action) {
            cmd.stroke(&rounded, &self.panel, 1., None);
            return self.text(cmd, (x + 12, y + h / 2 - 10), (&label, |p| &p.muted));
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
            } else if matches!(
                action,
                Action::Origin
                    | Action::Filter
                    | Action::Swap
                    | Action::Cancel
                    | Action::Reset
                    | Action::Back
            ) {
                &self.panel
            } else {
                &self.paper
            },
        );
        if state.is_pressed(action) {
            cmd.stroke(&rounded, &self.ink, 3., None);
        } else if action == state.focus {
            cmd.stroke(&rounded, &self.ink, 1., None);
        }
        if action == Action::Themes {
            return self.centered(cmd, area, (&label, |p| &p.ink));
        }
        cmd.push_clip(r);
        let offset = self.label_offset(cmd, state, action);
        let at = (x + offset, y + h / 2 - 10);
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
