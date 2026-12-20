use crate::{action::Action, tool::Tool};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BookTool {
    Back,
    Backup,
    Recover,
    Maintenance,
    Owner,
    Due,
    Record,
    Records,
    Create,
    Open,
    Register,
    Search,
    Rename,
    History,
    Publish,
    Compare,
    Restore,
    Current,
    Draft,
    Previous,
    Next,
    Row(usize),
}
impl BookTool {
    pub(crate) const HISTORY_ROWS: usize = 5;
    pub(crate) const ROWS: usize = 10;
    pub(crate) const ACTIONS: [Action; 16 + Self::ROWS] = Self::actions(&[
        Self::Back,
        Self::Maintenance,
        Self::Create,
        Self::Open,
        Self::Register,
        Self::Backup,
        Self::Recover,
        Self::Search,
        Self::Rename,
        Self::History,
        Self::Compare,
        Self::Publish,
        Self::Current,
        Self::Draft,
        Self::Previous,
        Self::Next,
    ]);
    pub(crate) const PLANS: [Action; 10 + Self::ROWS] = Self::actions(&[
        Self::Back,
        Self::Maintenance,
        Self::Search,
        Self::Owner,
        Self::Due,
        Self::Record,
        Self::Records,
        Self::Current,
        Self::Previous,
        Self::Next,
    ]);
    pub(crate) const RECORDS: [Action; 4 + Self::HISTORY_ROWS] =
        Self::actions(&[Self::Back, Self::Maintenance, Self::Previous, Self::Next]);
    pub(crate) const VERSIONS: [Action; 7 + Self::HISTORY_ROWS] = Self::actions(&[
        Self::Back,
        Self::History,
        Self::Compare,
        Self::Current,
        Self::Restore,
        Self::Previous,
        Self::Next,
    ]);
    const fn actions<const N: usize>(buttons: &[Self]) -> [Action; N] {
        let mut list = [Action::Draw(Tool::Book(Self::Back)); N];
        let mut i = 0;
        while i < N {
            list[i] = Action::Draw(Tool::Book(if i < buttons.len() {
                buttons[i]
            } else {
                Self::Row(i - buttons.len())
            }));
            i += 1;
        }
        list
    }
    pub(crate) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        match self {
            Self::Maintenance => [w - 226, 5, 104, 26],
            Self::Owner => [12, h - 44, 94, 28],
            Self::Due => [112, h - 44, 86, 28],
            Self::Records => [204, h - 44, 94, 28],
            Self::Record => [w - 134, h - 44, 122, 28],
            Self::Backup => [352, 42, 102, 26],
            Self::Recover => [458, 42, 86, 26],
            Self::Back => [w - 116, 5, 104, 26],
            Self::Create => [12, 42, 84, 26],
            Self::Open => [100, 42, 90, 26],
            Self::Register => [198, 42, 146, 26],
            Self::Search => [w - 126, 42, 114, 26],
            Self::Rename => [12, h - 44, 94, 28],
            Self::History => [112, h - 44, 82, 28],
            Self::Compare => [200, h - 44, 110, 28],
            Self::Publish => [316, h - 44, 98, 28],
            Self::Restore => [w - 134, h - 44, 122, 28],
            Self::Current => [w - 260, h - 44, 120, 28],
            Self::Draft => [w - 134, h - 44, 122, 28],
            Self::Previous => [w - 136, 78, 60, 24],
            Self::Next => [w - 72, 78, 60, 24],
            Self::Row(i) => [12, 136 + 24 * i as i32, w - 24, 24],
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Maintenance => "見直し一覧",
            Self::Owner => "担当を設定",
            Self::Due => "期限を設定",
            Self::Record => "確認を記録",
            Self::Records => "確認履歴",
            Self::Backup => "バックアップ",
            Self::Recover => "台帳を復元",
            Self::Back => "作図に戻る",
            Self::Create => "新規台帳",
            Self::Open => "台帳を開く",
            Self::Register => "この図を初版登録",
            Self::Search => "業務名で検索",
            Self::Rename => "業務名を変更",
            Self::History => "版履歴",
            Self::Compare => "現行版と比較",
            Self::Publish => "改訂を確定",
            Self::Restore => "下書きに復元",
            Self::Current => "現行版を開く",
            Self::Draft => "下書きを開く",
            Self::Previous => "前へ",
            Self::Next => "次へ",
            Self::Row(_) => "業務",
        }
    }
}

#[test]
fn ledger_book_actions_have_distinct_targets_and_accessible_ids() {
    use BookTool as B;
    for group in [
        &B::ACTIONS[..],
        &B::VERSIONS[..],
        &B::PLANS[..],
        &B::RECORDS[..],
    ] {
        for a in group {
            let [x, y, w, h] = a.bounds(680, 420);
            assert!(Action::find(group, 680, 420, (x + w / 2, y + h / 2)) == Some(*a));
            assert!(x >= 0 && y >= 0 && x + w <= 680 && y + h <= 420);
            assert_eq!(Action::all_actions().filter(|b| b == a).count(), 1);
        }
    }
}
