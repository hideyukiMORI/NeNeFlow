use crate::{action::Action, tool::Tool};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GuideTool {
    Show,
    Open,
    Back,
    Refresh,
    Previous,
    Next,
    Row(usize),
    Owner,
    Attach,
    Detach,
    Read,
    Transfer,
    Dismiss,
    Locate,
}
impl GuideTool {
    pub(crate) const ROWS: usize = 8;
    pub(crate) const ACTIONS: [Action; 11 + Self::ROWS] = {
        let buttons = [
            Self::Back,
            Self::Refresh,
            Self::Previous,
            Self::Next,
            Self::Owner,
            Self::Attach,
            Self::Detach,
            Self::Read,
            Self::Transfer,
            Self::Dismiss,
            Self::Locate,
        ];
        let mut list = [Action::Draw(Tool::Guide(Self::Back)); 11 + Self::ROWS];
        let mut i = 0;
        while i < list.len() {
            list[i] = Action::Draw(Tool::Guide(if i < buttons.len() {
                buttons[i]
            } else {
                Self::Row(i - buttons.len())
            }));
            i += 1;
        }
        list
    };
    pub(crate) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let [l, _, cw, _] = Tool::Canvas.bounds(w, h);
        let right = l + cw + 12;
        let half = (w - right - 16) / 2;
        match self {
            Self::Show => [right, 363, half, 26],
            Self::Open => [right + half + 4, 363, half, 26],
            Self::Back => [w - 116, 5, 104, 26],
            Self::Refresh => [12, 42, 98, 26],
            Self::Previous => [w - 142, 42, 62, 26],
            Self::Next => [w - 76, 42, 64, 26],
            Self::Row(i) => [12, 108 + 26 * i as i32, w - 24, 26],
            Self::Owner => [12, h - 44, 96, 28],
            Self::Attach => [114, h - 44, 114, 28],
            Self::Detach => [234, h - 44, 100, 28],
            Self::Read => [340, h - 44, 112, 28],
            Self::Locate => [w - 120, h - 44, 108, 28],
            Self::Transfer => [12, h - 80, 168, 28],
            Self::Dismiss => [186, h - 80, 106, 28],
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Show => "担当・資料",
            Self::Open => "資料を開く",
            Self::Back => "図に戻る",
            Self::Refresh => "参照を確認",
            Self::Previous => "前へ",
            Self::Next => "次へ",
            Self::Row(_) => "工程",
            Self::Owner => "担当を編集",
            Self::Attach => "手順書を指定",
            Self::Detach => "参照を解除",
            Self::Read => "手順書を開く",
            Self::Locate => "図で選択",
            Self::Transfer => "選択工程に引き継ぐ",
            Self::Dismiss => "引継ぎ不要",
        }
    }
}

#[test]
fn guide_controls_have_unique_targets() {
    for group in [
        &GuideTool::ACTIONS[..],
        &Tool::PUBLISHED[..],
        &Tool::PUBLISHED_DATA[..],
        &Tool::PUBLISHED_CALL[..],
    ] {
        for a in group {
            let [x, y, w, h] = a.bounds(680, 545);
            assert!(x >= 0 && y >= 0 && x + w <= 680 && y + h <= 545);
            assert!(Action::find(group, 680, 545, (x + w / 2, y + h / 2)) == Some(*a));
            assert_eq!(Action::all_actions().filter(|b| b == a).count(), 1);
        }
    }
}
