#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Old,
    New,
    Swap,
    Origin,
    Compare,
    Cancel,
    Filter,
    Up,
    Down,
    Previous,
    Next,
}

impl Action {
    pub(super) const ALL: [Self; 11] = [
        Self::Old,
        Self::New,
        Self::Swap,
        Self::Origin,
        Self::Compare,
        Self::Cancel,
        Self::Filter,
        Self::Up,
        Self::Down,
        Self::Previous,
        Self::Next,
    ];

    pub(super) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let column = (w - 100) / 2;
        match self {
            Self::Old => [20, 68, column, 52],
            Self::New => [w - 20 - column, 68, column, 52],
            Self::Swap => [w / 2 - 21, 74, 42, 40],
            Self::Origin => [20, 132, 264, 36],
            Self::Compare => [w - 208, 132, 100, 36],
            Self::Cancel => [w - 98, 132, 78, 36],
            Self::Filter => [294, 132, 152, 36],
            Self::Previous => [312, 6, 62, 36],
            Self::Next => [490, 6, 62, 36],
            Self::Up => [w - 58, h - 124, 36, 36],
            Self::Down => [w - 58, h - 82, 36, 36],
        }
    }

    pub(super) fn hit(w: i32, h: i32, x: i32, y: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|action| {
            let [a, b, width, height] = action.bounds(w, h);
            (a..a + width).contains(&x) && (b..b + height).contains(&y)
        })
    }
}

#[test]
fn pointer_hits_only_the_painted_control() {
    for (width, height) in [(680, 420), (1060, 680), (1536, 910)] {
        for action in Action::ALL {
            let [x, y, w, h] = action.bounds(width, height);
            assert!(x >= 0 && y >= 0 && x + w <= width && y + h <= height);
            assert!(Action::hit(width, height, x, y) == Some(action));
            assert!(Action::hit(width, height, x + w - 1, y + h - 1) == Some(action));
            assert!(Action::hit(width, height, x + w, y + h) != Some(action));
        }
    }
}
