use super::Painter;
use mltg::{Rect, Result, TextAlignment, TextLayout};

impl Painter {
    pub(super) fn draw_task(
        &self,
        cmd: &mltg::DrawCommand,
        ((x, y), (r, b)): ((f32, f32), (f32, f32)),
        (symbol, name, stroke_color): (crate::node_symbol::NodeSymbol, &str, &mltg::Brush),
    ) -> Result<()> {
        let kind = symbol.kind;
        let area = Rect::from_points((x, y), (r, b));
        let (w, h) = (r - x, b - y);
        let shape = mltg::rounded_rect(area, (2_f32, 2_f32));
        cmd.fill(&shape, &self.panel);
        cmd.stroke(
            &shape,
            stroke_color,
            if kind.is_call() { 3.5 } else { 1.5 },
            None,
        );
        let size = crate::projection::task_mark_size(kind, w.into(), h.into()) as f32;
        let inset = size * 1.25;
        if size >= 5. {
            self.task_symbol(
                cmd,
                (x + size / 4., y + size / 4., size),
                (kind, stroke_color),
            );
        }
        let bottom = crate::projection::LoopLayout::new(symbol.repeat, false, w.into(), h.into())
            .map_or(0., |l| l.height());
        let [dx, dy, tw, th] = crate::projection::task_text_rect(
            symbol.insets,
            (w.into(), h.into()),
            (inset.into(), bottom),
        )
        .map(|v| v as f32);
        let minimum = if symbol.repeat.is_some() || symbol.insets != [0.; 4] {
            14.
        } else {
            18.
        };
        if th >= minimum && tw >= 18. {
            let (x, y) = (x + dx, y + dy);
            let layout = self.task_layout(name, tw, th)?;
            let left = x + (tw - layout.size().width) / 2.;
            cmd.push_clip(Rect::from_points((x, y), (x + tw, y + th)));
            cmd.fill(&layout.position((left, y)), &self.ink);
            cmd.pop_clip();
        }
        Ok(())
    }

    pub(in crate::painter) fn task_symbol(
        &self,
        cmd: &mltg::DrawCommand,
        (x, y, size): (f32, f32, f32),
        (kind, ink): (flow_domain::NodeKind, &mltg::Brush),
    ) {
        if kind.message_direction().is_some() {
            self.envelope(cmd, (x + size / 2., y + size / 2., size / 20.), (kind, ink));
            return;
        }
        let point =
            |(a, b): (u8, u8)| (x + f32::from(a) * size / 20., y + f32::from(b) * size / 20.);
        for outline in crate::projection::task_mark(kind) {
            for pair in outline.windows(2) {
                cmd.stroke(
                    &mltg::line(point(pair[0]), point(pair[1])),
                    ink,
                    (size / 14.).max(1.),
                    None,
                );
            }
        }
    }

    pub(super) fn task_layout(&self, name: &str, width: f32, height: f32) -> Result<TextLayout> {
        let compact = || -> Result<TextLayout> {
            let w = (width - 4.).max(1.);
            let mut text = self.small_caption(name, (w, height))?;
            text.set_size((w, height));
            Ok(text)
        };
        if (height < 40. && width < 80.) || name.chars().nth(256).is_some() {
            return compact();
        }
        let width = width - 12.;
        let mut layout =
            self.factory
                .create_text_layout(name, &self.task, TextAlignment::Center, None)?;
        if layout.size().height > height {
            return compact();
        }
        let goal = balanced_width(name, layout.size().width, width, |i| {
            layout
                .text_position_to_point(i, false)
                .ok()
                .map(|point| point.x)
        });
        layout.set_size((width, height));
        layout.reset_size();
        let original_height = layout.size().height;
        if original_height > height || layout.size().width > width {
            return compact();
        }
        layout.set_size((width, height));
        if let Some(goal) = goal {
            layout.set_size((goal, height));
            layout.reset_size();
            let fits =
                layout.size().height <= original_height.min(height) && layout.size().width <= goal;
            layout.set_size((if fits { goal } else { width }, height));
        }
        Ok(layout)
    }
}

// 改行文字を挿入せず、DirectWrite の禁則処理に渡す行幅だけを調整する。
fn balanced_width(
    name: &str,
    natural: f32,
    width: f32,
    measure: impl FnOnce(usize) -> Option<f32>,
) -> Option<f32> {
    if natural <= width || name.contains(['\r', '\n']) {
        return None;
    }
    if !name.chars().any(|c| matches!(c, 'ぁ'..='ヿ' | '一'..='鿿')) {
        return None;
    }
    let lines = (natural / width).ceil() as usize;
    let split = first_line_end(name, lines);
    let first = measure(split)?;
    let remaining = (natural - first) / (lines - 1) as f32;
    let goal = first.max(remaining) + 1.;
    (goal < width).then_some(goal)
}

// 中央付近の助詞を前の行へ。DirectWrite の位置は UTF-16 単位。
fn first_line_end(name: &str, lines: usize) -> usize {
    let mut columns = name.chars().count().div_ceil(lines);
    if lines == 2
        && columns >= 4
        && let Some(end) = name
            .chars()
            .take(columns + 1)
            .enumerate()
            .find_map(|(i, c)| (i + 1 >= columns && "がをにはでとへ".contains(c)).then_some(i + 1))
    {
        columns = end;
    }
    name.chars().take(columns).map(char::len_utf16).sum()
}

#[test]
fn task_lines_balance_japanese_and_count_utf16_positions() {
    assert_eq!(first_line_end("経理が内容を確認する", 2), 6);
    assert_eq!(first_line_end("所属長が承認する", 2), 4);
    assert_eq!(first_line_end("申請内容確認結果登録", 2), 5);
    assert_eq!(first_line_end("𠮷野が申請する", 3), 4);
}
#[test]
fn task_uses_measured_advances_and_honours_existing_lines() {
    let measure = |i| if i == 6 { Some(81.) } else { None };
    let name = "経理が内容を確認する";
    assert_eq!(balanced_width(name, 130., 126., measure), Some(82.));
    assert_eq!(balanced_width(name, 130., 140., measure), None);
    assert_eq!(
        balanced_width("経理が内容を\n確認する", 130., 126., measure),
        None
    );
    assert_eq!(
        balanced_width("Confirm expenses", 130., 126., |_| Some(62.)),
        None
    );
    assert_eq!(balanced_width(name, 130., 126., |_| None), None);
}
