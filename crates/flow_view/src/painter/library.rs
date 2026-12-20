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
        self.text(cmd, (39, 7), ("業務一覧", |p| &p.ink))?;
        let path = e.sheet.book.as_deref().unwrap_or("台帳を選択してください");
        cmd.push_clip(rect([134, 0, w - 264, 36]));
        let title = path.rsplit(['\\', '/']).next().unwrap_or(path);
        self.text(cmd, (134, 7), (title, |p| &p.muted))?;
        cmd.pop_clip();
        let search = if e.library.query.is_empty() {
            "Ctrl+F".into()
        } else {
            format!("検索　{}", e.library.query)
        };
        cmd.push_clip(rect([360, 39, w - 498, 32]));
        self.text(cmd, (360, 45), (&search, |p| &p.muted))?;
        cmd.pop_clip();
        let n = e.library.count();
        let page = format!(
            "{} 件　　 {} / {} ページ",
            n,
            e.library.page() + 1,
            n.div_ceil(B::ROWS).max(1)
        );
        self.caption(cmd, (18, 81), &page)?;
        cmd.fill(&rect([12, 108, w - 24, 27]), &self.panel);
        for (x, title) in [
            (24, "業務番号"),
            (116, "業務名"),
            (w - 315, "現行版"),
            (w - 211, "作業状況"),
            (w - 94, "工程数"),
        ] {
            self.caption(cmd, (x, 112), title)?;
        }
        for action in B::ACTIONS {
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
            } else {
                "作図した業務を「この図を初版登録」で追加できます"
            };
            self.centered(cmd, [12, 162, w - 24, 40], (msg, |p| &p.muted))?;
        }
        self.book_detail(cmd, s, e)?;
        self.book_selection(cmd, s, e)
    }
    fn book_detail(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let (w, h) = (s.width, s.height);
        if h >= 558
            && let Some(b) = e.library.chosen(&e.sheet)
        {
            let y = h - 177;
            cmd.fill(&rect([12, y, w - 24, 90]), &self.panel);
            cmd.fill(&rect([w / 2, y + 9, 1, 72]), &self.rule);
            self.caption(
                cmd,
                (24, y + 8),
                &format!("現行版　 第{}版", b.revision().number()),
            )?;
            self.process_summary(cmd, b.current(), [24, y + 31, w / 2 - 40, 52])?;
            self.caption(cmd, (w / 2 + 14, y + 8), "保存した下書き")?;
            if let Some(draft) = b.draft() {
                self.process_summary(cmd, draft, [w / 2 + 14, y + 31, w / 2 - 40, 52])?;
            } else {
                self.text(
                    cmd,
                    (w / 2 + 14, y + 33),
                    ("現行版から編集を始められます", |p| &p.muted),
                )?;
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
    fn book_selection(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let (w, h) = (s.width, s.height);
        cmd.push_clip(rect([120, h - 48, w - 392, 36]));
        if let Some(b) = e.library.chosen(&e.sheet) {
            let label = format!("{:04}　{}", b.id().number(), b.name());
            self.text(cmd, (121, h - 40), (&label, |p| &p.ink))?;
        }
        cmd.pop_clip();
        Ok(())
    }
    fn book_button(&mut self, cmd: &DrawCommand, s: &Controls, action: Action) -> Result<()> {
        let b = action.bounds(s.width, s.height);
        let r = rect(b);
        let enabled = s.enabled(action);
        let primary = action == Action::Draw(Tool::Book(B::Current));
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
        self.centered(
            cmd,
            b,
            (
                &Self::button_label(s, action),
                if enabled { |p| &p.ink } else { |p| &p.muted },
            ),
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
        cmd.fill(&rect([12, y + 23, w - 24, 1]), &self.rule);
        Ok(())
    }
}
