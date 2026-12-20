use super::{Painter, rect};
use crate::{
    editor::Editor,
    library::maintenance::{date, owner, status},
};
use alloc::format;
use mltg::{DrawCommand, Result};

fn columns(w: i32, records: bool) -> [(i32, &'static str); 7] {
    if records {
        [
            (24, "対象版"),
            (106, "確認日"),
            (220, "担当"),
            (w / 2, "確認結果"),
            (w - 116, "次回予定"),
            (w - 12, ""),
            (w - 12, ""),
        ]
    } else {
        [
            (24, "番号"),
            (82, "業務名"),
            (w - 450, "対象版"),
            (w - 380, "担当"),
            (w - 265, "見直し期限"),
            (w - 166, "期限状況"),
            (w - 86, "確認"),
        ]
    }
}
impl Painter {
    pub(super) fn maintenance_header(
        &mut self,
        cmd: &DrawCommand,
        e: &Editor,
        w: i32,
    ) -> Result<()> {
        let Some(day) = e.sheet.today else {
            return Ok(());
        };
        let title = if e.library.in_records() {
            let Some(b) = e.library.chosen(&e.sheet) else {
                return Ok(());
            };
            format!(
                "業務 {:04}　{}　／　現行 第{}版",
                b.id().number(),
                b.name(),
                b.revision().number()
            )
        } else {
            let count = e.library.check_count;
            let filter = if e.library.query.is_empty() {
                "すべて"
            } else {
                &e.library.query
            };
            format!("基準日　{day}　　　要確認　{count} 件　　　担当　{filter}")
        };
        cmd.push_clip(rect([20, 39, w - 160, 32]));
        self.text(cmd, (20, 45), (&title, |p| &p.ink))?;
        cmd.pop_clip();
        Ok(())
    }
    pub(super) fn maintenance_columns(
        &mut self,
        cmd: &DrawCommand,
        w: i32,
        records: bool,
    ) -> Result<()> {
        for (x, label) in columns(w, records) {
            if !label.is_empty() {
                self.caption(cmd, (x, 112), label)?;
            }
        }
        Ok(())
    }
    pub(super) fn maintenance_row(
        &mut self,
        cmd: &DrawCommand,
        e: &Editor,
        (w, y, i): (i32, i32, usize),
    ) -> Result<()> {
        let (Some(b), Some(day)) = (e.library.row(&e.sheet, i), e.sheet.today) else {
            return Ok(());
        };
        let plan = b.maintenance();
        let (check, due) = status(plan, day);
        let values = if let Some((rev, r)) = e.library.record(&e.sheet, i) {
            alloc::vec![
                format!("第{}版", rev.number()),
                format!("{}", r.day()),
                owner(r.owner()).into(),
                r.result().into(),
                date(r.next())
            ]
        } else {
            alloc::vec![
                format!("{:04}", b.id().number()),
                b.name().into(),
                format!("第{}版", b.revision().number()),
                owner(plan.owner()).into(),
                date(plan.due()),
                due.into(),
                check.into(),
            ]
        };
        let cols = columns(w, e.library.in_records());
        for (n, value) in values.iter().enumerate() {
            if value.is_empty() {
                continue;
            }
            let x = cols[n].0;
            let end = cols.get(n + 1).map_or(w - 12, |c| c.0);
            cmd.push_clip(rect([x, y, end - x - 6, 24]));
            self.text(
                cmd,
                (x, y + 2),
                (
                    value,
                    if n == 6 && plan.needs_check(day) {
                        |p| &p.control
                    } else if n == 6 {
                        |p| &p.mint
                    } else if n == 5 && plan.due().is_some_and(|d| d <= day) {
                        |p| &p.accent
                    } else if n == 0 || n == 5 {
                        |p| &p.muted
                    } else {
                        |p| &p.ink
                    },
                ),
            )?;
            cmd.pop_clip();
        }
        Ok(())
    }
    pub(super) fn maintenance_detail(
        &mut self,
        cmd: &DrawCommand,
        e: &Editor,
        (w, h): (i32, i32),
    ) -> Result<()> {
        let Some(b) = e.library.chosen(&e.sheet) else {
            return Ok(());
        };
        let (y, title, body) = if let Some((rev, r)) = e.library.record(&e.sheet, e.library.index())
        {
            let line = self.factory.create_text_layout(
                r.result(),
                &self.font,
                mltg::TextAlignment::Leading,
                None,
            )?;
            if line.size().width <= (w - 122 - w / 2) as f32 {
                return Ok(());
            }
            (
                (h - 188).max(262),
                format!("第{}版　 {}　 {}", rev.number(), r.day(), owner(r.owner())),
                r.result(),
            )
        } else if h >= 572 {
            let plan = b.maintenance();
            let label = format!(
                "業務 {:04}　 第{}版　 担当　{}",
                b.id().number(),
                b.revision().number(),
                owner(plan.owner())
            );
            if let Some(r) = plan.records().last() {
                (
                    h - 188,
                    format!("直近の確認　 {}　　 {label}", r.day()),
                    r.result(),
                )
            } else {
                (h - 188, label, "この版にはまだ確認記録がありません")
            }
        } else {
            return Ok(());
        };
        let mut layout = self.factory.create_text_layout(
            body,
            &self.font,
            mltg::TextAlignment::Leading,
            Some(((w - 48) as f32, 72_f32).into()),
        )?;
        layout.reset_size();
        let height = (layout.size().height.ceil() as i32).clamp(22, 72);
        layout.set_size(((w - 48) as f32, height as f32));
        let y = y + 72 - height;
        cmd.fill(&rect([12, y, w - 24, height + 30]), &self.panel);
        cmd.push_clip(rect([24, y + 6, w - 48, 22]));
        self.caption(cmd, (24, y + 6), &title)?;
        cmd.pop_clip();
        cmd.push_clip(rect([24, y + 28, w - 48, height]));
        cmd.fill(&layout.position((24_f32, (y + 28) as f32)), &self.ink);
        cmd.pop_clip();
        Ok(())
    }
}
