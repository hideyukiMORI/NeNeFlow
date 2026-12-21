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
    pub(super) fn modal(&mut self, cmd: &DrawCommand, s: &Controls, m: &Modal) -> Result<()> {
        let (w, h) = (s.width, s.height);
        let [x, y, width, height] = if m.is_language() {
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
        if let Some(input) = &m.input {
            let field = Action::Field.bounds(w, h);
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
        self.modal_buttons(cmd, s, m)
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
        let (w, h) = (s.width, s.height);
        for (a, label) in [
            (Action::Keep, s.text().save),
            (Action::Accept, m.accept_label(s.text())),
            (Action::Dismiss, s.text().cancel),
        ] {
            if a == Action::Keep && !m.unsaved() {
                continue;
            }
            let bounds = a.bounds(w, h);
            let shape = rect(bounds);
            let primary = a == Action::Keep || (a == Action::Accept && m.input.is_some());
            cmd.fill(
                &shape,
                if s.hover == Some(a) {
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
                (label, if primary { |p| &p.control } else { |p| &p.ink }),
            )?;
        }
        Ok(())
    }

    fn field_layout(&self, input: &Input, w: i32) -> Result<(TextLayout, f32)> {
        let layout = self.factory.create_text_layout(
            &input.text,
            &self.font,
            TextAlignment::Leading,
            None,
        )?;
        let scroll = (offset(&layout, &input.text, input.caret)? - w as f32 + 3.).max(0.);
        Ok((layout, scroll))
    }
    pub(crate) fn field_hit(&self, input: &Input, (x, w): (i32, i32)) -> Result<usize> {
        if input.text.is_empty() {
            return Ok(0);
        }
        let (layout, scroll) = self.field_layout(input, w)?;
        let hit = layout.hit_test((x as f32 + scroll, 8_f32))?;
        let mut units = 0;
        for (i, c) in input.text.char_indices() {
            units += c.len_utf16();
            if units > hit.text_position {
                return Ok(if hit.trailing_hit {
                    i + c.len_utf8()
                } else {
                    i
                });
            }
        }
        Ok(input.text.len())
    }
    fn input_text(&self, cmd: &DrawCommand, input: &Input, [x, y, w, h]: [i32; 4]) -> Result<()> {
        let (layout, scroll) = self.field_layout(input, w - 16)?;
        let base = (x + 8) as f32 - scroll;
        let top = (y + 5) as f32;
        let range = input.selection();
        let start = offset(&layout, &input.text, range.start)?;
        let end = offset(&layout, &input.text, range.end)?;
        cmd.push_clip(rect([x + 6, y + 1, w - 12, h - 2]));
        if !range.is_empty() {
            cmd.fill(
                &Rect::new((base + start, top), (end - start, 22_f32)),
                &self.focus,
            );
        }
        cmd.fill(&layout.position((base, top)), &self.ink);
        let caret = offset(&layout, &input.text, input.caret)?;
        cmd.fill(
            &Rect::new((base + caret, top), (1.5_f32, 21_f32)),
            &self.control,
        );
        cmd.pop_clip();
        Ok(())
    }
}
