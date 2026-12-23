use crate::drag_preview::DragPreview;
mod caption;
mod labels;
use super::{Painter, diagram, rect};
use crate::{action::Action, controls::Controls, editor::Editor, tool::Tool};
use alloc::format;
use flow_domain::{FlowSource, NodeKind};
use labels::label_origin;
use mltg::{DrawCommand, Rect, Result};

fn hint_end(w: i32, h: i32, read_only: bool) -> i32 {
    if read_only {
        w - 170
    } else if w >= 960 {
        w - 520
    } else {
        Tool::Spacing.bounds(w, h)[0] - 6
    }
}

#[test]
fn business_caption_clears_task_tools_and_status() {
    for h in 420..=550 {
        if let Some((_, y)) = Painter::business_position(680, h, false) {
            let [_, top, _, height] = Tool::Align.bounds(680, h);
            assert!(y >= top + height && y + 20 <= h - 28);
        }
    }
}

#[test]
fn drawing_hints_keep_room_for_recovery_instructions() {
    for w in 680..=1280 {
        let limit = hint_end(w, 420, false);
        assert!(limit - 12 >= 428);
        assert!(limit + 6 <= Tool::Spacing.bounds(w, 420)[0]);
        assert_eq!(hint_end(w, 420, true), w - 170);
        if w >= 960 {
            assert!(limit < w - 509);
        }
    }
}

fn outside_canvas(((l, t), (r, b)): labels::Area, [x, y, w, h]: [i32; 4]) -> bool {
    r < (x - 4) as f32 || b < (y - 4) as f32 || l > (x + w + 4) as f32 || t > (y + h + 4) as f32
}
impl Painter {
    pub(super) fn editor(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        if e.guides.open {
            return self.guides(cmd, s, e);
        }
        if e.library.open {
            return self.library(cmd, s, e);
        }
        let (w, h) = (s.width, s.height);
        let [l, _, cw, _] = Tool::Canvas.bounds(w, h);
        let right = l + cw;
        self.panels(cmd, (w, h), (l, right));
        self.document_tab(cmd, e)?;
        self.text(
            cmd,
            (w - 164, 41),
            (&format!("{}%", e.view.zoom), |p| &p.ink),
        )?;
        let (_, select, lanes, _) = Tool::palette(h);
        if !e.visible(Tool::ManageStores) {
            let end = if e.visible(Tool::Items) {
                Tool::Items.bounds(w, h)[0] - 4
            } else {
                w
            };
            cmd.push_clip(rect([right, 68, end - right, 26]));
            self.caption(cmd, (right + 12, 73), e.text().properties)?;
            cmd.pop_clip();
        }
        if !e.sheet.published() {
            self.caption(cmd, (12, 73), e.text().tools)?;
        }
        if lanes - select > 48 {
            self.caption(cmd, (12, select - 21), e.text().selection)?;
            if !e.sheet.published() {
                self.caption(cmd, (12, lanes - 23), e.text().lanes)?;
            }
        }
        self.edit_guide(cmd, e, (w, h))?;
        for &a in e.editor_actions() {
            if let Action::Draw(tool) = a {
                if tool != Tool::Canvas && e.visible(tool) {
                    self.draw_tool(cmd, s, tool)?;
                }
            } else {
                self.button(cmd, s, a)?;
            }
        }
        self.properties(cmd, s, e)?;
        self.workspace(cmd, s, e)?;
        self.editor_status(cmd, (w, h), e)
    }
    fn business_position(w: i32, h: i32, published: bool) -> Option<(i32, i32)> {
        if w >= 910 {
            return Some((490, 42));
        }
        let y = if published {
            240
        } else {
            let (_, _, lanes, button) = Tool::palette(h);
            lanes + 3 * button + 4
        };
        (y + 20 <= h - 28).then_some((12, y))
    }
    fn edit_guide(&mut self, cmd: &DrawCommand, e: &Editor, (w, h): (i32, i32)) -> Result<()> {
        if let Some(b) = e.sheet.business() {
            let line = if w >= 910 {
                format!(
                    "業務 {:04}　 第{}版　 {}",
                    b.id().number(),
                    e.sheet.shown_revision(b),
                    if e.sheet.published() {
                        "閲覧専用"
                    } else {
                        "下書き編集中"
                    }
                )
            } else {
                format!(
                    "{:04} ／ 第{}版",
                    b.id().number(),
                    e.sheet.shown_revision(b)
                )
            };
            if let Some(pos) = Self::business_position(w, h, e.sheet.published()) {
                self.caption(cmd, pos, &line)?;
            }
            if w >= 920 {
                cmd.push_clip(rect([522, 2, w - 716, 31]));
                self.text(cmd, (522, 7), (b.name(), |p| &p.muted))?;
                cmd.pop_clip();
            }
        } else if w >= 1080 {
            let rename;
            let guide = if e.sheet.read_only() {
                e.text().read_tools
            } else if e.sheet.process.collaboration_scope().is_some()
                || e.sheet.process.names_only()
            {
                rename = if e.editable_link() {
                    e.label(Tool::Parameters)
                } else {
                    format!("F2  {}", e.text().rename)
                };
                &rename
            } else {
                e.text().shortcuts
            };
            self.text(cmd, (492, 41), (guide, |p| &p.muted))?;
        }
        self.reference_guide(cmd, e)
    }
    fn reference_guide(&mut self, cmd: &DrawCommand, e: &Editor) -> Result<()> {
        if e.sheet.published() {
            self.caption(cmd, (12, 76), "業務の参照")?;
            self.text(
                cmd,
                (12, 107),
                (e.sheet.status_for(e.text()), |p| &p.control),
            )?;
            self.caption(cmd, (12, 136), "業務一覧から")?;
            let guide = if matches!(e.sheet.edition, Some(crate::Edition::Historical(_))) {
                "旧版を復元すると"
            } else {
                "下書きを開くと"
            };
            self.caption(cmd, (12, 158), guide)?;
            self.caption(cmd, (12, 180), "編集できます")?;
            if matches!(e.sheet.edition, Some(crate::Edition::Current(_)))
                && let Some(b) = e.sheet.business()
                && !b.pending().is_empty()
            {
                self.text(
                    cmd,
                    (12, 211),
                    (&format!("資料要確認 {}", b.pending().len()), |p| {
                        &p.accent
                    }),
                )?;
            }
        }
        Ok(())
    }
    fn document_tab(&mut self, cmd: &DrawCommand, e: &Editor) -> Result<()> {
        self.logo(cmd);
        self.text(cmd, (39, 7), ("NeNe Flow", |p| &p.ink))?;
        cmd.fill(&rect([134, 0, 186, 36]), &self.panel);
        cmd.fill(&rect([134, 34, 186, 2]), &self.control);
        let title = if e.root.is_some() {
            format!(
                "› {}",
                e.sheet
                    .process
                    .name()
                    .or_else(|| e.sheet.process.id().map(|id| id.as_str()))
                    .unwrap_or("")
            )
        } else {
            e.sheet.title_for(e.text()).into()
        };
        if self.tab_title.0 != title {
            self.tab_title = (title.clone(), self.short_text(&title, 100.)?);
        }
        let title = self.tab_title.1.clone();
        self.text(cmd, (146, 7), (&title, |p| &p.ink))?;
        let state = self.short_text(e.sheet.status_for(e.text()), 60.)?;
        self.text(
            cmd,
            (256, 7),
            (
                &state,
                if e.sheet.dirty || e.sheet.read_only() {
                    |p| &p.accent
                } else {
                    |p| &p.muted
                },
            ),
        )
    }
    fn short_text(&self, title: &str, width_limit: f32) -> Result<alloc::string::String> {
        let fits = |s: &str| {
            self.factory
                .create_text_layout(s, &self.font, mltg::TextAlignment::Leading, None)
                .map(|l| l.size().width <= width_limit)
        };
        if fits(title)? {
            return Ok(title.into());
        }
        let mut prefix = alloc::string::String::new();
        for c in title.chars() {
            if !fits(&format!("{prefix}{c}…"))? {
                break;
            }
            prefix.push(c);
        }
        prefix.push('…');
        Ok(prefix)
    }
    fn editor_status(&mut self, cmd: &DrawCommand, (w, h): (i32, i32), e: &Editor) -> Result<()> {
        let end = hint_end(w, h, e.sheet.read_only());
        let hint = e.hint();
        cmd.push_clip(rect([0, h - 28, end, 28]));
        self.text(cmd, (12, h - 24), (hint, |p| &p.ink))?;
        cmd.pop_clip();
        if Tool::compact_status(w) && !e.sheet.read_only() {
            let length = self.cache.get(hint).map_or(0., |t| t.size().width);
            if length + 12. <= (end - 170) as f32 {
                self.element_count(cmd, (end, h), e)?;
            }
            return Ok(());
        }
        if w >= 960 && !e.sheet.read_only() {
            self.save_shortcut(cmd, (w, h), e)?;
        }
        self.element_count(cmd, (w, h), e)
    }
    fn save_shortcut(&self, cmd: &DrawCommand, (w, h): (i32, i32), e: &Editor) -> Result<()> {
        cmd.push_clip(rect([w - 509, h - 28, 115, 28]));
        let label = if e.sheet.external_notice.is_some() {
            e.text().save_as
        } else {
            e.text().save
        };
        self.caption(cmd, (w - 509, h - 23), &format!("Ctrl+S  {label}"))?;
        cmd.pop_clip();
        Ok(())
    }
    fn element_count(&self, cmd: &DrawCommand, (w, h): (i32, i32), e: &Editor) -> Result<()> {
        let count = format!(
            "{} {}　{} {}",
            e.text().elements,
            e.shape_count(),
            e.text().flows,
            e.sheet.process.flows().len()
        );
        let label = self.factory.create_text_layout(
            &count,
            &self.heading,
            mltg::TextAlignment::Leading,
            None,
        )?;
        if label.size().width > 156. {
            let short = format!("{} / {}", e.shape_count(), e.sheet.process.flows().len());
            return self.centered(cmd, [w - 170, h - 28, 170, 28], (&short, |p| &p.muted));
        }
        cmd.fill(
            &label.position(((w - 12) as f32 - label.size().width, (h - 23) as f32)),
            &self.muted,
        );
        Ok(())
    }

