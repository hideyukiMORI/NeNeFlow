use super::{Painter, rect};
use crate::{action::Action, controls::Controls, input::Input, modal::Modal};
use mltg::{DrawCommand, Rect, Result, TextAlignment, TextLayout};

fn offset(layout: &TextLayout, text: &str, at: usize) -> Result<f32> {
    if at == 0 {
        return Ok(0.);
    }
    Ok(layout
        .text_position_to_point(text[..at].encode_utf16().count() - 1, true)?
        .x)
}

impl Painter {
    fn modal_heading(&self, cmd: &DrawCommand, s: &Controls, m: &Modal) -> Result<[i32; 4]> {
        let (w, h) = (s.width, s.height);
        let [x, y, width, height] = if let Some(p) = &m.stores {
            p.panel(w, h)
        } else if m.target_list().is_some() {
            crate::list_cursor::ListCursor::frame(w, h)
        } else if m.panel().is_some() || m.object_list().is_some() {
            let [x, y, w, h] = crate::list_cursor::ListCursor::frame(w, h);
            [x, y - 64, w, h + 64]
        } else if m.choosing_boolean() {
            let [x, y, w, h] = Modal::frame(w, h);
            [x, y - 64, w, h + 64]
        } else if m.multiline() {
            let [x, y, w, h] = Modal::frame(w, h);
            [x, y - Input::EXTRA, w, h + Input::EXTRA]
        } else if m.is_language() {
            crate::language::Language::frame(w, h)
        } else {
            Modal::frame(w, h)
        };
        cmd.fill(&rect([0, 0, w, h]), &self.shade);
        let face = rect([x, y, width, height]);
        cmd.fill(&face, &self.panel);
        cmd.stroke(&face, &self.rule, 1., None);
        cmd.fill(&rect([x + 1, y + 1, width - 2, 43]), &self.band);
        cmd.fill(&rect([x, y, 3, 44]), &self.control);
        self.caption(cmd, (x + 16, y + 12), m.title)?;
        let key = [x + width - 54, y + 11, 38, 22];
        cmd.stroke(&rect(key), &self.rule, 1., None);
        self.centered(cmd, key, ("Esc", |p| &p.muted))?;
        Ok([x, y, width, height])
    }
    pub(super) fn modal(&mut self, cmd: &DrawCommand, s: &Controls, m: &Modal) -> Result<()> {
        let (w, h) = (s.width, s.height);
        let [x, y, width, _] = self.modal_heading(cmd, s, m)?;
        if let Some(p) = m.object_list() {
            self.object_rows(cmd, s, p)?;
            return self.modal_buttons(cmd, s, m);
        }
        if let Some(p) = m.panel() {
            self.parameter_tabs(cmd, s, p)?;
            self.list_rows(cmd, s, p.cursor())?;
            return self.modal_buttons(cmd, s, m);
        }
        if let Some(p) = m.target_list() {
            let text = self.fitted_caption(&m.message, (176., 21.), TextAlignment::Leading)?;
            cmd.fill(
                &text.position(((x + 224) as f32, (y + 11) as f32)),
                &self.muted,
            );
            self.list_rows(cmd, s, p.cursor())?;
            return self.modal_buttons(cmd, s, m);
        }
        if let Some(stores) = &m.stores {
            self.store_rows(cmd, s, stores)?;
            return self.modal_buttons(cmd, s, m);
        }
        if m.choosing_boolean() {
            self.boolean_choices(cmd, s, m)?;
            return self.modal_buttons(cmd, s, m);
        }
        if m.is_language() {
            let [_, top, _, h] = Action::Dismiss.bounds(w, h);
            cmd.push_clip(rect([x + 16, top, width - 128, h]));
            self.text(
                cmd,
                (x + 16, top + 4),
                (m.feedback(s.text()), |p| &p.accent),
            )?;
            cmd.pop_clip();
            return self.languages(cmd, s);
        }
        self.modal_body(cmd, (s, m), (x, y, width))?;
        self.modal_buttons(cmd, s, m)
    }
    fn modal_body(
        &mut self,
        cmd: &DrawCommand,
        (s, m): (&Controls, &Modal),
        (x, y, width): (i32, i32, i32),
    ) -> Result<()> {
        if let Some(input) = &m.input {
            let field = s.field_bounds();
            let y = y + field[3] - 32;
            cmd.fill(&rect(field), &self.paper);
            cmd.stroke(
                &rect(field),
                if s.focus == Action::Field {
                    &self.control
                } else {
                    &self.rule
                },
                1.,
                None,
            );
            self.input_text(cmd, input, field)?;
            cmd.push_clip(rect([x + 16, y + 92, width - 32, 24]));
            self.text(cmd, (x + 16, y + 92), (m.feedback(s.text()), |p| &p.accent))?;
            cmd.pop_clip();
        } else if m.object.is_some() {
            for (line, dy) in m.message.lines().zip([46, 66, 86]) {
                let layout =
                    self.fitted_caption(line, ((width - 32) as f32, 20.), TextAlignment::Leading)?;
                cmd.fill(
                    &layout.position(((x + 16) as f32, (y + dy) as f32)),
                    &self.ink,
                );
            }
        } else {
            let layout = self.factory.create_text_layout(
                &m.message,
                &self.font,
                TextAlignment::Leading,
                Some(((width - 32) as f32, 58_f32).into()),
            )?;
            cmd.push_clip(rect([x + 16, y + 46, width - 32, 58]));
            cmd.fill(
                &layout.position(((x + 16) as f32, (y + 46) as f32)),
                &self.ink,
            );
            cmd.pop_clip();
        }
        Ok(())
    }
    fn object_rows(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        p: &crate::object_panel::ObjectPanel,
    ) -> Result<()> {
        let [x, y, _, _] = crate::list_cursor::ListCursor::frame(s.width, s.height);
        let lines = [p.heading(s.text()), p.reference.clone()];
        for (offset, line) in [-10, 22].into_iter().zip(&lines) {
            let label = self.fitted_caption(line, (446., 23.), TextAlignment::Leading)?;
            cmd.fill(
                &label.position(((x + 16) as f32, (y + offset) as f32)),
                if offset < 0 {
                    &self.control
                } else {
                    &self.muted
                },
            );
        }
        self.list_rows(cmd, s, &p.cursor)
    }
    fn boolean_choices(&mut self, cmd: &DrawCommand, s: &Controls, m: &Modal) -> Result<()> {
        let [x, y, _, _] = Modal::frame(s.width, s.height);
        let info = self.fitted_caption(&m.message, (178., 21.), TextAlignment::Leading)?;
        cmd.fill(
            &info.position(((x + 222) as f32, (y - 52) as f32)),
            &self.muted,
        );
        for &a in s.actions() {
            let Action::BooleanChoice(value) = a else {
                continue;
            };
            let selected = m.choice == value;
            let bounds = a.bounds(s.width, s.height);
            let face = rect(bounds);
            cmd.fill(&face, if selected { &self.focus } else { &self.paper });
            cmd.stroke(
                &face,
                if s.hover == Some(a) || s.focus == a {
                    &self.control
                } else {
                    &self.rule
                },
                1.,
                None,
            );
            let label = m.choice_label(value, s.text());
            if selected {
                cmd.fill(&rect([bounds[0], bounds[1], 3, bounds[3]]), &self.control);
                self.text(cmd, (bounds[0] + 12, bounds[1] + 7), ("✓", |p| &p.control))?;
            }
            self.text(cmd, (bounds[0] + 37, bounds[1] + 7), (label, |p| &p.ink))?;
        }
        Ok(())
    }

