#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Draw(crate::tool::Tool),
    Resume,
    Field,
    ListRow(usize),
    ListPage(bool),
    IoTab(bool),
    IoLinks,
    IoLocate,
    AddReference,
    Set(crate::set_action::SetAction),
    Properties,
    IoDetails,
    IoDelete,
    StoreDelete,
    StoreSetting(crate::store_setting::StoreSetting),
    BooleanChoice(Option<bool>),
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
    Search,
    ClearSearch,
    PageBack,
    PageNext,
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

    pub(super) const PICKER: [Self; 27] = {
        let mut actions = [Self::Apply; 27];
        actions[0] = Self::Search;
        let mut i = 1;
        while i <= crate::picker::PAGE {
            actions[i] = Self::Base(i - 1);
            i += 1;
        }
        actions[15] = Self::ClearSearch;
        actions[16] = Self::PageBack;
        actions[17] = Self::PageNext;
        i = 18;
        while i < 24 {
            actions[i] = Self::Accent(i - 18);
            i += 1;
        }
        actions[24] = Self::Reset;
        actions[25] = Self::Back;
        actions
    };

    pub(super) fn all_actions() -> impl Iterator<Item = Self> {
        use crate::book_tool::BookTool as B;
        Self::ALL
            .into_iter()
            .chain(Self::PICKER)
            .chain(
                crate::tool::Tool::ACTIONS
                    .into_iter()
                    .filter(|a| *a != Self::Themes),
            )
            .chain([
                Self::Draw(crate::tool::Tool::Guide(crate::guide_tool::GuideTool::Show)),
                Self::Draw(crate::tool::Tool::Guide(crate::guide_tool::GuideTool::Open)),
            ])
            .chain(crate::guide_tool::GuideTool::ACTIONS)
            .chain(crate::book_tool::BookTool::ACTIONS)
            .chain(
                [B::Restore, B::Owner, B::Due, B::Record, B::Records]
                    .map(|b| Self::Draw(crate::tool::Tool::Book(b))),
            )
            .chain(crate::modal::Modal::INPUT)
            .chain(
                crate::store_picker::StorePicker::ACTIONS
                    .into_iter()
                    .filter(|a| matches!(a, Self::ListRow(_) | Self::ListPage(_))),
            )
            .chain([
                Self::Keep,
                Self::StoreDelete,
                Self::IoLinks,
                Self::IoLocate,
                Self::AddReference,
                Self::Properties,
                Self::IoDetails,
                Self::IoDelete,
            ])
            .chain(crate::set_action::SetAction::ALL.map(Self::Set))
            .chain([Self::IoTab(true), Self::IoTab(false)])
            .chain(crate::store_setting::StoreSetting::ALL.map(Self::StoreSetting))
            .chain(
                crate::store_setting::StoreSetting::OPTIONS
                    .into_iter()
                    .filter(|a| matches!(a, Self::BooleanChoice(_))),
            )
            .chain(
                crate::language::Language::ALL
                    .map(|lang| Self::Draw(crate::tool::Tool::Choose(lang))),
            )
    }

    pub(super) fn drawer_left(w: i32) -> i32 {
        if w < 700 { 0 } else { w - 460 }
    }

    pub(super) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let [mx, my, mw, mh] = crate::modal::Modal::frame(w, h);
        let top = crate::list_cursor::ListCursor::frame(w, h)[1];
        let column = (w - 64) / 2;
        let left = Self::drawer_left(w) + 18;
        let stride = (w - left - 14) / 2;
        let chip = (w - left - 14) / 6;
        match self {
            Self::Field => [mx + 16, my + 56, mw - 32, 32],
            Self::ListRow(row) => crate::list_cursor::ListCursor::row_bounds(w, h, row),
            Self::Set(b) => b.bounds(w, h),
            Self::Properties => [mx + mw - 296, top + 20, 88, 26],
            Self::IoDetails => [mx + mw - 104, top + 20, 88, 26],
            Self::IoTab(input) => [mx + 16 + if input { 0 } else { 228 }, top - 12, 220, 28],
            Self::StoreSetting(field) => [mx + 16 + field.column() * 152, top - 12, 144, 56],
            Self::BooleanChoice(value) => [
                mx + 16,
                my - 12 + crate::store_setting::StoreSetting::choice_index(value) * 39,
                mw - 32,
                34,
            ],
            Self::ListPage(next) => [mx + 16 + if next { 116 } else { 0 }, my + mh - 44, 40, 28],
            Self::Dismiss => [mx + mw - 104, my + mh - 44, 88, 28],
            Self::AddReference => [mx + mw - 340, my + mh - 44, 132, 28],
            Self::Keep | Self::StoreDelete | Self::IoLinks | Self::IoLocate | Self::IoDelete => {
                [mx + mw - 296, my + mh - 44, 88, 28]
            }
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
            Self::Search => [left, 50, w - left - 204, 28],
            Self::ClearSearch => [w - 204, 50, 28, 28],
            Self::PageBack => [w - 158, 50, 32, 28],
            Self::PageNext => [w - 50, 50, 32, 28],
            Self::Base(i) => [
                left + stride * (i % 2) as i32,
                88 + 30 * (i / 2) as i32,
                stride - 4,
                28,
            ],
            Self::Accent(i) => [left + chip * i as i32, 332, chip - 4, 28],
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

    pub(super) fn find(actions: &[Self], w: i32, h: i32, point: (i32, i32)) -> Option<Self> {
        Self::hits(actions, w, h, point).next()
    }

    pub(super) fn hits(
        actions: &[Self],
        w: i32,
        h: i32,
        (x, y): (i32, i32),
    ) -> impl Iterator<Item = Self> {
        actions.iter().copied().filter(move |action| {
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