    fn panels(&self, cmd: &DrawCommand, (w, h): (i32, i32), (l, r): (i32, i32)) {
        let (pitch, select, _, button) = Tool::palette(h);
        for b in [[0, 0, w, 36], [0, h - 28, w, 28]] {
            cmd.fill(&rect(b), &self.band);
        }
        for b in [[0, 36, w, 32], [0, 68, l, h - 96], [r, 68, w - r, h - 96]] {
            cmd.fill(&rect(b), &self.panel);
        }
        for b in [
            [0, 67, w, 1],
            [0, h - 28, w, 1],
            [l - 1, 68, 1, h - 96],
            [r, 68, 1, h - 96],
            [0, 95, l - 1, 1],
            [r + 1, 95, w - r - 1, 1],
            [8, 97 + Tool::ROWS * pitch, l - 16, 1],
            [8, select + button + 2, l - 16, 1],
            [104, 44, 1, 16],
            [260, 44, 1, 16],
        ] {
            cmd.fill(&rect(b), &self.rule);
        }
    }

    pub(super) fn draw_tool(&mut self, cmd: &DrawCommand, s: &Controls, tool: Tool) -> Result<()> {
        let Some(e) = s.editor.as_ref() else {
            return Ok(());
        };
        let a = Action::Draw(tool);
        let [x, y, w, h] = tool.bounds(s.width, s.height);
        let inset = if tool == Tool::Condition {
            Tool::CONDITION_HEADER
        } else {
            0
        };
        let (y, h) = (y + inset, h - inset);
        let area = rect([x, y, w, h]);
        let chosen =
            tool == e.tool || (tool == Tool::Grid && e.view.grid.enabled() && !e.sheet.read_only());
        let enabled = e.available(tool);
        let hover = s.hover == Some(a) || s.focus == a;
        if Self::contextual_tool(tool) {
            if !e.visible(tool) {
                return Ok(());
            }
            cmd.fill(&area, &self.paper);
        }
        if chosen {
            cmd.fill(&area, &self.focus);
            cmd.fill(&rect([x, y, 2, h]), &self.control);
        } else if enabled
            && (hover
                || matches!(
                    tool,
                    Tool::Language
                        | Tool::New
                        | Tool::Spacing
                        | Tool::Items
                        | Tool::ManageStores
                        | Tool::Associate
                        | Tool::Message
                        | Tool::CallTarget
                        | Tool::CallPage
                        | Tool::LinkFlow
                        | Tool::LinkName
                        | Tool::VisitLink
                        | Tool::JoinLink
                        | Tool::Definition
                        | Tool::Parameters
                )
                || matches!(tool, Tool::Guide(_)))
        {
            cmd.stroke(
                &area,
                if hover { &self.control } else { &self.rule },
                1.,
                None,
            );
        }
        if s.focus == a || s.is_pressed(a) {
            cmd.stroke(&area, &self.ink, 1., None);
        }
        self.tool_label(cmd, (tool, e), [x, y, w, h])
    }
    fn contextual_tool(tool: Tool) -> bool {
        matches!(
            tool,
            Tool::Name
                | Tool::DataState
                | Tool::Collection
                | Tool::StoreTarget
                | Tool::NewStore
                | Tool::Associate
                | Tool::Message
                | Tool::CallTarget
                | Tool::CallPage
                | Tool::LinkFlow
                | Tool::LinkName
                | Tool::VisitLink
                | Tool::JoinLink
                | Tool::Definition
                | Tool::Parameters
                | Tool::Condition
                | Tool::DefaultFlow
                | Tool::Straighten
                | Tool::ToggleSub
        )
    }
    fn palette_label(
        &mut self,
        cmd: &DrawCommand,
        (tool, e): (Tool, &Editor),
        [x, y, w, h]: [i32; 4],
    ) -> Result<()> {
        let enabled = e.available(tool);
        if h < 16 {
            let label = self.short_text(&e.label(tool), (w - 8) as f32)?;
            let text = self.factory.create_text_layout(
                &label,
                &self.small_task,
                mltg::TextAlignment::Leading,
                None,
            )?;
            cmd.fill(
                &text.position((
                    (x + 8) as f32,
                    y as f32 + (h as f32 - text.size().height) / 2.,
                )),
                if enabled { &self.ink } else { &self.muted },
            );
            return Ok(());
        }
        let y = y + h / 2 - 12;
        if enabled {
            self.symbol(cmd, tool, (x + 12, y + 12));
        }
        let text = self.short_text(&e.label(tool), (w - 25) as f32)?;
        self.text(
            cmd,
            (x + 24, y + 3),
            (&text, if enabled { |p| &p.ink } else { |p| &p.muted }),
        )
    }
    fn tool_label(
        &mut self,
        cmd: &DrawCommand,
        (tool, e): (Tool, &Editor),
        [x, y, w, h]: [i32; 4],
    ) -> Result<()> {
        let enabled = e.available(tool);
        if tool.placing() || matches!(tool, Tool::Connect | Tool::Select) {
            return self.palette_label(cmd, (tool, e), [x, y, w, h]);
        }
        if tool == Tool::Condition {
            let value = e.condition();
            let text = self.fitted_caption(
                if value.is_empty() {
                    e.text().unset
                } else {
                    value
                },
                ((w - 14) as f32, (h - 6) as f32),
                mltg::TextAlignment::Leading,
            )?;
            cmd.fill(&text.position(((x + 7) as f32, (y + 3) as f32)), &self.ink);
            return Ok(());
        }
        if matches!(
            tool,
            Tool::Name | Tool::DataState | Tool::Collection | Tool::StoreTarget | Tool::NewStore
        ) {
            return self.field_label(cmd, (tool, e), [x, y, w, h]);
        }
        if matches!(
            tool,
            Tool::Message
                | Tool::CallTarget
                | Tool::CallPage
                | Tool::LinkFlow
                | Tool::LinkName
                | Tool::VisitLink
                | Tool::JoinLink
        ) {
            return self.pair_caption(cmd, &e.label(tool), [x, y, w, h]);
        }
        if matches!(
            tool,
            Tool::Items | Tool::Definition | Tool::ManageStores | Tool::Parameters
        ) {
            return self.centered(
                cmd,
                [x, y, w, h],
                (
                    &e.label(tool),
                    if enabled { |p| &p.ink } else { |p| &p.muted },
                ),
            );
        }
        if tool == Tool::Spacing {
            let label = format!("{}  {}", e.text().spacing, e.view.grid.spacing());
            return self.centered(cmd, [x, y, w, h], (&label, |p| &p.ink));
        }
        self.fixed_label(cmd, (tool, e), [x, y, w, h])
    }
    fn fixed_label(
        &mut self,
        cmd: &DrawCommand,
        (tool, e): (Tool, &Editor),
        [x, y, w, h]: [i32; 4],
    ) -> Result<()> {
        let enabled = e.available(tool);
        let label = if tool == Tool::Grid {
            e.grid_label()
        } else if tool == Tool::DefaultFlow && e.is_default() {
            e.text().unset_default
        } else {
            tool.label(e.text())
        };
        self.centered(
            cmd,
            [x, y, w, h],
            (label, if enabled { |p| &p.ink } else { |p| &p.muted }),
        )
    }
    fn pair_caption(&self, cmd: &DrawCommand, label: &str, [x, y, w, h]: [i32; 4]) -> Result<()> {
        let text =
            self.fitted_caption(label, ((w - 8) as f32, 21.), mltg::TextAlignment::Center)?;
        let offset = (w as f32 - text.size().width) / 2.;
        cmd.fill(
            &text.position((
                x as f32 + offset,
                y as f32 + (h as f32 - text.size().height) / 2.,
            )),
            &self.ink,
        );

        Ok(())
    }
    fn field_label(
        &mut self,
        cmd: &DrawCommand,
        (tool, e): (Tool, &Editor),
        [x, y, w, h]: [i32; 4],
    ) -> Result<()> {
        let enabled = e.available(tool);
        let (content, key) = if tool == Tool::DataState {
            (e.state_name(), "F3")
        } else if tool == Tool::Collection {
            (e.collection_label(), "F4")
        } else if tool == Tool::StoreTarget {
            (e.store_target().unwrap_or(""), "F4")
        } else if tool == Tool::NewStore {
            (e.text().new_store, "F5")
        } else {
            (e.name(), "F2")
        };
        let width = w - if enabled { 45 } else { 14 };
        let text = if tool == Tool::StoreTarget {
            self.fitted_caption(content, (width as f32, 21.), mltg::TextAlignment::Leading)?
        } else {
            self.property_caption(
                if content.is_empty() {
                    e.text().unset
                } else {
                    content
                },
                width,
            )?
        };
        cmd.push_clip(rect([x + 7, y, width, h]));
        cmd.fill(&text.position(((x + 7) as f32, (y + 3) as f32)), &self.ink);
        cmd.pop_clip();
        if !enabled {
            return Ok(());
        }
        self.caption(cmd, (x + w - 32, y + 4), key)
    }
    fn tool_lines(tool: Tool) -> [[i32; 4]; 5] {
        if tool == Tool::Connect {
            [
                [-7, 5, 0, 5],
                [0, 5, 0, -4],
                [0, -4, 7, -4],
                [4, -7, 7, -4],
                [4, -1, 7, -4],
            ]
        } else {
            [
                [-5, -7, -4, 5],
                [-5, -7, 6, 0],
                [-4, 5, 0, 1],
                [0, 1, 6, 0],
                [0, 1, 4, 7],
            ]
        }
    }

