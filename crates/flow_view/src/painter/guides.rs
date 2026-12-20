use super::{Painter, rect};
use crate::{
    action::Action, controls::Controls, editor::Editor, guide_tool::GuideTool as G, guides::Guides,
    tool::Tool,
};
use alloc::format;
use flow_domain::Guide;
use mltg::{DrawCommand, Result};

impl Painter {
    pub(super) fn guide_fields(&mut self, cmd: &DrawCommand, e: &Editor, x: i32) -> Result<()> {
        let info = e.active_guide();
        self.caption(cmd, (x, 296), "担当")?;
        self.text(
            cmd,
            (x + 54, 294),
            (
                info.map(Guide::owner)
                    .filter(|t| !t.is_empty())
                    .unwrap_or("未登録"),
                |p| &p.ink,
            ),
        )?;
        self.caption(cmd, (x, 322), "手順書")?;
        self.text(
            cmd,
            (x + 54, 320),
            (
                info.map(Guide::filename)
                    .filter(|t| !t.is_empty())
                    .unwrap_or("未登録"),
                |p| &p.control,
            ),
        )
    }
    pub(super) fn guides(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let (w, h) = (s.width, s.height);
        cmd.fill(&rect([0, 0, w, 36]), &self.band);
        cmd.fill(&rect([0, 36, w, 38]), &self.panel);
        cmd.fill(&rect([0, h - 88, w, 88]), &self.band);
        self.logo(cmd);
        self.text(cmd, (39, 7), ("担当・資料", |p| &p.ink))?;
        if let Some(v) = e.sheet.version() {
            cmd.push_clip(rect([145, 0, w - 275, 36]));
            self.text(
                cmd,
                (145, 7),
                (
                    &format!(
                        "業務 {:04}　 第{}版　 {}　 {}",
                        v.id().business().number(),
                        v.id().number(),
                        e.sheet.status_label(),
                        e.sheet.title()
                    ),
                    |p| &p.muted,
                ),
            )?;
            cmd.pop_clip();
        }
        self.guide_counts(cmd, e)?;
        cmd.fill(&rect([12, 80, w - 24, 27]), &self.panel);
        for (x, title) in [
            (22, "元の版"),
            (92, "工程名"),
            (w / 3 + 40, "担当"),
            (w / 2 + 40, "手順書"),
            (w - 152, "状態"),
        ] {
            self.caption(cmd, (x, 84), title)?;
        }
        for a in G::ACTIONS {
            if let Action::Draw(Tool::Guide(G::Row(i))) = a {
                self.guide_row(cmd, s, (e, i))?;
            } else if let Action::Draw(t) = a {
                self.draw_tool(cmd, s, t)?;
            }
        }
        self.guide_detail(cmd, s, e)
    }
    fn guide_counts(&mut self, cmd: &DrawCommand, e: &Editor) -> Result<()> {
        let pending = e
            .guides
            .rows
            .iter()
            .filter(|k| Guides::pending(&e.sheet, k))
            .count();
        let pages = e.guides.rows.len().div_ceil(G::ROWS).max(1);
        let text = format!(
            "要確認 {}　 参照切れ {}　　 {} / {} ページ",
            pending,
            e.sheet.missing.len(),
            e.guides.page() + 1,
            pages
        );
        self.text(cmd, (128, 45), (&text, |p| &p.muted))
    }
    fn guide_row(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        (e, i): (&Editor, usize),
    ) -> Result<()> {
        let Some(k) = e.guides.row(i) else {
            return Ok(());
        };
        let w = s.width;
        let a = Action::Draw(Tool::Guide(G::Row(i)));
        let bounds = a.bounds(w, s.height);
        let y = bounds[1];
        if e.guides.index() == i {
            cmd.fill(&rect(bounds), &self.focus);
            cmd.fill(&rect([12, y, 3, 26]), &self.control);
        } else if s.hover == Some(a) || s.focus == a {
            cmd.fill(&rect(bounds), &self.panel);
        }
        let info = e.sheet.business().and_then(|b| b.guide(k));
        let name = Guides::name(&e.sheet, k);
        let owner = info
            .map(Guide::owner)
            .filter(|x| !x.is_empty())
            .unwrap_or("未登録");
        let file = info.map_or("", Guide::filename);
        self.caption(cmd, (22, y + 4), &format!("第{}版", k.0.number()))?;
        for (x, end, t) in [
            (92, w / 3 + 30, name),
            (w / 3 + 40, w / 2 + 30, owner),
            (w / 2 + 40, w - 162, file),
        ] {
            cmd.push_clip(rect([x, y, end - x, 26]));
            self.text(
                cmd,
                (x, y + 3),
                (if t.is_empty() { "—" } else { t }, |p| &p.ink),
            )?;
            cmd.pop_clip();
        }
        let warning = Guides::pending(&e.sheet, k) || e.sheet.missing.contains(k);
        self.text(
            cmd,
            (w - 152, y + 3),
            (
                Guides::status(&e.sheet, k),
                if warning { |p| &p.accent } else { |p| &p.muted },
            ),
        )?;
        cmd.fill(&rect([12, y + 25, w - 24, 1]), &self.rule);
        Ok(())
    }
    fn guide_detail(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let (w, h) = (s.width, s.height);
        let Some(key) = e.guides.chosen() else {
            return Ok(());
        };
        let pending = Guides::pending(&e.sheet, key);
        let info = e.chosen_guide();
        let y = h - 216;
        if y >= 322 {
            cmd.fill(&rect([12, y, w - 24, 96]), &self.panel);
            cmd.push_clip(rect([24, y, w - 48, 96]));
            self.caption(
                cmd,
                (24, y + 7),
                &format!(
                    "第{}版　 {}　 {}",
                    key.0.number(),
                    key.1.as_str(),
                    Guides::name(&e.sheet, key)
                ),
            )?;
            self.text(
                cmd,
                (24, y + 31),
                (
                    &format!("担当　　 {}", info.map_or("", Guide::owner)),
                    |p| &p.ink,
                ),
            )?;
            self.text(
                cmd,
                (24, y + 57),
                (
                    &format!(
                        "手順書　 {}",
                        info.map(Guide::path)
                            .filter(|x| !x.is_empty())
                            .unwrap_or("未登録")
                    ),
                    |p| &p.control,
                ),
            )?;
            cmd.pop_clip();
        }
        let hint = if !e.notice.is_empty() {
            e.notice
        } else if matches!(e.sheet.edition, Some(crate::Edition::Historical(_))) {
            "旧版の担当と手順書は参照専用です"
        } else if pending {
            "引継先は図で未登録の工程を選択します。旧版の記録は残ります"
        } else {
            "変更は台帳に保存します。資料の内容は変更しません"
        };
        cmd.push_clip(rect([16, h - 116, w - 32, 28]));
        self.text(cmd, (16, h - 114), (hint, |p| &p.muted))?;
        cmd.pop_clip();
        self.guide_target(cmd, e, (w, h))
    }
    fn guide_target(&mut self, cmd: &DrawCommand, e: &Editor, (w, h): (i32, i32)) -> Result<()> {
        if !matches!(e.sheet.edition, Some(crate::Edition::Current(_)))
            || e.sheet.business().is_none_or(|b| b.pending().is_empty())
        {
            return Ok(());
        }
        cmd.push_clip(rect([306, h - 80, w - 320, 28]));
        let selected = e
            .node()
            .map(|n| format!("引継先　{}　{}", n.id().as_str(), e.name()))
            .unwrap_or_else(|| "引継先　未選択".into());
        self.text(cmd, (306, h - 77), (&selected, |p| &p.muted))?;
        cmd.pop_clip();
        Ok(())
    }
}
