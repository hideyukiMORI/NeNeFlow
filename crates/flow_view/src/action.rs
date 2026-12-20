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
    Themes,
    Base(usize),
    Accent(usize),
    Reset,
    Back,
    Apply,
}

impl Action {
    pub(super) const ALL: [Self; 12] = [
        Self::Old,
        Self::New,
        Self::Swap,
        Self::Origin,
        Self::Compare,
        Self::Cancel,
        Self::Filter,
        Self::Themes,
        Self::Up,
        Self::Down,
        Self::Previous,
        Self::Next,
    ];

    pub(super) const PICKER: [Self; 33] = {
        let mut actions = [Self::Apply; 33];
        let mut i = 0;
        while i < 25 {
            actions[i] = Self::Base(i);
            i += 1;
        }
        while i < 30 {
            actions[i] = Self::Accent(i - 25);
            i += 1;
        }
        actions[30] = Self::Reset;
        actions[31] = Self::Back;
        actions
    };

    pub(super) fn all_actions() -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().chain(Self::PICKER)
    }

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
            Self::Themes => [w - 110, 6, 90, 36],
            Self::Base(i) => [
                w / 2 - 312 + 125 * (i % 5) as i32,
                h / 2 - 147 + 48 * (i / 5) as i32,
                118,
                40,
            ],
            Self::Accent(i) => [w / 2 - 312 + 125 * i as i32, h / 2 + 125, 118, 40],
            Self::Reset => [w / 2 - 312, h / 2 + 192, 144, 40],
            Self::Back => [w / 2 + 54, h / 2 + 192, 128, 40],
            Self::Apply => [w / 2 + 194, h / 2 + 192, 112, 40],
            Self::Up => [w - 58, h - 124, 36, 36],
            Self::Down => [w - 58, h - 82, 36, 36],
        }
    }

    pub(super) fn hit(w: i32, h: i32, x: i32, y: i32) -> Option<Self> {
        Self::find(&Self::ALL, w, h, (x, y))
    }

    pub(super) fn find(actions: &[Self], w: i32, h: i32, (x, y): (i32, i32)) -> Option<Self> {
        actions.iter().copied().find(|action| {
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
