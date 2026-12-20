use super::{Painter, rect};
use crate::{
    action::Action, book_tool::BookTool as B, controls::Controls, editor::Editor,
    library::draft_label, tool::Tool,
};
use alloc::format;
use mltg::{DrawCommand, Result};

impl Painter {
    pub(super) fn library(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let (w, h) = (s.width, s.height);
        cmd.fill(&rect([0, 0, w, 36]), &self.band);
        cmd.fill(&rect([0, 36, w, 38]), &self.panel);
        cmd.fill(&rect([0, h - 52, w, 52]), &self.band);
        self.logo(cmd);
        self.library_heading(cmd, e, w)?;
        let n = e.library.count();
        for &action in e.library.actions() {
            if let Action::Draw(Tool::Book(B::Row(i))) = action {
                self.business_row(cmd, s, (e, i))?;
            } else {
                self.book_button(cmd, s, action)?;
            }
        }
        if n == 0 {
            let msg = if e.sheet.book.is_none() {
                "「新規台帳」または「台帳を開く」から始めます"
            } else if !e.library.query.is_empty() {
                "該当する業務がありません。検索欄を空にして全件表示できます"
            } else if e.library.maintenance {
                "業務一覧で業務を登録してください"
            } else {
                "作図した業務を「この図を初版登録」で追加できます"
            };
            self.centered(cmd, [12, 162, w - 24, 40], (msg, |p| &p.muted))?;
        }
        if e.library.maintenance {
            self.maintenance_detail(cmd, e, (w, h))?;
        } else {
            self.long_reason(cmd, e, w)?;
        }
        self.book_detail(cmd, s, e)
    }
    fn library_heading(&mut self, cmd: &DrawCommand, e: &Editor, w: i32) -> Result<()> {
        let history = e.library.in_history();
        let title = if e.library.in_records() {
            "確認履歴"
        } else if e.library.maintenance {
            "見直し一覧"
        } else if history {
            "版履歴"
        } else {
            "業務一覧"
        };
        self.text(cmd, (39, 7), (title, |p| &p.ink))?;
        let path = e.sheet.book.as_deref().unwrap_or("台帳を選択してください");
        cmd.push_clip(rect([134, 0, w - 374, 36]));
        let title = path.rsplit(['\\', '/']).next().unwrap_or(path);
        if w >= 760 || e.library.query.is_empty() || e.library.in_history() || e.library.maintenance
        {
            self.text(cmd, (134, 7), (title, |p| &p.muted))?;
        }
        cmd.pop_clip();
        if e.library.maintenance {
            self.maintenance_header(cmd, e, w)?;
        } else {
            self.book_header(cmd, e, w)?;
        }
        let n = e.library.count();
        let page = format!(
            "{} 件　　 {} / {} ページ",
            n,
            e.library.page() + 1,
            n.div_ceil(e.library.page_size()).max(1)
        );
        self.caption(cmd, (18, 81), &page)?;
        cmd.fill(&rect([12, 108, w - 24, 27]), &self.panel);
        if e.library.maintenance {
            self.maintenance_columns(cmd, w, e.library.in_records())?;
        } else {
            self.columns(cmd, w, history)?;
        }

        Ok(())
    }
    fn long_reason(&mut self, cmd: &DrawCommand, e: &Editor, w: i32) -> Result<()> {
        let Some(v) = e.library.selected_version(&e.sheet) else {
            return Ok(());
        };
        let text = self.factory.create_text_layout(
            v.reason(),
            &self.font,
            mltg::TextAlignment::Leading,
            None,
        )?;
        if text.size().width <= (w - 340) as f32 {
            return Ok(());
        }
        let y = 136 + B::HISTORY_ROWS as i32 * 24 + 6;
        let wrapped = self.factory.create_text_layout(
            v.reason(),
            &self.font,
            mltg::TextAlignment::Leading,
            Some(((w - 48) as f32, 88_f32).into()),
        )?;
        cmd.fill(&rect([12, y, w - 24, 96]), &self.panel);
        cmd.push_clip(rect([24, y + 4, w - 48, 88]));
        cmd.fill(&wrapped.position((24_f32, (y + 4) as f32)), &self.ink);
        cmd.pop_clip();
        Ok(())
    }
    fn columns(&mut self, cmd: &DrawCommand, w: i32, history: bool) -> Result<()> {
        let columns: &[(i32, &str)] = if history {
            &[
                (24, "版番号"),
                (116, "改訂理由"),
                (w - 210, "区分"),
                (w - 94, "工程数"),
            ]
        } else {
            &[
                (24, "業務番号"),
                (116, "業務名"),
                (w - 315, "現行版"),
                (w - 211, "作業状況"),
                (w - 94, "工程数"),
            ]
        };
        for &(x, title) in columns {
            self.caption(cmd, (x, 112), title)?;
        }
        Ok(())
    }
    fn book_header(&mut self, cmd: &DrawCommand, e: &Editor, w: i32) -> Result<()> {
        if e.library.in_history()
            && let Some(b) = e.library.chosen(&e.sheet)
        {
            cmd.push_clip(rect([20, 39, w - 40, 32]));
            self.text(
                cmd,
                (20, 45),
                (
                    &format!(
                        "業務 {:04}　 {}　／　現行 第{}版",
                        b.id().number(),
                        b.name(),
                        b.revision().number()
                    ),
                    |p| &p.ink,
                ),
            )?;
        } else {
            let search = if e.library.query.is_empty() {
                "Ctrl+F".into()
            } else {
                format!("検索　{}", e.library.query)
            };
            let (x, y, width) = if w >= 760 {
                (
                    if e.library.query.is_empty() {
                        w - 188
                    } else {
                        556
                    },
                    45,
                    w - 694,
                )
            } else {
                (134, 7, w - 374)
            };
            if w < 760 && e.library.query.is_empty() {
                return Ok(());
            }
            cmd.push_clip(rect([x, y - 4, width, 28]));
            self.text(cmd, (x, y), (&search, |p| &p.muted))?;
        }
        cmd.pop_clip();
        Ok(())
    }
    fn book_detail(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let (w, h) = (s.width, s.height);
        if !e.library.maintenance
            && h >= 558
            && let Some(b) = e.library.chosen(&e.sheet)
        {
            let y = h - 177;
            cmd.fill(&rect([12, y, w - 24, 90]), &self.panel);
            cmd.fill(&rect([w / 2, y + 9, 1, 72]), &self.rule);
            if let Some(v) = e.library.selected_version(&e.sheet) {
                self.caption(
                    cmd,
                    (24, y + 8),
                    &format!("選択版　 第{}版", v.id().number()),
                )?;
                self.process_summary(cmd, v.process(), [24, y + 31, w / 2 - 40, 52])?;
                self.caption(
                    cmd,
                    (w / 2 + 14, y + 8),
                    &format!("現行版　 第{}版", b.revision().number()),
                )?;
                self.process_summary(cmd, b.current(), [w / 2 + 14, y + 31, w / 2 - 40, 52])?;
            } else {
                self.current_summary(cmd, b, (w, y))?;
            }
        }
        let (x, y, width) = if h >= 458 {
            (16, h - 80, w - 32)
        } else {
            (170, 80, w - 310)
        };
        cmd.push_clip(rect([x, y, width, 24]));
        self.text(
            cmd,
            (x, y),
            (
                e.book_hint(),
                if e.notice.is_empty() {
                    |p| &p.muted
                } else {
                    |p| &p.accent
                },
            ),
        )?;
        cmd.pop_clip();
        Ok(())
    }
    fn process_summary(
        &mut self,
        cmd: &DrawCommand,
        p: &flow_domain::Process,
        area: [i32; 4],
    ) -> Result<()> {
        let [x, y, _, _] = area;
        cmd.push_clip(rect(area));
        let summary = format!(
            "工程 {}　経路 {}　担当レーン {}",
            p.nodes().len(),
            p.flows().len(),
            p.lanes().len()
        );
        self.text(cmd, (x, y), (&summary, |p| &p.muted))?;
        let names = p
            .nodes()
            .iter()
            .filter(|n| n.kind() == flow_domain::NodeKind::Task)
            .filter_map(|n| n.name())
            .take(6)
            .collect::<alloc::vec::Vec<_>>();
        self.text(cmd, (x, y + 23), (&names.join("　／　"), |p| &p.ink))?;
        cmd.pop_clip();
        Ok(())
    }
    fn current_summary(
        &mut self,
        cmd: &DrawCommand,
        b: &flow_domain::Business,
        (w, y): (i32, i32),
    ) -> Result<()> {
        self.caption(
            cmd,
            (24, y + 8),
            &format!("現行版　 第{}版", b.revision().number()),
        )?;
        self.process_summary(cmd, b.current(), [24, y + 31, w / 2 - 40, 52])?;
        self.caption(cmd, (w / 2 + 14, y + 8), "保存した下書き")?;
        if let Some(draft) = b.draft() {
            self.process_summary(cmd, draft, [w / 2 + 14, y + 31, w / 2 - 40, 52])
        } else {
            self.text(
                cmd,
                (w / 2 + 14, y + 33),
                ("現行版から編集を始められます", |p| &p.muted),
            )
        }
    }
    fn book_button(&mut self, cmd: &DrawCommand, s: &Controls, action: Action) -> Result<()> {
        let b = action.bounds(s.width, s.height);
        let r = rect(b);
        let enabled = s.enabled(action);
        let primary = action
            == Action::Draw(Tool::Book(
                if s.editor.as_ref().is_some_and(|e| e.library.maintenance) {
                    B::Record
                } else {
                    B::Current
                },
            ));
        if enabled && (primary || s.hover == Some(action) || s.focus == action) {
            cmd.fill(&r, &self.focus);
        }
        if enabled {
            cmd.stroke(
                &r,
                if s.focus == action || primary {
                    &self.control
                } else {
                    &self.rule
                },
                1.,
                None,
            );
        }
        let label = if let (Some(e), Action::Draw(tool)) = (&s.editor, action) {
            e.label(tool)
        } else {
            Self::button_label(s, action)
        };
        self.centered(
            cmd,
            b,
            (&label, if enabled { |p| &p.ink } else { |p| &p.muted }),
        )
    }
    fn business_row(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        (e, i): (&Editor, usize),
    ) -> Result<()> {
        let Some(b) = e.library.row(&e.sheet, i) else {
            return Ok(());
        };
        let w = s.width;
        let action = Action::Draw(Tool::Book(B::Row(i)));
        let area = action.bounds(w, s.height);
        let y = area[1];
        if e.library.index() == i {
            cmd.fill(&rect(area), &self.focus);
            cmd.fill(&rect([12, y, 3, 24]), &self.control);
        } else if s.hover == Some(action) {
            cmd.fill(&rect(area), &self.panel);
        }
        if s.focus == action && i != e.library.index() {
            cmd.stroke(&rect(area), &self.control, 1., None);
        }
        cmd.fill(&rect([12, y + 23, w - 24, 1]), &self.rule);
        if e.library.maintenance {
            return self.maintenance_row(cmd, e, (w, y, i));
        }
        if let Some(v) = e.library.version(&e.sheet, i) {
            return self.revision_row(cmd, v, (w, y, v.id() == b.revision()));
        }
        self.text(
            cmd,
            (24, y + 2),
            (&format!("{:04}", b.id().number()), |p| &p.muted),
        )?;
        cmd.push_clip(rect([116, y, w - 444, 24]));
        self.text(cmd, (116, y + 2), (b.name(), |p| &p.ink))?;
        cmd.pop_clip();
        self.text(
            cmd,
            (w - 315, y + 2),
            (&format!("第{}版", b.revision().number()), |p| &p.control),
        )?;
        self.text(
            cmd,
            (w - 211, y + 2),
            (
                draft_label(b),
                if b.draft().is_some() {
                    |p| &p.mint
                } else {
                    |p| &p.muted
                },
            ),
        )?;
        self.text(
            cmd,
            (w - 94, y + 2),
            (&format!("{}", b.current().nodes().len()), |p| &p.ink),
        )?;
        Ok(())
    }
    fn revision_row(
        &mut self,
        cmd: &DrawCommand,
        v: &flow_domain::Revision,
        (w, y, current): (i32, i32, bool),
    ) -> Result<()> {
        self.text(
            cmd,
            (24, y + 2),
            (&format!("第{}版", v.id().number()), |p| &p.control),
        )?;
        cmd.push_clip(rect([116, y, w - 340, 24]));
        self.text(cmd, (116, y + 2), (v.reason(), |p| &p.ink))?;
        cmd.pop_clip();
        self.text(
            cmd,
            (w - 210, y + 2),
            if current {
                ("現行版", |p| &p.mint)
            } else {
                ("旧版", |p| &p.muted)
            },
        )?;
        self.text(
            cmd,
            (w - 94, y + 2),
            (&format!("{}", v.process().nodes().len()), |p| &p.ink),
        )
    }
}
