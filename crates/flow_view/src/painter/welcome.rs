use super::{Painter, rect};
use crate::controls::Controls;
use mltg::{DrawCommand, Font, Result, TextAlignment};

impl Painter {
    pub(super) fn welcome(&mut self, cmd: &DrawCommand, state: &Controls) -> Result<()> {
        let x = state.width / 2;
        let y = (state.height + 150) / 2 - 42;
        self.files(cmd, x, y)?;
        let font =
            self.factory
                .create_text_format(Font::System("Meiryo"), 23_f32, None, Some("ja-JP"))?;
        let title = self.factory.create_text_layout(
            "新旧の BPMN をここにドロップ",
            &font,
            TextAlignment::Leading,
            None,
        )?;
        cmd.fill(
            &title.position((x as f32 - title.size().width / 2., (y + 58) as f32)),
            &self.ink,
        );
        self.text(
            cmd,
            (x - 205, y + 108),
            (
                "上の欄をクリックしても選べます。  .bpmn  /  .xml",
                |p| &p.muted,
            ),
        )?;
        self.text(
            cmd,
            (x - 236, y + 137),
            (
                "2 件は受け取った順に旧版・新版へ仮指定。⇄ で入替できます。",
                |p| &p.muted,
            ),
        )?;
        self.text(
            cmd,
            (24, state.height - 29),
            ("読取専用　　条件式は実行しません。", |p| {
                &p.muted
            }),
        )?;
        self.text(
            cmd,
            (state.width - 244, state.height - 29),
            ("Tab　移動　　 Enter　選択", |p| &p.muted),
        )
    }
    fn files(&mut self, cmd: &DrawCommand, x: i32, y: i32) -> Result<()> {
        self.document(cmd, (x - 150, y - 55), &self.accent);
        self.document(cmd, (x + 66, y - 55), &self.mint);
        for step in -6..=6 {
            cmd.fill(&rect([x + step * 10, y - 10, 4, 2]), &self.muted);
        }
        let diamond = rect([x - 27, y - 36, 54, 54]);
        cmd.fill(&diamond, &self.paper);
        for ((a, b), (c, d)) in [
            ((0, -26), (26, 0)),
            ((26, 0), (0, 26)),
            ((0, 26), (-26, 0)),
            ((-26, 0), (0, -26)),
        ] {
            cmd.stroke(
                &mltg::line(
                    ((x + a) as f32, (y + b - 9) as f32),
                    ((x + c) as f32, (y + d - 9) as f32),
                ),
                &self.muted,
                2.,
                None,
            );
        }
        self.text(cmd, (x - 8, y - 22), ("⇄", |p| &p.ink))?;
        Ok(())
    }
    fn document(&self, cmd: &DrawCommand, (x, y): (i32, i32), ink: &mltg::Brush) {
        let area = mltg::rounded_rect(rect([x, y, 84, 92]), (9_f32, 9_f32));
        cmd.fill(&area, &self.panel);
        cmd.stroke(&area, ink, 2., None);
        for (a, b, w, h) in [
            (15, 20, 31, 2),
            (15, 28, 18, 2),
            (17, 50, 30, 2),
            (46, 50, 2, 22),
            (46, 70, 10, 2),
        ] {
            cmd.fill(&rect([x + a, y + b, w, h]), ink);
        }
        cmd.stroke(
            &mltg::rounded_rect(rect([x + 10, y + 46, 10, 10]), (5_f32, 5_f32)),
            ink,
            2.,
            None,
        );
        cmd.stroke(&rect([x + 56, y + 63, 14, 14]), ink, 2., None);
    }
}
