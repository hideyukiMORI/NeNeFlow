use super::{Painter, rect, rgb};
use crate::{action::Action, controls::Controls};
use mltg::{DrawCommand, Result};

impl Painter {
    pub(super) fn picker(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let x = state.width / 2 - 312;
        let y = state.height / 2;
        cmd.fill(&rect([0, y - 254, state.width, 60]), &self.band);
        self.text(cmd, (x, y - 235), ("テーマ", |p| &p.ink))?;
        self.text(
            cmd,
            (x + 100, y - 235),
            (&self.theme.title(), |p| &p.control),
        )?;
        self.text(cmd, (x + 463, y - 235), ("旧版", |p| &p.accent))?;
        self.text(cmd, (x + 525, y - 235), ("→", |p| &p.muted))?;
        self.text(cmd, (x + 574, y - 235), ("新版", |p| &p.mint))?;
        self.text(cmd, (x, y - 181), ("ベース", |p| &p.ink))?;
        self.text(
            cmd,
            (x + 277, y - 181),
            ("矢印で移動　Enter で選択　Esc で戻る", |p| {
                &p.muted
            }),
        )?;
        self.text(cmd, (x, y + 93), ("アクセント", |p| &p.ink))?;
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
        let chip = mltg::rounded_rect(rect(area), (6., 6.));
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
        let sample = mltg::rounded_rect(rect([x + 8, y + 10, 19, 19]), (4., 4.));
        cmd.fill(&sample, &fill);
        cmd.stroke(&sample, &self.muted, 1., None);
        if selected {
            cmd.stroke(&chip, &self.control, 2., None);
            let mark = if matches!(action, Action::Base(_)) {
                &self.ink
            } else {
                &self.paper
            };
            let point = |a: i32, b: i32| ((x + a) as f32, (y + b) as f32);
            cmd.stroke(&mltg::line(point(12, 19), point(16, 23)), mark, 2., None);
            cmd.stroke(&mltg::line(point(16, 23), point(23, 15)), mark, 2., None);
        }
        if state.focus == action || state.is_pressed(action) {
            cmd.stroke(
                &mltg::rounded_rect(rect([x - 3, y - 3, w + 6, h + 6]), (8., 8.)),
                &self.ink,
                1.,
                None,
            );
        }
        self.text(
            cmd,
            (x + 32, y + 9),
            (&Self::button_label(state, action), |p| &p.ink),
        )
    }
}