    fn store_fields(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        item: &crate::store_entry::StoreEntry,
    ) -> Result<()> {
        for field in crate::store_setting::StoreSetting::ALL {
            let a = Action::StoreSetting(field);
            let bounds = a.bounds(s.width, s.height);
            let [x, y, w, _] = bounds;
            let active = s.focus == a || s.hover == Some(a);
            cmd.fill(
                &rect(bounds),
                if active { &self.focus } else { &self.paper },
            );
            cmd.stroke(
                &rect(bounds),
                if active { &self.control } else { &self.rule },
                1.,
                None,
            );
            let (label, value) = field.display(&item.attributes, s.text());
            let title = self.property_caption(label, w - 27)?;
            let text = self.property_caption(value, w - 16)?;
            cmd.fill(
                &title.position(((x + 8) as f32, (y + 6) as f32)),
                &self.muted,
            );
            cmd.fill(&text.position(((x + 8) as f32, (y + 29) as f32)), &self.ink);
            self.text(cmd, (x + w - 16, y + 5), ("›", |p| &p.control))?;
        }
        Ok(())
    }
    fn parameter_tabs(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        p: &crate::parameter_panel::ParameterPanel,
    ) -> Result<()> {
        let [x, y, _, _] = crate::list_cursor::ListCursor::frame(s.width, s.height);
        let t = s.text();
        let heading = self.fitted_caption(p.heading(), (270., 21.), TextAlignment::Leading)?;
        cmd.fill(
            &heading.position(((x + 140) as f32, (y - 53) as f32)),
            &self.muted,
        );
        if let Some(d) = &p.details {
            let name = d.item.name.as_deref().unwrap_or(t.io_unnamed);
            let line = self.fitted_caption(name, (446., 24.), TextAlignment::Leading)?;
            cmd.fill(
                &line.position(((x + 16) as f32, (y - 10) as f32)),
                &self.ink,
            );
            let hint = d.protected.unwrap_or(t.edit);
            let info = self.fitted_caption(hint, (446., 21.), TextAlignment::Leading)?;
            cmd.fill(
                &info.position(((x + 16) as f32, (y + 22) as f32)),
                &self.muted,
            );
            return Ok(());
        }
        self.draw_tabs(cmd, s, p)?;
        let width = if let Some(sets) = &p.sets {
            sets.hint_width()
        } else if p.links.is_some() {
            446.
        } else {
            160.
        };
        let line = self.fitted_caption(&p.hint(t), (width, 21.), TextAlignment::Leading)?;
        cmd.fill(
            &line.position(((x + 16) as f32, (y + 22) as f32)),
            &self.muted,
        );
        Ok(())
    }
    fn draw_tabs(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        p: &crate::parameter_panel::ParameterPanel,
    ) -> Result<()> {
        let t = s.text();
        for input in [true, false] {
            let a = Action::IoTab(input);
            let b = a.bounds(s.width, s.height);
            cmd.fill(
                &rect(b),
                if p.left() == input {
                    &self.focus
                } else {
                    &self.paper
                },
            );
            cmd.stroke(
                &rect(b),
                if s.focus == a || s.hover == Some(a) {
                    &self.control
                } else {
                    &self.rule
                },
                1.,
                None,
            );
            if p.left() == input {
                cmd.fill(&rect([b[0], b[1] + b[3] - 3, b[2], 3]), &self.control);
            }
            self.centered(cmd, b, (&p.tab(input, t), |p| &p.ink))?;
        }
        Ok(())
    }
    fn store_rows(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        p: &crate::store_picker::StorePicker,
    ) -> Result<()> {
        let [x, y, _, _] = p.panel(s.width, s.height);
        let target = if p.managing()
            && let Some(item) = p.chosen_store()
        {
            self.store_fields(cmd, s, item)?;
            item.id.as_str()
        } else {
            s.modal.as_ref().map_or("", |m| m.message.as_str())
        };
        let short = self.fitted_caption(target, (176., 21.), TextAlignment::Leading)?;
        cmd.fill(
            &short.position(((x + 224) as f32, (y + 11) as f32)),
            &self.muted,
        );
        self.list_rows(cmd, s, &p.cursor)
    }
    fn list_rows(
        &mut self,
        cmd: &DrawCommand,
        s: &Controls,
        p: &crate::list_cursor::ListCursor,
    ) -> Result<()> {
        let [x, y, _, h] = crate::list_cursor::ListCursor::frame(s.width, s.height);
        self.centered(
            cmd,
            [x + 56, y + h - 44, 76, 28],
            (&p.position(), |p| &p.muted),
        )?;
        for &a in s.actions() {
            let bounds = a.bounds(s.width, s.height);
            if let Action::ListRow(i) = a {
                let Some((name, id)) = s.list_row(i) else {
                    continue;
                };
                cmd.fill(
                    &rect(bounds),
                    if p.selected(i) {
                        &self.focus
                    } else {
                        &self.paper
                    },
                );
                self.list_caption(cmd, bounds, (&name, &id, p.selected(i)))?;
            } else if let Action::ListPage(next) = a {
                let label = if next { "→" } else { "←" };
                self.centered(
                    cmd,
                    bounds,
                    (
                        label,
                        if s.enabled(a) {
                            |p| &p.ink
                        } else {
                            |p| &p.muted
                        },
                    ),
                )?;
            } else {
                continue;
            }
            let active = s.focus == a || s.hover == Some(a);
            cmd.stroke(
                &rect(bounds),
                if active { &self.control } else { &self.rule },
                1.,
                None,
            );
        }
        Ok(())
    }
    fn list_caption(
        &self,
        cmd: &DrawCommand,
        [x, y, w, h]: [i32; 4],
        (name, id, selected): (&str, &str, bool),
    ) -> Result<()> {
        if selected {
            cmd.fill(&rect([x, y, 3, h]), &self.control);
        }
        let name = self.property_caption(name, w - 26)?;
        cmd.fill(
            &name.position((
                (x + 12) as f32,
                (y + if id.is_empty() {
                    (h - 20) / 2
                } else {
                    (h - 40).max(0) / 2
                }) as f32,
            )),
            &self.ink,
        );
        if !id.is_empty() {
            let label = self.fitted_caption(id, ((w - 26) as f32, 21.), TextAlignment::Leading)?;
            cmd.fill(
                &label.position(((x + 12) as f32, (y + h / 2) as f32)),
                &self.muted,
            );
        }
        Ok(())
    }
    fn languages(&mut self, cmd: &DrawCommand, s: &Controls) -> Result<()> {
        for &action in s.actions() {
            let bounds = action.bounds(s.width, s.height);
            let face = rect(bounds);
            let selected = s
                .editor
                .as_ref()
                .is_some_and(|e| action == Action::Draw(crate::tool::Tool::Choose(e.language)));
            let label = if let Action::Draw(crate::tool::Tool::Choose(lang)) = action {
                lang.text().name
            } else {
                s.text().cancel
            };
            cmd.fill(
                &face,
                if selected || s.hover == Some(action) {
                    &self.focus
                } else {
                    &self.paper
                },
            );
            cmd.stroke(
                &face,
                if s.focus == action {
                    &self.control
                } else {
                    &self.rule
                },
                1.,
                None,
            );
            if selected {
                cmd.fill(&rect([bounds[0], bounds[1], 3, bounds[3]]), &self.control);
            }
            self.centered(cmd, bounds, (label, |p| &p.ink))?;
        }
        Ok(())
    }
    fn modal_buttons(&self, cmd: &DrawCommand, s: &Controls, m: &Modal) -> Result<()> {
        let buttons =
            crate::set_action::SetAction::ALL.map(|b| (Action::Set(b), b.label(s.text())));
        for (a, label) in [
            (Action::Keep, s.text().save),
            (Action::StoreDelete, s.text().delete),
            (Action::AddReference, s.text().object_add),
            (Action::IoLocate, s.text().io_locate),
            (Action::IoLinks, s.text().io_links),
            (Action::Properties, s.properties_label()),
            (Action::IoDetails, s.text().edit),
            (Action::IoDelete, s.text().delete),
            (Action::Accept, m.accept_label(s.text())),
            (Action::Dismiss, m.dismiss_label(s.text())),
        ]
        .into_iter()
        .chain(buttons)
        {
            if !s.actions().contains(&a) {
                continue;
            }
            let primary = a == Action::Keep
                || (a == Action::Accept
                    && (m.value().is_some() || m.choosing_boolean() || m.panel().is_some()));
            self.dialog_button(cmd, s, (a, label, primary))?;
        }
        Ok(())
    }
    fn dialog_button(
        &self,
        cmd: &DrawCommand,
        s: &Controls,
        (a, label, primary): (Action, &str, bool),
    ) -> Result<()> {
        let bounds = a.bounds(s.width, s.height);
        let shape = rect(bounds);
        let checked = if let Action::Set(button) = a {
            s.panel()
                .and_then(|p| p.sets.as_ref())
                .and_then(|p| p.toggle(button))
                .unwrap_or(false)
        } else {
            false
        };
        let primary = checked || primary;
        cmd.fill(
            &shape,
            if checked || s.hover == Some(a) {
                &self.focus
            } else {
                &self.paper
            },
        );
        cmd.stroke(
            &shape,
            if primary || s.focus == a || s.hover == Some(a) {
                &self.control
            } else {
                &self.rule
            },
            1.,
            None,
        );
        if s.focus == a {
            cmd.fill(
                &rect([bounds[0] + 1, bounds[1] + 1, 2, bounds[3] - 2]),
                &self.control,
            );
        }
        self.centered(
            cmd,
            bounds,
            (
                label,
                if !s.enabled(a) {
                    |p| &p.muted
                } else if primary {
                    |p| &p.control
                } else {
                    |p| &p.ink
                },
            ),
        )?;
        Ok(())
    }

