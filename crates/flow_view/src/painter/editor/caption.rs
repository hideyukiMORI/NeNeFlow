use super::Painter;
use alloc::rc::Rc;
use alloc::{format, string::String};
use mltg::{Result, TextAlignment, TextLayout};

impl Painter {
    pub(super) fn implicit_caption(
        &self,
        name: &str,
        zoom: i32,
        (width, space): (f32, f32),
    ) -> Result<Rc<TextLayout>> {
        let original = self.node_caption(name, zoom)?;
        let fits = original.size().width <= width;
        if fits && original.size().height <= space {
            return Ok(original);
        }
        if space < 30. {
            return self.property_caption(name, width as i32).map(Rc::new);
        }
        if zoom < 50 {
            return self.small_caption(name, (width, 30.)).map(Rc::new);
        }
        self.fitted_caption(name, (width, space.min(38.)), TextAlignment::Center)
            .map(Rc::new)
    }

    pub(super) fn narrow_lane_caption(&self, name: &str, (w, h): (f32, f32)) -> Result<TextLayout> {
        self.fit_text(
            name,
            (w, h.min(30.)),
            (&self.small_task, TextAlignment::Center, abbreviate),
        )
    }

    pub(super) fn boundary_caption(
        &self,
        name: &str,
        ((_, t), (_, b)): super::labels::Area,
    ) -> Result<Rc<TextLayout>> {
        if b - t < 24. {
            self.fit_text(
                name,
                (136., 42.),
                (&self.small_task, TextAlignment::Center, abbreviate),
            )
            .map(Rc::new)
        } else {
            self.fitted_caption(name, (154., 55.), TextAlignment::Center)
                .map(Rc::new)
        }
    }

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

    pub(in crate::painter) fn fitted_caption(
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

    pub(in crate::painter) fn property_caption(
        &self,
        text: &str,
        width: i32,
    ) -> Result<TextLayout> {
        self.fit_text(
            &one_line(text),
            (width.max(1) as f32, 21.),
            (&self.font, TextAlignment::Leading, prefix),
        )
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

fn one_line(text: &str) -> alloc::borrow::Cow<'_, str> {
    let separator = |ch| matches!(ch, '\r' | '\n' | '\t' | '\u{85}' | '\u{2028}' | '\u{2029}');
    if !text.contains(separator) {
        return alloc::borrow::Cow::Borrowed(text);
    }
    let mut line = String::with_capacity(text.len());
    let mut gap = false;
    for ch in text.chars() {
        if separator(ch) {
            gap = true;
            continue;
        }
        if gap && !line.is_empty() && !line.ends_with(' ') && ch != ' ' {
            line.push(' ');
        }
        gap = false;
        line.push(ch);
    }
    alloc::borrow::Cow::Owned(line)
}

#[test]
fn property_caption_joins_lines_without_rewriting_spaces_or_unicode() {
    let name = "注文\r\n確認\t担当\u{2028}𠮷野";
    assert_eq!(one_line(name), "注文 確認 担当 𠮷野");
    assert_eq!(one_line("\n受注\n\n処理\r"), "受注 処理");
    assert_eq!(one_line("A \nB  C"), "A B  C");
    assert!(matches!(
        one_line("記号 &  12,300円"),
        alloc::borrow::Cow::Borrowed(_)
    ));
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
