use super::{Painter, rect, rgb};
use crate::{action::Action, controls::Controls};
use mltg::{DrawCommand, Result};

impl Painter {
    pub(super) fn picker(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let left = Action::drawer_left(state.width);
        let x = left + 18;
        let w = state.width - left;
        let h = state.height;
        cmd.fill(&rect([left, 0, w, h]), &self.panel);
        cmd.fill(&rect([left, 0, 1, h]), &self.muted);
        cmd.fill(&rect([left + 1, 0, w - 1, 40]), &self.band);
        self.text(cmd, (x, 10), ("テーマ", |p| &p.ink))?;
        self.text(cmd, (x + 78, 10), (&self.theme.title(), |p| &p.control))?;
        self.centered(
            cmd,
            [state.width - 126, 54, 76, 22],
            (&state.picker.position(), |p| &p.muted),
        )?;
        self.search_field(cmd, state);
        if state.picker.base(0).is_none() {
            self.text(cmd, (x, 106), ("一致するテーマがありません", |p| &p.muted))?;
        }
        self.text(cmd, (x, 305), ("アクセント", |p| &p.ink))?;
        self.text(
            cmd,
            (x + 92, 305),
            ("標準はテーマの色に合わせます", |p| &p.muted),
        )?;
        self.sample(cmd, x, (w - 36, h))?;
        if let Some(message) = state.theme_error {
            self.text(cmd, (x, h - 90), (message, |p| &p.accent))?;
        } else {
            self.text(
                cmd,
                (x, h - 90),
                (
                    "矢印でプレビュー　PgUp / PgDn で移動　Esc で取消",
                    |p| &p.muted,
                ),
            )?;
        }
        cmd.fill(&rect([left + 1, h - 60, w - 1, 60]), &self.band);
        for &action in state.actions() {
            if action == Action::Search {
                self.search_label(cmd, state)?;
            } else if matches!(action, Action::Base(_) | Action::Accent(_)) {
                self.swatch(cmd, state, action)?;
            } else {
                self.button(cmd, state, action)?;
            }
        }
        Ok(())
    }

    fn sample(&mut self, cmd: &DrawCommand, x: i32, (width, height): (i32, i32)) -> Result<()> {
        let extra = (height - 536).clamp(0, 145);
        let extra = if extra >= 76 { extra } else { 0 };
        cmd.fill(&rect([x, 380, width, 52 + extra]), &self.paper);
        cmd.fill(&rect([x, 380, 2, 52 + extra]), &self.control);
        self.text(cmd, (x + 12, 385), ("表示例　／　購買申請", |p| &p.ink))?;
        if extra > 0 {
            self.sample_diagram(cmd, (x + width / 2) as f32, (406 + extra / 2) as f32)?;
        }
        let y = 407 + extra;
        self.text(cmd, (x + 12, y), ("旧版　100万円以上", |p| &p.accent))?;
        self.text(cmd, (x + 165, y), ("→", |p| &p.muted))?;
        self.text(cmd, (x + 201, y), ("新版　50万円以上", |p| &p.mint))
    }

    fn sample_diagram(&self, cmd: &DrawCommand, x: f32, y: f32) -> Result<()> {
        use flow_domain::NodeKind;
        for (a, b) in [(-159., -116.), (-24., 24.), (116., 159.)] {
            let (from, to) = ((x + a, y), (x + b, y));
            cmd.stroke(&mltg::line(from, to), &self.muted, 1.5, None);
            super::diagram::arrow(cmd, &self.muted, from, to);
        }
        for (cx, kind) in [(-172., NodeKind::Start), (172., NodeKind::End)] {
            self.node(
                cmd,
                ((x + cx - 13., y - 13.), (x + cx + 13., y + 13.)),
                (crate::node_symbol::NodeSymbol::plain(kind), "", &self.muted),
            )?;
        }
        for (cx, name, stroke) in [
            (-70., "申請する", &self.muted),
            (70., "部長承認", &self.control),
        ] {
            self.node(
                cmd,
                ((x + cx - 46., y - 25.), (x + cx + 46., y + 25.)),
                (
                    crate::node_symbol::NodeSymbol::plain(NodeKind::Task),
                    name,
                    stroke,
                ),
            )?;
        }
        Ok(())
    }

    fn search_field(&self, cmd: &DrawCommand, state: &Controls) {
        let field = rect(Action::Search.bounds(state.width, state.height));
        cmd.fill(&field, &self.paper);
        cmd.stroke(
            &field,
            if state.focus == Action::Search {
                &self.control
            } else {
                &self.muted
            },
            1.,
            None,
        );
    }
    fn search_label(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let [x, y, w, h] = Action::Search.bounds(state.width, state.height);
        if state.picker.query.is_empty() {
            self.text(cmd, (x + 8, y + 4), ("テーマ名で検索", |p| &p.muted))
        } else {
            let layout = self.factory.create_text_layout(
                &state.picker.query,
                &self.font,
                mltg::TextAlignment::Leading,
                None,
            )?;
            let width = layout.size().width;
            let left = (x as f32 + 8.).min((x + w - 6) as f32 - width);
            cmd.push_clip(rect([x + 3, y, w - 5, h]));
            cmd.fill(&layout.position((left, (y + 4) as f32)), &self.ink);
            if state.focus == Action::Search {
                cmd.fill(
                    &rect([(left + width) as i32 + 1, y + 5, 1, 18]),
                    &self.control,
                );
            }
            cmd.pop_clip();
            Ok(())
        }
    }
    fn swatch(&mut self, cmd: &DrawCommand, state: &Controls, action: Action) -> Result<()> {
        let area = action.bounds(state.width, state.height);
        let [x, y, w, h] = area;
        let (theme, color) = if let Action::Base(i) = action {
            let Some(base) = state.picker.base(i) else {
                return Ok(());
            };
            let t = self.theme.with_base(base);
            (t, t.paper())
        } else if let Action::Accent(i) = action {
            let t = self.theme.with_accent(i);
            (t, t.control())
        } else {
            return Ok(());
        };
        let chip = rect(area);
        let selected = self.theme == theme;
        cmd.fill(
            &chip,
            if selected || state.hover == Some(action) {
                &self.focus
            } else {
                &self.panel
            },
        );
        let fill = self.factory.create_solid_color_brush(rgb(color))?;
        let sample = rect([x + 3, y + 7, 14, 14]);
        cmd.fill(&sample, &fill);
        cmd.stroke(&sample, &self.muted, 1., None);
        if matches!(action, Action::Base(_)) && !selected {
            let tone = self
                .factory
                .create_solid_color_brush(rgb(theme.with_accent(0).control()))?;
            cmd.fill(&rect([x + 6, y + 15, 8, 3]), &tone);
        }
        if selected {
            cmd.fill(&rect([x, y + h - 2, w, 2]), &self.control);
            let mark = if matches!(action, Action::Base(_)) {
                &self.ink
            } else {
                &self.paper
            };
            let point = |a: i32, b: i32| ((x + a) as f32, (y + b) as f32);
            cmd.stroke(&mltg::line(point(5, 14), point(9, 17)), mark, 2., None);
            cmd.stroke(&mltg::line(point(9, 17), point(15, 11)), mark, 2., None);
        }
        if state.focus == action || state.is_pressed(action) {
            cmd.stroke(&rect([x - 1, y - 1, w + 2, h + 2]), &self.ink, 1., None);
        }
        self.text(
            cmd,
            (x + 24, y + 4),
            (&Self::button_label(state, action), |p| &p.ink),
        )
    }
}
