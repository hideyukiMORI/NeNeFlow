use alloc::{string::String, vec::Vec};
pub(super) struct Selection {
    starts: Vec<usize>,
    cursor: usize,
}
impl Selection {
    pub(super) fn none() -> Self {
        Self {
            starts: Vec::new(),
            cursor: 0,
        }
    }
    pub(super) fn from_sections(lines: &[String]) -> Self {
        let mut starts = Vec::new();
        let mut start = 0;
        for (i, line) in lines.iter().enumerate() {
            if line.is_empty() {
                starts.push(start);
                start = i + 1;
            }
        }
        Self { starts, cursor: 0 }
    }
    pub(super) fn jump(&mut self, delta: isize) -> usize {
        self.cursor = self
            .cursor
            .saturating_add_signed(delta)
            .min(self.starts.len().saturating_sub(1));
        self.start().unwrap_or(0)
    }
    pub(super) fn start(&self) -> Option<usize> {
        self.starts.get(self.cursor).copied()
    }
    pub(super) fn number(&self) -> usize {
        self.start().map_or(0, |_| self.cursor + 1)
    }
    pub(super) fn count(&self) -> usize {
        self.starts.len()
    }
}

#[test]
fn section_navigation_stops_at_both_ends() {
    let lines = alloc::vec![
        "first".into(),
        "before".into(),
        "after".into(),
        "".into(),
        "second".into(),
        "only".into(),
        "".into(),
        "limits".into()
    ];
    let mut selection = Selection::from_sections(&lines);
    assert_eq!(selection.count(), 2);
    assert_eq!(selection.jump(-1), 0);
    assert_eq!(selection.jump(1), 4);
    assert_eq!(selection.number(), 2);
    assert_eq!(selection.jump(1), 4);
    assert_eq!(selection.jump(-1), 0);
    assert_eq!(Selection::from_sections(&["no changes".into()]).number(), 0);
}