    fn field_layout(
        &self,
        input: &Input,
        (start, text): (usize, &str),
        w: i32,
    ) -> Result<(TextLayout, f32)> {
        let layout =
            self.factory
                .create_text_layout(text, &self.font, TextAlignment::Leading, None)?;
        let scroll = if (start..=start + text.len()).contains(&input.caret) {
            (offset(&layout, text, input.caret - start)? - w as f32 + 3.).max(0.)
        } else {
            0.
        };
        Ok((layout, scroll))
    }
    pub(crate) fn field_hit(&self, input: &Input, (x, y, w): (i32, i32, i32)) -> Result<usize> {
        let Some((start, text)) = input.rows().nth((y.max(0) / Input::LINE_HEIGHT) as usize) else {
            return Ok(input.text.len());
        };
        if text.is_empty() {
            return Ok(start);
        }
        let (layout, scroll) = self.field_layout(input, (start, text), w)?;
        let hit = layout.hit_test((x as f32 + scroll, 8_f32))?;
        let mut units = 0;
        for (i, c) in text.char_indices() {
            units += c.len_utf16();
            if units > hit.text_position {
                return Ok(start + i + if hit.trailing_hit { c.len_utf8() } else { 0 });
            }
        }
        Ok(start + text.len())
    }

    fn input_text(&self, cmd: &DrawCommand, input: &Input, [x, y, w, h]: [i32; 4]) -> Result<()> {
        cmd.push_clip(rect([x + 6, y + 1, w - 12, h - 2]));
        let mut top = (y + 5) as f32;
        for (start, text) in input.rows() {
            let (layout, scroll) = self.field_layout(input, (start, text), w - 16)?;
            let base = (x + 8) as f32 - scroll;
            let range = input.selection();
            let local = |at: usize| at.saturating_sub(start).min(text.len());
            let left = offset(&layout, text, local(range.start))?;
            let right = offset(&layout, text, local(range.end))?;
            if right > left {
                cmd.fill(
                    &Rect::new((base + left, top), (right - left, 22_f32)),
                    &self.focus,
                );
            }
            cmd.fill(&layout.position((base, top)), &self.ink);
            if (start..=start + text.len()).contains(&input.caret) {
                let caret = offset(&layout, text, input.caret - start)?;
                cmd.fill(
                    &Rect::new((base + caret, top), (1.5_f32, 21_f32)),
                    &self.control,
                );
            }
            top += Input::LINE_HEIGHT as f32;
        }
        cmd.pop_clip();
        Ok(())
    }
}