    fn gateway_symbol(&self, cmd: &DrawCommand, kind: NodeKind, (cx, cy): (i32, i32)) {
        let line = self.symbol_line(cmd, (cx, cy));
        if kind == NodeKind::Inclusive {
            let mark = rect([cx - 3, cy - 3, 6, 6]);
            cmd.stroke(
                &mltg::rounded_rect(mark, (3., 3.)),
                &self.control,
                1.4,
                None,
            );
        }
        for (x, y) in [(0, -7), (7, 0), (0, 7), (-7, 0)] {
            line(x, y, -y, x);
        }
        for &[a, b, c, d] in crate::projection::gateway_mark(kind, true) {
            line(a, b, c, d);
        }
    }

    fn symbol_line<'a>(
        &'a self,
        cmd: &'a DrawCommand,
        (x, y): (i32, i32),
    ) -> impl Fn(i32, i32, i32, i32) + 'a {
        let point = move |a: i32, b: i32| ((x + a) as f32, (y + b) as f32);
        move |a, b, c, d| {
            let segment = mltg::line(point(a, b), point(c, d));
            cmd.stroke(&segment, &self.control, 1.4, None)
        }
    }
    fn data_symbol(&self, cmd: &DrawCommand, (x, y): (i32, i32), object: bool) {
        let half = if object { 5. } else { 7. };
        let point = |(u, v): (u8, u8)| {
            (
                x as f32 - half + f32::from(u) * half / 50.,
                (y - 7) as f32 + f32::from(v) * 0.14,
            )
        };
        for line in crate::projection::data_outline(object) {
            for pair in line.windows(2) {
                cmd.stroke(
                    &mltg::line(point(pair[0]), point(pair[1])),
                    &self.control,
                    1.2,
                    None,
                );
            }
        }
    }
    fn artifact_symbol(&self, cmd: &DrawCommand, tool: Tool, (x, y): (i32, i32)) {
        if tool != Tool::Annotation {
            return self.data_symbol(cmd, (x, y), tool == Tool::DataObject);
        }
        let line = self.symbol_line(cmd, (x, y));
        line(0, -6, -6, -6);
        line(-6, -6, -6, 6);
        line(-6, 6, 0, 6);
        line(-3, -2, 6, -2);
        line(-3, 2, 4, 2);
    }
    fn sub_symbol(&self, cmd: &DrawCommand, x: i32, y: i32) {
        let line = self.symbol_line(cmd, (x, y));
        cmd.stroke(&rect([x - 8, y - 6, 16, 12]), &self.control, 1.4, None);
        line(-3, 2, 3, 2);
        line(0, -1, 0, 5);
    }
    fn catch_symbol(&self, cmd: &DrawCommand, x: i32, y: i32) {
        for r in [7, 5] {
            cmd.stroke(
                &mltg::rounded_rect(rect([x - r, y - r, r * 2, r * 2]), (r as f32, r as f32)),
                &self.control,
                1.,
                None,
            );
        }
        cmd.stroke(&rect([x - 3, y - 2, 6, 4]), &self.control, 1., None);
        let line = self.symbol_line(cmd, (x, y));
        line(-3, -2, 0, 0);
        line(0, 0, 3, -2);
    }
    fn call_symbol(&self, cmd: &DrawCommand, x: i32, y: i32) {
        cmd.stroke(
            &mltg::rounded_rect(rect([x - 8, y - 5, 16, 10]), (2_f32, 2_f32)),
            &self.control,
            2.6,
            None,
        );
    }
    fn symbol(&self, cmd: &DrawCommand, tool: Tool, (x, y): (i32, i32)) {
        let area = rect([x - 6, y - 6, 12, 12]);
        let line = self.symbol_line(cmd, (x, y));
        if matches!(tool, Tool::Annotation | Tool::DataObject | Tool::DataStore) {
            return self.artifact_symbol(cmd, tool, (x, y));
        }
        if let Tool::Place(kind) = tool {
            match kind {
                NodeKind::SubProcess => self.sub_symbol(cmd, x, y),
                NodeKind::Pool => {
                    cmd.stroke(&rect([x - 8, y - 5, 16, 10]), &self.control, 1.4, None);
                    line(-4, -5, -4, 5);
                }
                NodeKind::Task => {
                    cmd.stroke(&rect([x - 8, y - 5, 16, 10]), &self.control, 1.5, None)
                }
                NodeKind::UserTask
                | NodeKind::ServiceTask
                | NodeKind::ManualTask
                | NodeKind::BusinessRuleTask
                | NodeKind::ScriptTask
                | NodeKind::SendTask
                | NodeKind::ReceiveTask => {
                    let bounds = ((x - 7) as f32, (y - 7) as f32, 14.);
                    self.task_symbol(cmd, bounds, (kind, &self.control));
                }
                NodeKind::Intermediate(flow_domain::IntermediateEvent::MessageCatch) => {
                    self.catch_symbol(cmd, x, y)
                }
                NodeKind::CallActivity(_) => self.call_symbol(cmd, x, y),
                NodeKind::Boundary(_)
                | NodeKind::Intermediate(_)
                | NodeKind::SignalStart
                | NodeKind::MessageStart
                | NodeKind::ConditionalStart
                | NodeKind::TimerStart
                | NodeKind::SignalEnd
                | NodeKind::MessageEnd
                | NodeKind::ErrorEnd
                | NodeKind::EscalationEnd
                | NodeKind::TerminateEnd
                | NodeKind::Start
                | NodeKind::End => cmd.stroke(
                    &mltg::rounded_rect(area, (6_f32, 6_f32)),
                    &self.control,
                    if kind.is_end() { 3. } else { 1.5 },
                    None,
                ),
                NodeKind::Inclusive
                | NodeKind::EventBased
                | NodeKind::Exclusive
                | NodeKind::Parallel => self.gateway_symbol(cmd, kind, (x, y)),
            }
        } else {
            for [a, b, c, d] in Self::tool_lines(tool) {
                line(a, b, c, d);
            }
        }
    }
    fn property_kind(
        &mut self,
        cmd: &DrawCommand,
        e: &Editor,
        (x, width): (i32, i32),
    ) -> Result<()> {
        let value = e.selected_kind();
        let label = e.text().kind;
        let detail = self.factory.create_text_layout(
            value,
            &self.font,
            mltg::TextAlignment::Leading,
            None,
        )?;
        let heading = self.factory.create_text_layout(
            label,
            &self.heading,
            mltg::TextAlignment::Leading,
            None,
        )?;
        let offset = (heading.size().width.ceil() as i32 + 8).max(54);
        if detail.size().width <= (width - offset) as f32 {
            cmd.fill(&heading.position((x as f32, 164.)), &self.muted);
            cmd.fill(&detail.position(((x + offset) as f32, 162.)), &self.ink);
        } else {
            cmd.fill(&heading.position((x as f32, 151.)), &self.muted);
            if detail.size().width <= width as f32 {
                cmd.fill(&detail.position((x as f32, 166.)), &self.ink);
            } else {
                let fitted = self.short_text(value, width as f32)?;
                self.text(cmd, (x, 166), (&fitted, |p| &p.ink))?;
            }
        }
        Ok(())
    }

    fn properties(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let [l, _, w, _] = Tool::Canvas.bounds(s.width, s.height);
        let x = l + w + 12;
        let width = s.width - x - 12;
        cmd.push_clip(rect([x, 96, width, s.height - 126]));
        if let Some(id) = e.selected.as_ref() {
            if let Some(link) = e.data_link() {
                self.link_fields(cmd, (e, link), (x, width))?;
                cmd.pop_clip();
                return Ok(());
            }
            let title = if e.note().is_some() {
                e.text().annotation
            } else if e.note_line().is_some() {
                e.text().association
            } else {
                e.text().name_label
            };
            self.caption(cmd, (x, 103), title)?;
            self.property_kind(cmd, e, (x, width))?;
            self.caption(cmd, (x, 188), "ID")?;
            self.text(cmd, (x + 54, 186), (id.as_str(), |p| &p.muted))?;
            cmd.fill(&rect([x, 214, width, 1]), &self.rule);
            if let Some(flow) = e.flow() {
                self.caption(cmd, (x, 221), e.text().target)?;
                self.text(cmd, (x + 54, 219), (flow.target().as_str(), |p| &p.ink))?;
                if let FlowSource::Branch {
                    outgoing: Some(order),
                    ..
                } = flow.origin()
                {
                    self.caption(cmd, (x, 245), e.text().order)?;
                    self.text(cmd, (x + 54, 243), (&format!("{}", order), |p| &p.ink))?;
                }
                if e.visible(Tool::Condition) {
                    self.caption(cmd, (x, 268), e.text().condition)?;
                    if e.available(Tool::Condition) {
                        let text = self.factory.create_text_layout(
                            e.text().edit,
                            &self.heading,
                            mltg::TextAlignment::Leading,
                            None,
                        )?;
                        self.caption(
                            cmd,
                            (x + width - text.size().width.ceil() as i32, 268),
                            e.text().edit,
                        )?;
                    }
                }
            }
            self.placement(cmd, e, (x, width))?;
            if e.sheet.published() && e.node().is_some() {
                self.guide_fields(cmd, e, x)?;
            }
        } else {
            self.text(cmd, (x, 108), (e.text().pick, |p| &p.muted))?;
        }
        cmd.pop_clip();
        Ok(())
    }

    fn link_fields(
        &mut self,
        cmd: &DrawCommand,
        (e, link): (&Editor, &flow_domain::DataLink),
        (x, width): (i32, i32),
    ) -> Result<()> {
        self.caption(cmd, (x, 103), e.text().io_links)?;
        self.property_kind(cmd, e, (x, width))?;
        let slot = link
            .slot
            .as_ref()
            .map_or("—", flow_domain::ElementId::as_str);
        let (from, to) = if link.input {
            (link.data.as_str(), slot)
        } else {
            (slot, link.data.as_str())
        };
        let direction = format!("→  {to}");
        for (y, line) in [
            (126, link.id.as_str()),
            (188, link.task.as_str()),
            (222, from),
            (246, &direction),
        ] {
            let label = self.property_caption(line, width)?;
            cmd.fill(&label.position((x as f32, y as f32)), &self.ink);
        }
        cmd.fill(&rect([x, 214, width, 1]), &self.rule);
        let count = link.layout.points().len() - 2;
        if count > 0 && e.editable_link() {
            self.caption(
                cmd,
                (x, 270),
                &format!("■   {} / {count}", e.bend_index() + 1),
            )?;
        }
        Ok(())
    }
    fn placement(&mut self, cmd: &DrawCommand, e: &Editor, (x, width): (i32, i32)) -> Result<()> {
        if let Some(flow_domain::Artifact::Association { source, target, .. }) = e.note_line() {
            for (y, id) in [(124, source), (222, target)] {
                let text = self.property_caption(id.as_str(), width)?;
                cmd.fill(&text.position((x as f32, y as f32)), &self.ink);
            }
        }
        if e.data_reference().is_some() {
            self.caption(cmd, (x, 269), e.text().data_state)?;
            if let Some(target) = e.store_target() {
                self.caption(cmd, (x, 316), e.text().store_target)?;
                if !e.visible(Tool::StoreTarget) {
                    let text = self.fitted_caption(
                        target,
                        (width as f32, 21.),
                        mltg::TextAlignment::Leading,
                    )?;
                    cmd.fill(&text.position((x as f32, 337.)), &self.muted);
                }
            } else {
                self.caption(cmd, (x, 316), &e.definition_label())?;
            }
        }
        if e.node().is_some() && !e.sheet.process.lanes().is_empty() {
            self.caption(cmd, (x, 270), e.text().lane)?;
            let text =
                self.property_caption(e.owner().unwrap_or(e.text().unassigned), width - 54)?;
            cmd.fill(&text.position(((x + 54) as f32, 268_f32)), &self.control);
        }
        if let Some(b) = e
            .node()
            .and_then(|n| n.bounds())
            .or_else(|| e.data_reference()?.bounds())
            .or_else(|| e.note_bounds())
            .or_else(|| e.lane().map(|l| l.bounds()))
        {
            self.caption(cmd, (x, 222), e.text().position)?;
            self.text(
                cmd,
                (x + 54, 220),
                (
                    &format!("{:.0}  ,  {:.0}", b.origin().x(), b.origin().y()),
                    |p| &p.ink,
                ),
            )?;
            self.caption(cmd, (x, 246), e.text().size)?;
            self.text(
                cmd,
                (x + 54, 244),
                (&format!("{} × {}", b.width(), b.height()), |p| &p.ink),
            )?;
        }

        Ok(())
    }

    fn workspace(&mut self, cmd: &DrawCommand, s: &Controls, e: &Editor) -> Result<()> {
        let area = Tool::Canvas.bounds(s.width, s.height);
        let [x, y, w, h] = area;
        cmd.push_clip(rect(area));
        let mut view = e.view;
        if let Some(d) = &e.drag
            && d.target.is_none()
            && e.tool == Tool::Select
        {
            view.pan((d.last.0 - d.start.0, d.last.1 - d.start.1));
        }
        let snap = e.view.grid.enabled() && !e.sheet.read_only();
        view.grid_dots(area, snap, |i, j| {
            let dot = if snap {
                [i - 1, j - 1, 2, 2]
            } else {
                [i, j, 1, 1]
            };
            cmd.fill(&rect(dot), &self.focus);
        });
        if let Some(b) = e.sheet.process.local_pool() {
            let (a, z) = view.area(&b);
            cmd.stroke(&Rect::from_points(a, z), &self.muted, 1.5, None);
            if let Some(name) = e
                .sheet
                .process
                .participant()
                .and_then(|p| p.name.as_deref())
            {
                cmd.push_clip(Rect::from_points((a.0, a.1 - 24.), (z.0, a.1)));
                self.text(cmd, (a.0 as i32, (a.1 - 22.) as i32), (name, |p| &p.ink))?;
                cmd.pop_clip();
            }
        }
        self.lanes(cmd, e, &view)?;
        if !e.sheet.process.has_drawing() && e.tool == Tool::Select {
            let center = (x + w / 2, y + h / 2);
            self.centered(
                cmd,
                [x, center.1 - 32, w, 24],
                (e.text().title, |p| &p.control),
            )?;
            self.centered(cmd, [x, center.1, w, 24], (e.text().intro, |p| &p.muted))?;
        }
        self.alignment_guides(cmd, e, &view);
        self.artifacts(cmd, e, &view)?;
        self.lines(cmd, e, &view)?;
        self.link_overlay(cmd, e, &view);
        self.route_labels(cmd, e, (&view, area))?;
        self.data_shapes(cmd, e, &view)?;
        self.shapes(cmd, e, (&view, area))?;
        self.message_starts(cmd, e, &view);
        self.preview_edit(cmd, e, &view);
        cmd.pop_clip();

        Ok(())
    }

    fn lanes(
        &mut self,
        cmd: &DrawCommand,
        e: &Editor,
        view: &crate::viewport::Viewport,
    ) -> Result<()> {
        for (lane, header, _) in crate::projection::lane_headers(&e.sheet.process) {
            let ((x, y), (r, b)) = view.area(lane.bounds());
            let selected = e.selected.as_ref() == Some(lane.id());
            let (_, (right, bottom)) = view.lane_header(lane, header);
            let width = right - x;
            let head = Rect::new((x, y), (width, bottom - y));
            cmd.fill(&head, if selected { &self.focus } else { &self.panel });
            cmd.stroke(&head, &self.rule, 1., None);
            cmd.stroke(
                &Rect::new((x, y), (r - x, b - y)),
                if selected { &self.control } else { &self.muted },
                if selected { 1.6 } else { 1. },
                None,
            );
            if selected {
                cmd.fill(&Rect::new((x, y), (3., b - y)), &self.control);
            }
            cmd.push_clip(head);
            let b = bottom;
            let text = if lane.vertical() && b - y < 22. {
                self.small_caption(lane.name(), ((width - 4.).max(1.), (b - y).max(14.)))?
            } else if width < 38. {
                self.narrow_lane_caption(lane.name(), ((width - 2.).max(1.), (b - y - 4.).max(1.)))?
            } else if e.sheet.process.lane_parent().is_some() || header < 96. {
                self.fitted_caption(
                    lane.name(),
                    ((width - 8.).max(1.), (b - y - 4.).max(1.)),
                    mltg::TextAlignment::Center,
                )?
            } else {
                self.factory.create_text_layout(
                    lane.name(),
                    &self.heading,
                    mltg::TextAlignment::Leading,
                    None,
                )?
            };
            let left = x + ((width - text.size().width) / 2.).max(1.);
            cmd.fill(
                &text.position((left, (y + b - text.size().height) / 2.)),
                &self.ink,
            );
            cmd.pop_clip();
        }
        Ok(())
    }

    fn message_starts(&self, cmd: &DrawCommand, e: &Editor, view: &crate::viewport::Viewport) {
        for f in e.sheet.process.flows().iter().filter(|f| f.is_message()) {
            let preview = e.route_preview(f.id());
            if let Some(p) = preview
                .or_else(|| f.layout())
                .and_then(|l| l.points().first())
            {
                let selected = preview.is_some() || e.selected.as_ref() == Some(f.id());
                self.message_start(
                    cmd,
                    view.screen(p.x(), p.y()),
                    if selected { &self.control } else { &self.muted },
                );
            }
        }
    }

    fn data_label(
        &self,
        e: &Editor,
        view: &crate::viewport::Viewport,
        d: &flow_domain::DataItem,
    ) -> Result<Option<labels::PlacedText>> {
        let (Some(bounds), Some(title)) = (
            d.bounds(),
            crate::projection::data_caption(&e.sheet.process, d),
        ) else {
            return Ok(None);
        };
        let ((l, _), (r, b)) = view.area(bounds);
        let layout = self.node_caption(&title, view.zoom)?;
        let center = d.label().and_then(flow_domain::Label::bounds).map_or(
            ((l + r) / 2., b + layout.size().height / 2. + 4.),
            |area| {
                let (x, y) = area.center();
                view.screen(x, y)
            },
        );
        Ok(Some((
            (
                center.0 - layout.size().width / 2.,
                center.1 - layout.size().height / 2.,
            ),
            layout,
        )))
    }
    fn data_shapes(
        &self,
        cmd: &DrawCommand,
        e: &Editor,
        view: &crate::viewport::Viewport,
    ) -> Result<()> {
        for d in e.sheet.process.data_shapes() {
            let flow_domain::DataItem::Reference { target, bounds, .. } = d else {
                continue;
            };
            let ((l, t), (r, b)) = view.area(bounds);
            let at = |(x, y): (u8, u8)| {
                (
                    l + (r - l) * f32::from(x) / 100.,
                    t + (b - t) * f32::from(y) / 100.,
                )
            };
            let inset = if target.is_object() {
                0.
            } else {
                (b - t) * 0.12
            };
            cmd.fill(
                &Rect::from_points((l, t + inset), (r, b - inset)),
                &self.paper,
            );
            for line in crate::projection::data_mark(&e.sheet.process, target) {
                for pair in line.windows(2) {
                    cmd.stroke(
                        &mltg::line(at(pair[0]), at(pair[1])),
                        &self.muted,
                        1.6,
                        None,
                    );
                }
            }
            if e.selected.as_ref() == Some(d.id()) {
                cmd.stroke(
                    &Rect::from_points((l - 4., t - 4.), (r + 4., b + 4.)),
                    &self.control,
                    2.,
                    None,
                );
            }
            if let Some((origin, layout)) = self.data_label(e, view, d)? {
                cmd.fill(&layout.position(origin), &self.ink);
            }
        }
        Ok(())
    }

    fn group_label(
        &self,
        cmd: &DrawCommand,
        view: &crate::viewport::Viewport,
        (item, name, (a, b)): (&flow_domain::Artifact, &str, labels::Area),
    ) -> Result<()> {
        let text = self.node_caption(name, view.zoom)?;
        let center = item.label().and_then(flow_domain::Label::bounds).map_or(
            ((a.0 + b.0) / 2., a.1 + text.size().height / 2. + 3.),
            |l| {
                let (x, y) = l.center();
                view.screen(x, y)
            },
        );
        let origin = (
            center.0 - text.size().width / 2.,
            center.1 - text.size().height / 2.,
        );
        cmd.fill(&text.position(origin), &self.ink);

        Ok(())
    }
    fn association_line(
        &self,
        cmd: &DrawCommand,
        view: &crate::viewport::Viewport,
        (layout, selected): (&flow_domain::EdgeLayout, bool),
    ) {
        let screen = |p: &flow_domain::Waypoint| view.screen(p.x(), p.y());
        for pair in layout.points().windows(2) {
            cmd.stroke(
                &mltg::line(screen(&pair[0]), screen(&pair[1])),
                if selected { &self.control } else { &self.muted },
                if selected { 3. } else { 1.6 },
                Some(&self.association_dash),
            );
        }
    }

    fn link_overlay(&self, cmd: &DrawCommand, e: &Editor, view: &crate::viewport::Viewport) {
        for link in e
            .sheet
            .process
            .visible_data_links()
            .filter(|l| e.selected.as_ref() == Some(&l.id) || e.route_preview(&l.id).is_some())
        {
            self.highlight_link(cmd, (e, link), view);
        }
    }
    fn highlight_link(
        &self,
        cmd: &DrawCommand,
        (e, link): (&Editor, &flow_domain::DataLink),
        view: &crate::viewport::Viewport,
    ) {
        let screen = |p: &flow_domain::Waypoint| view.screen(p.x(), p.y());
        let preview = e.route_preview(&link.id);
        let pts = preview.unwrap_or(&link.layout).points();
        for w in pts.windows(2) {
            cmd.stroke(
                &mltg::line(screen(&w[0]), screen(&w[1])),
                &self.control,
                3.,
                Some(&self.association_dash),
            );
        }
        if let Some(b) = pts.last()
            && let Some(a) = pts.iter().rev().find(|p| screen(p) != screen(b))
        {
            diagram::arrow(cmd, &self.control, screen(a), screen(b));
        }
        if preview.is_some() || e.editable_link() {
            for (i, p) in pts[1..pts.len() - 1].iter().enumerate() {
                self.bend_handle(cmd, screen(p), preview.is_none() && i == e.bend_index());
            }
        }
    }

    fn bend_handle(&self, cmd: &DrawCommand, (x, y): (f32, f32), active: bool) {
        let handle = Rect::new((x - 4., y - 4.), (8_f32, 8_f32));
        cmd.fill(&handle, if active { &self.control } else { &self.paper });
        cmd.stroke(&handle, &self.control, 1.5, None);
    }
    fn note_frame(
        &self,
        cmd: &DrawCommand,
        (e, item): (&Editor, &flow_domain::Artifact),
        ((x, y), (r, b)): ((f32, f32), (f32, f32)),
    ) {
        if e.selected.as_ref() == Some(item.id()) || e.note_target.as_ref() == Some(item.id()) {
            cmd.stroke(&Rect::from_points((x, y), (r, b)), &self.control, 1.5, None);
            if e.tool == Tool::Select && e.available(Tool::Annotation) {
                cmd.fill(&Rect::new((r - 4., b - 4.), (8_f32, 8_f32)), &self.control);
            }
        }
    }
    fn artifacts(
        &self,
        cmd: &DrawCommand,
        e: &Editor,
        view: &crate::viewport::Viewport,
    ) -> Result<()> {
        use flow_domain::Artifact;
        let screen = |p: &flow_domain::Waypoint| view.screen(p.x(), p.y());
        for link in e.sheet.process.visible_data_links() {
            if e.selected.as_ref() == Some(&link.id) || e.route_preview(&link.id).is_some() {
                continue;
            }
            self.association_line(cmd, view, (&link.layout, false));
            let points = link.layout.points();
            if let Some(b) = points.last()
                && let Some(a) = points.iter().rev().find(|p| screen(p) != screen(b))
            {
                diagram::arrow(cmd, &self.muted, screen(a), screen(b));
            }
        }
        for item in e.sheet.process.visible_artifacts() {
            match item {
                Artifact::Group { bounds, value, .. } => {
                    let (a, b) = view.area(bounds);
                    let frame = mltg::rounded_rect(Rect::from_points(a, b), (9_f32, 9_f32));
                    cmd.stroke(&frame, &self.muted, 1.6, Some(&self.group_dash));
                    if let Some(name) = value
                        .as_ref()
                        .and_then(|id| e.sheet.process.category_value(id))
                        && !name.is_empty()
                    {
                        self.group_label(cmd, view, (item, name, (a, b)))?;
                    }
                }
                Artifact::Association { layout, .. } => {
                    let selected = e.selected.as_ref() == Some(item.id());
                    self.association_line(cmd, view, (layout, selected));
                }
                Artifact::Annotation { bounds, text, .. } => {
                    let ((x, y), (r, b)) = view.area(bounds);
                    self.note_frame(cmd, (e, item), ((x, y), (r, b)));
                    let end = (x + 10.).min(r);
                    for (a, z) in [((end, y), (x, y)), ((x, y), (x, b)), ((x, b), (end, b))] {
                        cmd.stroke(&mltg::line(a, z), &self.muted, 1.6, None);
                    }
                    if let Some(body) = text
                        && !body.is_empty()
                        && r - x > 10.
                        && b - y > 4.
                    {
                        let pad = ((b - y - 14.) / 2.).clamp(-1., 2.);
                        let inset = if pad < 0. { 12. } else { 8. };
                        let layout = self.annotation_caption(
                            body,
                            ((r - x - inset - 1.).max(1.), b - y - 2. * pad),
                        )?;
                        cmd.push_clip(Rect::from_points((x, y), (r, b)));
                        cmd.fill(&layout.position((x + inset, y + pad)), &self.ink);
                        cmd.pop_clip();
                    }
                }
            }
        }
        Ok(())
    }
    fn lines(
        &mut self,
        cmd: &DrawCommand,
        e: &Editor,
        view: &crate::viewport::Viewport,
    ) -> Result<()> {
        for f in e.sheet.process.visible_flows() {
            let Some(layout) = f.layout() else {
                continue;
            };
            let preview = e.route_preview(f.id());
            let points = preview.unwrap_or(layout).points();
            let screen = |p: &flow_domain::Waypoint| view.screen(p.x(), p.y());
            let selected = preview.is_some()
                || (e.connection_source().is_none() && e.selected.as_ref() == Some(f.id()));
            let brush = if selected { &self.control } else { &self.muted };
            for pair in points.windows(2) {
                cmd.stroke(
                    &mltg::line(screen(&pair[0]), screen(&pair[1])),
                    brush,
                    if selected { 3. } else { 1.6 },
                    f.is_message().then_some(&self.message_dash),
                );
            }
            self.route_start(cmd, (f.into(), brush), points.iter().map(screen))?;
            if selected && !e.sheet.read_only() && !e.sheet.process.names_only() {
                for p in &points[1..points.len() - 1] {
                    self.bend_handle(cmd, screen(p), false);
                }
            }
            if let [.., a, b] = points {
                diagram::arrow(cmd, brush, screen(a), screen(b));
            }
        }
        Ok(())
    }
    fn route_labels(
        &self,
        cmd: &DrawCommand,
        e: &Editor,
        viewport: (&crate::viewport::Viewport, [i32; 4]),
    ) -> Result<()> {
        self.visit_labels(e, viewport, |id, ((l, t), end), text| {
            let Some(text) = text else {
                return;
            };
            let area = Rect::from_points((l, t), end);
            let selected = e.connection_source().is_none() && e.selected.as_ref() == Some(id);
            cmd.fill(&area, if selected { &self.focus } else { &self.paper });
            if selected {
                cmd.stroke(&area, &self.control, 1.5, None);
            }
            cmd.fill(
                &text.position(((l + end.0 - text.size().width) * 0.5, t + 2.)),
                if selected { &self.ink } else { &self.mint },
            );
        })
    }
    pub(crate) fn label_hit(
        &self,
        e: &Editor,
        clip: [i32; 4],
    ) -> Result<Option<flow_domain::ElementId>> {
        let mut hit = None;
        self.visit_labels(e, (&e.view, clip), |id, bounds, _| {
            if labels::contains(bounds, e.cursor) {
                hit = Some(id.clone());
            }
        })?;
        if hit.is_none() && e.hit(e.cursor).is_none() {
            for d in e.sheet.process.data_shapes().rev() {
                if let Some(((x, y), layout)) = self.data_label(e, &e.view, d)?
                    && labels::contains(
                        ((x, y), (x + layout.size().width, y + layout.size().height)),
                        e.cursor,
                    )
                {
                    return Ok(Some(d.id().clone()));
                }
            }
        }
        Ok(hit)
    }
    fn boundary_labels(
        &self,
        (e, view): (&Editor, &crate::viewport::Viewport),
        used: &mut alloc::vec::Vec<labels::Area>,
        visit: &mut impl FnMut(&flow_domain::ElementId, labels::Area, labels::Caption),
    ) -> Result<()> {
        if !e
            .sheet
            .process
            .nodes()
            .iter()
            .any(|n| n.attachment().is_some())
        {
            return Ok(());
        }
        let hosts: alloc::collections::BTreeMap<_, _> = e
            .sheet
            .process
            .visible_nodes()
            .filter(|n| n.kind().is_activity())
            .filter_map(|n| Some((n.id(), view.area(n.bounds()?))))
            .collect();
        for n in e.sheet.process.visible_nodes() {
            let (Some(a), Some(bounds), Some(name)) = (
                n.attachment(),
                n.bounds(),
                n.name().filter(|s| !s.is_empty()),
            ) else {
                continue;
            };
            let frame = view.area(bounds);
            let host = hosts.get(&a.activity).copied().unwrap_or(frame);
            let center = n.label_bounds().map(|b| {
                let (x, y) = b.center();
                view.screen(x, y)
            });
            let text = self.boundary_caption(name, frame)?;
            let area = labels::boundary_label(center, (frame, host), &text, used);
            used.push(area);
            visit(n.id(), area, Some(text));
        }
        Ok(())
    }
    fn implicit_label(
        &self,
        n: &flow_domain::FlowNode,
        area: labels::Area,
        (zoom, clip, gates): (i32, [i32; 4], &crate::projection::GatewayLabels<'_>),
    ) -> Result<Option<labels::PlacedText>> {
        let name = n.name().unwrap_or("");
        if !n.kind().external_label()
            || n.attachment().is_some()
            || n.label_bounds().is_some()
            || name.is_empty()
        {
            return Ok(None);
        }
        let width = labels::implicit_width(area, clip);
        let text = self.implicit_caption(
            name,
            zoom,
            (width, (clip[1] + clip[3]) as f32 - area.1.1 - 4.),
        )?;
        let width = text.size().width;
        let dx = gates.offset(n.id(), f64::from(width)) as f32;
        let at = labels::branch_origin(area, width, clip, dx);
        Ok(Some((at, text)))
    }
    fn node_labels(
        &self,
        (e, view, clip): (&Editor, &crate::viewport::Viewport, [i32; 4]),
        used: &mut alloc::vec::Vec<labels::Area>,
        visit: &mut impl FnMut(&flow_domain::ElementId, labels::Area, labels::Caption),
    ) -> Result<()> {
        let start = used.len();
        used.extend(
            crate::projection::lane_headers(&e.sheet.process)
                .map(|(lane, w, _)| view.lane_header(lane, w)),
        );
        let headers = start..used.len();
        let gates = crate::projection::GatewayLabels::new(&e.sheet.process);
        for n in e
            .sheet
            .process
            .visible_nodes()
            .filter(|n| n.attachment().is_none())
        {
            if let Some(bounds) = n.bounds()
                && let Some(((x, y), text)) =
                    self.implicit_label(n, view.area(bounds), (view.zoom, clip, &gates))?
            {
                used.push(((x, y), (x + text.size().width, y + text.size().height)));
            }
            if n.kind().external_label()
                && let (Some(b), Some(name)) = (n.label_bounds(), n.name())
                && !name.is_empty()
            {
                let (x, y) = b.center();
                let center = view.screen(x, y);
                let mut text = self.node_caption(name, view.zoom)?;
                let mut area = labels::centered(center, &text);
                if let Some(bounds) = n.bounds() {
                    let frame = view.area(bounds);
                    let adjusted = labels::outside_label(area, frame);
                    if n.kind().is_event() {
                        area = labels::clear_headers(adjusted, &used[headers.clone()], used);
                    } else if adjusted != area {
                        let ((_, top), (_, bottom)) = frame;
                        if view.zoom >= 50 && text.size().height > bottom - top {
                            text = alloc::rc::Rc::new(self.small_caption(name, (96., 30.))?);
                            area = labels::centered(center, &text);
                        }
                        area = labels::gateway_label(area, frame, used);
                    }
                }
                used.push(area);
                visit(n.id(), area, Some(text));
            }
        }
        Ok(())
    }

    fn label_obstacles(
        &self,
        e: &Editor,
        (view, clip): (&crate::viewport::Viewport, [i32; 4]),
        visit: &mut impl FnMut(&flow_domain::ElementId, labels::Area, labels::Caption),
    ) -> Result<alloc::vec::Vec<labels::Area>> {
        let mut used: alloc::vec::Vec<_> = e
            .sheet
            .process
            .visible_nodes()
            .filter(|n| !n.internal_pool() && (!n.kind().process_container() || n.collapsed()))
            .filter_map(|n| n.bounds())
            .map(|bounds| view.area(bounds))
            .collect();
        self.node_labels((e, view, clip), &mut used, visit)?;
        self.boundary_labels((e, view), &mut used, visit)?;
        used.extend(e.sheet.process.visible_flows().filter_map(|f| {
            labels::start_area(
                f.into(),
                e.route_preview(f.id()).or_else(|| f.layout())?,
                view,
            )
        }));
        Ok(used)
    }

    fn visit_labels(
        &self,
        e: &Editor,
        (view, clip): (&crate::viewport::Viewport, [i32; 4]),
        mut visit: impl FnMut(&flow_domain::ElementId, labels::Area, labels::Caption),
    ) -> Result<()> {
        let mut used = self.label_obstacles(e, (view, clip), &mut visit)?;
        let route = |flow: &flow_domain::SequenceFlow| e.route_preview(flow.id());
        let nodes = used.len();
        for flow in e.sheet.process.visible_flows() {
            let Some((label, x, y)) = crate::projection::caption(flow, route(flow), e.text())
            else {
                continue;
            };
            let center = view.screen(x, y);
            let place = |text: &mltg::TextLayout| {
                let padding = if view.zoom < 50 { 4. } else { 12. };
                let (w, h) = (text.size().width + padding, text.size().height + 4.);
                let (l, t) = label_origin(center, (w, h), &used);
                ((l, t), (l + w, t + h))
            };
            let mut text = self.route_caption(label)?;
            if flow.label_bounds().is_some() {
                let area = labels::centered(center, &text);
                used.push(area);
                visit(flow.id(), area, Some(text));
                continue;
            }
            let mut bounds = place(&text);
            if !labels::inline(center, bounds, &used[..nodes])
                && matches!(flow.condition(), flow_domain::Condition::Expression(_))
            {
                let marker = labels::compact_condition(flow.origin(), e.text());
                text = self.route_caption(&marker)?;
                bounds = place(&text);
                if labels::inline(center, bounds, &used[..nodes]) {
                    used.push(bounds);
                    visit(flow.id(), bounds, Some(text));
                    continue;
                }
                if let Some(area) =
                    labels::diamond(flow.into(), route(flow).or_else(|| flow.layout()), view)
                {
                    visit(flow.id(), area, None);
                    continue;
                }
                if let Some(number) = labels::branch_number(flow.origin()) {
                    let short = self.node_caption(&format!("{number}…"), view.zoom)?;
                    let area = place(&short);
                    if labels::inline(center, area, &used[..nodes]) {
                        text = short;
                        bounds = area;
                    }
                }
            }
            used.push(bounds);
            visit(flow.id(), bounds, Some(text));
        }
        Ok(())
    }

    fn shapes(
        &mut self,
        cmd: &DrawCommand,
        e: &Editor,
        (view, clip): (&crate::viewport::Viewport, [i32; 4]),
    ) -> Result<()> {
        let candidate = self.connection_line(cmd, e, view);
        let starts = crate::projection::EventStarts::new(&e.sheet.process);
        let insets = crate::projection::TaskInsets::new(&e.sheet.process);
        let headings = crate::projection::HeadingLimits::new(&e.sheet.process);
        let gates = crate::projection::GatewayLabels::new(&e.sheet.process);
        let peer = e.peer().map(|n| n.id());
        let notes = e.note_sources();
        for n in crate::projection::paint_order(&e.sheet.process) {
            let Some(bounds) = n.bounds() else {
                continue;
            };
            let area = view.area(bounds);
            // タスク名は矩形内にクリップされる。外に描く接続ハンドルの分は残す。
            if n.kind().is_task() && outside_canvas(area, clip) {
                continue;
            }
            let name = n.name().unwrap_or("");
            let selected = e.connection_source().or(e.selected.as_ref()) == Some(n.id());
            let stroke = if let Some((id, valid)) = candidate
                && id == n.id()
            {
                if valid { &self.mint } else { &self.accent }
            } else if selected {
                &self.control
            } else if peer == Some(n.id()) || notes.as_ref().is_some_and(|ids| ids.contains(n.id()))
            {
                &self.mint
            } else {
                &self.muted
            };
            let mut symbol = crate::node_symbol::NodeSymbol::project(
                n,
                crate::projection::start_marker(&starts, n),
            );
            symbol.insets = insets.for_node(n);
            symbol.heading_height = headings.height(n, view.scale());
            self.node(cmd, area, (symbol, name, stroke))?;
            if let Some((at, text)) = self.implicit_label(n, area, (view.zoom, clip, &gates))? {
                cmd.fill(&text.position(at), &self.ink);
            }
            if selected && let Some(ports) = e.connection_handles() {
                for (a, d) in ports {
                    cmd.fill(&Rect::new((a - 3., d - 3.), (6_f32, 6_f32)), &self.control);
                }
            }
        }
        Ok(())
    }
    fn alignment_guides(&self, cmd: &DrawCommand, e: &Editor, view: &crate::viewport::Viewport) {
        let Some(preview) = e.drag.as_ref().and_then(|d| d.preview.as_ref()) else {
            return;
        };
        let ((x, y), guides) = match preview {
            DragPreview::Shape(b, g) => (
                (
                    b.origin().x() + b.width() / 2.,
                    b.origin().y() + b.height() / 2.,
                ),
                g,
            ),
            DragPreview::Route(_, pos, g) => (*pos, g),
        };
        let (cx, cy) = view.screen(x, y);
        if let Some((x, y)) = guides.vertical {
            let (l, t) = view.screen(x, y);
            cmd.stroke(
                &mltg::line((l, t.min(cy) - 12.), (l, t.max(cy) + 12.)),
                &self.mint,
                1.,
                None,
            );
        }
        if let Some((x, y)) = guides.horizontal {
            let (l, t) = view.screen(x, y);
            cmd.stroke(
                &mltg::line((l.min(cx) - 12., t), (l.max(cx) + 12., t)),
                &self.mint,
                1.,
                None,
            );
        }
    }
    fn preview_edit(&self, cmd: &DrawCommand, e: &Editor, view: &crate::viewport::Viewport) {
        let (x, y) = if e.tool.placing() {
            let (x, y) = e.placement_center();
            let (x, y) = view.screen(x, y);
            (x.round() as i32, y.round() as i32)
        } else {
            e.cursor
        };
        if let Some(DragPreview::Shape(b, ..)) = e.drag.as_ref().and_then(|d| d.preview.as_ref()) {
            let (from, to) = view.area(b);
            cmd.stroke(&Rect::from_points(from, to), &self.control, 2., None);
        }
        if e.tool != Tool::Select && e.connection_target().is_none() {
            cmd.fill(&rect([x - 7, y, 15, 1]), &self.control);
            cmd.fill(&rect([x, y - 7, 1, 15]), &self.control);
        }
    }
    fn connection_line<'a>(
        &self,
        cmd: &DrawCommand,
        e: &'a Editor,
        view: &crate::viewport::Viewport,
    ) -> Option<(&'a flow_domain::ElementId, bool)> {
        let from = e.connection_source()?;
        let p = &e.sheet.process;
        let target = e.connection_target();
        if let Some(node) = target
            && let Ok(layout) = p.connection_layout(from, node.id())
        {
            let screen = |point: &flow_domain::Waypoint| view.screen(point.x(), point.y());
            for pair in layout.points().windows(2) {
                cmd.stroke(
                    &mltg::line(screen(&pair[0]), screen(&pair[1])),
                    &self.mint,
                    2.,
                    None,
                );
            }
            if let [.., a, b] = layout.points() {
                diagram::arrow(cmd, &self.mint, screen(a), screen(b));
            }
            return Some((node.id(), true));
        }
        let source = p.nodes().iter().find(|n| n.id() == from)?;
        let ((l, t), (r, b)) = view.area(source.bounds()?);
        let brush = if target.is_some() || !source.kind().can_start_connection() {
            &self.accent
        } else {
            &self.control
        };
        cmd.stroke(
            &mltg::line(
                ((l + r) / 2., (t + b) / 2.),
                (e.cursor.0 as f32, e.cursor.1 as f32),
            ),
            brush,
            1.5,
            None,
        );
        target.map(|n| (n.id(), false))
    }
}

#[test]
fn culling_keeps_task_handles_on_the_canvas_edge() {
    let clip = [100, 60, 400, 300];
    for (x, y) in [(96., 175.), (504., 200.), (125., 56.), (255., 364.)] {
        assert!(!outside_canvas(((x, y), (x, y)), clip));
    }
    assert!(outside_canvas(((1., 75.), (95., 125.)), clip));
    assert!(outside_canvas(((150., 365.), (195., 422.)), clip));
}
