use super::Painter;
use alloc::rc::Rc;
use alloc::{format, string::String};
use mltg::{Result, TextAlignment, TextLayout};

impl Painter {
    pub(super) fn node_caption(&self, label: &str, zoom: i32) -> Result<Rc<TextLayout>> {
        if zoom >= 50 {
            return self.route_caption(label);
        }
        self.small_caption(label, (96., 30.)).map(Rc::new)
    }
    pub(super) fn route_caption(&self, label: &str) -> Result<Rc<TextLayout>> {
        if let Some(layout) = self.route_cache.borrow().get(label) {
            return Ok(layout.clone());
        }
        let layout = Rc::new(self.fitted_caption(label, (112., 38.), TextAlignment::Center)?);
        let mut cache = self.route_cache.borrow_mut();
        if cache.len() < 512 && label.len() <= 1024 {
            cache.insert(label.into(), layout.clone());
        }
        Ok(layout)
    }

    pub(super) fn fitted_caption(
        &self,
        text: &str,
        (w, h): (f32, f32),
        align: TextAlignment,
    ) -> Result<TextLayout> {
        self.fit_text(text, (w, h), (&self.font, align, abbreviate))
    }

    pub(in crate::painter) fn small_caption(
        &self,
        text: &str,
        size: (f32, f32),
    ) -> Result<TextLayout> {
        self.fit_text(
            text,
            size,
            (&self.small_task, TextAlignment::Center, prefix),
        )
    }

    pub(super) fn annotation_caption(&self, text: &str, size: (f32, f32)) -> Result<TextLayout> {
        let font = if size.1 < 32. {
            &self.small_task
        } else {
            &self.font
        };
        self.fit_text(text, size, (font, TextAlignment::Leading, prefix))
    }

    fn fit_text(
        &self,
        text: &str,
        (w, h): (f32, f32),
        (font, align, shorten): (
            &mltg::TextFormat,
            TextAlignment,
            impl Fn(&str, usize) -> String,
        ),
    ) -> Result<TextLayout> {
        let measure = |s: &str| -> Result<TextLayout> {
            let mut layout =
                self.factory
                    .create_text_layout(s, font, align, Some((w, h).into()))?;
            layout.reset_size();
            Ok(layout)
        };
        let fits = |t: &TextLayout| t.size().width <= w && t.size().height <= h;
        let length = text.chars().take(257).count();
        if length <= 256 {
            let full = measure(text)?;
            if fits(&full) {
                return Ok(full);
            }
        }
        let mut low = 0;
        let mut high = length;
        let mut best = measure("…")?;
        while low + 1 < high {
            let keep = (low + high) / 2;
            let next = measure(&shorten(text, keep))?;
            if fits(&next) {
                best = next;
                low = keep;
            } else {
                high = keep;
            }
        }
        Ok(best)
    }
}

fn prefix(value: &str, keep: usize) -> String {
    let end = value
        .char_indices()
        .nth(keep)
        .map_or(value.len(), |(i, _)| i);
    let text = &value[..end];
    let digit = |c: char| c.is_numeric() || matches!(c, ',' | '.' | '，' | '．');
    let text = if value[end..].starts_with(digit) {
        text.trim_end_matches(digit)
    } else {
        text
    };
    format!("{}…", text.trim_end())
}

#[test]
fn task_prefix_keeps_the_verb_and_whole_numbers() {
    assert_eq!(prefix("Scan QR code", 5), "Scan…");
    assert_eq!(prefix("入庫 1,200個", 6), "入庫…");
    assert_eq!(prefix("𠮷野へ依頼", 3), "𠮷野へ…");
}

// 条件の末尾にある比較対象も残す。省略位置で数字の列を分断しない。
fn abbreviate(value: &str, keep: usize) -> String {
    let head = keep / 3;
    let tail = keep - head;
    let left = value
        .char_indices()
        .nth(head)
        .map_or(value.len(), |(i, _)| i);
    let right = value
        .char_indices()
        .rev()
        .nth(tail)
        .map_or(0, |(i, ch)| i + ch.len_utf8());
    let (prefix, suffix) = (&value[..left], &value[right..]);
    let digit = |c: char| {
        c.is_ascii_digit() || ('０'..='９').contains(&c) || matches!(c, ',' | '.' | '，' | '．')
    };
    let prefix = if value[left..].starts_with(digit) {
        prefix.trim_end_matches(digit)
    } else {
        prefix
    };
    let suffix = if value[..right].ends_with(digit) {
        suffix.trim_start_matches(digit)
    } else {
        suffix
    };
    format!("{}…{}", prefix.trim_end(), suffix.trim_start())
}

#[test]
fn abbreviated_conditions_keep_ends_without_partial_amounts() {
    let s = "予算外の支出で、申請金額が100万円以上となる場合";
    assert_eq!(abbreviate(s, 18), "予算外の支出…100万円以上となる場合");
    assert!(!abbreviate(s, 15).contains("…00万円"));
    assert_eq!(abbreviate("甲乙丙丁戊𠮷野", 3), "甲…𠮷野");
}
