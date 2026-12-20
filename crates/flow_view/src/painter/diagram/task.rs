use super::Painter;
use mltg::{Result, TextAlignment, TextLayout};

impl Painter {
    pub(super) fn task_layout(&self, name: &str, width: f32, height: f32) -> Result<TextLayout> {
        let mut layout =
            self.factory
                .create_text_layout(name, &self.task, TextAlignment::Center, None)?;
        let goal = balanced_width(name, layout.size().width, width, |i| {
            layout
                .text_position_to_point(i, false)
                .ok()
                .map(|point| point.x)
        });
        layout.set_size((width, height));
        if let Some(goal) = goal {
            layout.reset_size();
            let original_height = layout.size().height;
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
