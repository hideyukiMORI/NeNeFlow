use alloc::{format, string::String};
#[derive(Debug)]
pub(super) struct Mark {
    label: String,
    interval: Option<(usize, usize)>,
}

impl Mark {
    pub(super) fn new(interval: Option<(usize, usize)>) -> Self {
        let label = match interval {
            Some((a, b)) if a == b => format!("{a}"),
            Some((a, b)) => format!("{a}–{b}"),
            None => String::new(),
        };
        Self { label, interval }
    }

    pub(super) fn label(&self) -> &str {
        &self.label
    }

    pub(super) fn includes(&self, current: usize) -> bool {
        self.interval
            .is_some_and(|(a, b)| (a..=b).contains(&current))
    }
}
