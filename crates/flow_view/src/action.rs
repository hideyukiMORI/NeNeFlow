#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Draw(crate::tool::Tool),
    Resume,
    Field,
    Dismiss,
    Accept,
    Keep,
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
    pub(super) const ALL: [Self; 13] = [
        Self::Old,
        Self::New,
        Self::Swap,
        Self::Origin,
        Self::Compare,
        Self::Cancel,
        Self::Filter,
        Self::Themes,
        Self::Resume,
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
        Self::ALL
            .into_iter()
            .chain(Self::PICKER)
            .chain(crate::tool::Tool::ACTIONS)
            .chain(crate::modal::Modal::INPUT)
            .chain([Self::Keep])
    }

    pub(super) fn drawer_left(w: i32) -> i32 {
        if w < 700 { 0 } else { w - 460 }
    }

    pub(super) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let [mx, my, mw, mh] = crate::modal::Modal::frame(w, h);
        let column = (w - 64) / 2;
        let left = Self::drawer_left(w) + 18;
        let stride = (w - left - 14) / 5;
        match self {
            Self::Field => [mx + 16, my + 56, mw - 32, 32],
            Self::Dismiss => [mx + mw - 104, my + mh - 44, 88, 28],
            Self::Keep => [mx + mw - 296, my + mh - 44, 88, 28],
            Self::Accept => [mx + mw - 200, my + mh - 44, 88, 28],
            Self::Draw(tool) => tool.bounds(w, h),
            Self::Resume => [w - 174, 4, 82, 26],
            Self::Old => [12, 40, column, 28],
            Self::New => [w - 12 - column, 40, column, 28],
            Self::Swap => [w / 2 - 16, 40, 32, 28],
            Self::Origin => [12, 74, 166, 26],
            Self::Filter => [186, 74, 128, 26],
            Self::Compare => [w - 164, 74, 84, 26],
            Self::Cancel => [w - 74, 74, 62, 26],
            Self::Previous => [270, 4, 50, 26],
            Self::Next => [424, 4, 50, 26],
            Self::Themes => [w - 84, 4, 72, 26],
            Self::Base(i) => [
                left + stride * (i % 5) as i32,
                100 + 32 * (i / 5) as i32,
                stride - 3,
                28,
            ],
            Self::Accent(i) => [left + stride * i as i32, 292, stride - 3, 28],
            Self::Reset => [left, h - 46, 100, 30],
            Self::Back => [w - 204, h - 46, 94, 30],
            Self::Apply => [w - 102, h - 46, 84, 30],
            Self::Up => [w - 38, h - 94, 26, 26],
            Self::Down => [w - 38, h - 64, 26, 26],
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
fn theme_drawer_is_full_width_only_below_700() {
    for (width, left) in [(680, 0), (699, 0), (700, 240), (1060, 600), (1536, 1076)] {
        assert_eq!(Action::drawer_left(width), left);
        for a in Action::PICKER {
            let [x, y, w, h] = a.bounds(width, 530);
            assert!(x >= left && x + w <= width && y >= 0 && y + h <= 530);
            assert!(Action::find(&Action::PICKER, width, 530, (x + w - 1, y + h - 1)) == Some(a));
        }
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
