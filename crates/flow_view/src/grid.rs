#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    enabled: bool,
    spacing: u8,
}

impl Grid {
    pub const INITIAL: Self = Self {
        enabled: false,
        spacing: 24,
    };
    pub fn new(enabled: bool, spacing: u8) -> Option<Self> {
        (12..=96)
            .contains(&spacing)
            .then_some(Self { enabled, spacing })
    }
    pub fn enabled(self) -> bool {
        self.enabled
    }
    pub fn spacing(self) -> u8 {
        self.spacing
    }
    pub(crate) fn toggled(self) -> Self {
        Self {
            enabled: !self.enabled,
            ..self
        }
    }
    pub(crate) fn with_input(self, text: &str) -> Option<Self> {
        let digits = text.trim();
        if !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Self::new(self.enabled, digits.parse().ok()?)
    }
}

#[test]
fn spacing_accepts_only_integers_in_range() {
    let on = Grid::INITIAL.toggled();
    for invalid in [
        "", "0", "11", "97", "999", "+24", "-24", "2.4", "2 4", "abc",
    ] {
        assert_eq!(on.with_input(invalid), None);
    }
    for n in 12..=96 {
        assert_eq!(on.with_input(&alloc::format!(" {n} ")), Grid::new(true, n));
    }
}
