use crate::{action::Action, tool::Tool};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BookTool {
    Back,
    Create,
    Open,
    Register,
    Search,
    Rename,
    Current,
    Draft,
    Previous,
    Next,
    Row(usize),
}
impl BookTool {
    pub(crate) const ROWS: usize = 10;
    pub(crate) const ACTIONS: [Action; 10 + Self::ROWS] = {
        let mut list = [Action::Draw(Tool::Book(Self::Back)); 10 + Self::ROWS];
        let buttons = [
            Self::Back,
            Self::Create,
            Self::Open,
            Self::Register,
            Self::Search,
            Self::Rename,
            Self::Current,
            Self::Draft,
            Self::Previous,
            Self::Next,
        ];
        let mut i = 0;
        while i < list.len() {
            list[i] = Action::Draw(Tool::Book(if i < buttons.len() {
                buttons[i]
            } else {
                Self::Row(i - buttons.len())
            }));
            i += 1;
        }
        list
    };
    pub(crate) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        match self {
            Self::Back => [w - 116, 5, 104, 26],
            Self::Create => [12, 42, 84, 26],
            Self::Open => [100, 42, 90, 26],
            Self::Register => [198, 42, 146, 26],
            Self::Search => [w - 126, 42, 114, 26],
            Self::Rename => [12, h - 44, 94, 28],
            Self::Current => [w - 260, h - 44, 120, 28],
            Self::Draft => [w - 134, h - 44, 122, 28],
            Self::Previous => [w - 136, 78, 60, 24],
            Self::Next => [w - 72, 78, 60, 24],
            Self::Row(i) => [12, 136 + 24 * i as i32, w - 24, 24],
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Back => "作図に戻る",
            Self::Create => "新規台帳",
            Self::Open => "台帳を開く",
            Self::Register => "この図を初版登録",
            Self::Search => "業務名で検索",
            Self::Rename => "業務名を変更",
            Self::Current => "現行版を開く",
            Self::Draft => "下書きを開く",
            Self::Previous => "前へ",
            Self::Next => "次へ",
            Self::Row(_) => "業務",
        }
    }
}
