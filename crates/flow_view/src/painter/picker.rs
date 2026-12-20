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
        self.text(
            cmd,
            (state.width - 216, 10),
            (&self.theme.title(), |p| &p.control),
        )?;
        self.text(cmd, (x, 46), ("画面の配色を選択", |p| &p.muted))?;
        self.text(cmd, (x, 75), ("ベース", |p| &p.ink))?;
        self.text(cmd, (x + 70, 75), ("ダーク 15　/　ライト 10", |p| &p.muted))?;
        self.text(cmd, (x, 267), ("アクセント", |p| &p.ink))?;
        cmd.fill(&rect([x, 340, w - 36, 60]), &self.paper);
        cmd.fill(&rect([x, 340, 2, 60]), &self.control);
        self.text(
            cmd,
            (x + 12, 347),
            ("表示例　/　購買申請の承認条件", |p| &p.ink),
        )?;
        self.text(cmd, (x + 12, 372), ("旧版　100万円以上", |p| &p.accent))?;
        self.text(cmd, (x + 156, 372), ("→", |p| &p.muted))?;
        self.text(cmd, (x + 194, 372), ("新版　50万円以上", |p| &p.mint))?;
        self.text(
            cmd,
            (x, h - 89),
            ("矢印で移動　Enter で選択　Esc で戻る", |p| {
                &p.muted
            }),
        )?;
        cmd.fill(&rect([left + 1, h - 60, w - 1, 60]), &self.band);
        for &action in state.actions() {
            if matches!(action, Action::Base(_) | Action::Accent(_)) {
                self.swatch(cmd, state, action)?;
            } else {
                self.button(cmd, state, action)?;
            }
        }
        Ok(())
    }

    fn swatch(&mut self, cmd: &DrawCommand, state: &Controls, action: Action) -> Result<()> {
        let area = action.bounds(state.width, state.height);
        let [x, y, w, h] = area;
        let (theme, color) = if let Action::Base(i) = action {
            let t = self.theme.with_base(i);
            (t, t.panel())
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
            (x + 20, y + 4),
            (&Self::button_label(state, action), |p| &p.ink),
        )
    }
}
