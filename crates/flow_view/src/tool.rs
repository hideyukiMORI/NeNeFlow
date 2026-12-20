use crate::action::Action;
use flow_domain::NodeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tool {
    New,
    Open,
    Save,
    SaveAs,
    Review,
    Undo,
    Redo,
    Delete,
    ZoomIn,
    ZoomOut,
    Fit,
    Select,
    Place(NodeKind),
    Connect,
    Previous,
    Next,
    Name,
    Condition,
    DefaultFlow,
    Canvas,
}

impl Tool {
    pub(crate) const ACTIONS: [Action; 24] = [
        Action::Draw(Self::New),
        Action::Draw(Self::Open),
        Action::Draw(Self::Save),
        Action::Draw(Self::SaveAs),
        Action::Draw(Self::Undo),
        Action::Draw(Self::Redo),
        Action::Draw(Self::Delete),
        Action::Draw(Self::ZoomOut),
        Action::Draw(Self::ZoomIn),
        Action::Draw(Self::Fit),
        Action::Draw(Self::Select),
        Action::Draw(Self::Place(NodeKind::Start)),
        Action::Draw(Self::Place(NodeKind::Task)),
        Action::Draw(Self::Place(NodeKind::Exclusive)),
        Action::Draw(Self::Place(NodeKind::End)),
        Action::Draw(Self::Connect),
        Action::Draw(Self::Canvas),
        Action::Draw(Self::Previous),
        Action::Draw(Self::Next),
        Action::Draw(Self::Name),
        Action::Draw(Self::Condition),
        Action::Draw(Self::DefaultFlow),
        Action::Draw(Self::Review),
        Action::Themes,
    ];

    pub(crate) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let (left, side) = if w < 960 {
            (124, 200)
        } else if w < 1280 {
            (144, 216)
        } else {
            (166, 236)
        };
        let row = |i| [4, 96 + 24 * i, left - 8, 24];
        let right = w - side + 12;
        match self {
            Self::Open => [324, 4, 50, 26],
            Self::Save => [376, 4, 50, 26],
            Self::SaveAs => [428, 4, 76, 26],
            Self::New => [10, 40, 88, 24],
            Self::Undo => [110, 40, 64, 24],
            Self::Redo => [178, 40, 80, 24],
            Self::Delete => [266, 40, 64, 24],
            Self::Review => [w - 174, 4, 82, 24],
            Self::ZoomOut => [w - 202, 40, 30, 24],
            Self::ZoomIn => [w - 108, 40, 30, 24],
            Self::Fit => [w - 74, 40, 62, 24],
            Self::Select => row(0),
            Self::Place(NodeKind::Start) => row(1),
            Self::Place(NodeKind::Task) => row(2),
            Self::Place(NodeKind::Exclusive) => row(3),
            Self::Place(NodeKind::End) => row(4),
            Self::Connect => row(5),
            Self::Previous => [8, 276, left / 2 - 10, 24],
            Self::Next => [left / 2 + 2, 276, left / 2 - 10, 24],
            Self::Name => [right, 125, side - 24, 26],
            Self::Condition => [right, 289, side - 24, 26],
            Self::DefaultFlow => [right, 326, side - 24, 26],
            Self::Canvas => [left, 68, w - left - side, h - 96],
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::New => "新規作成",
            Self::Open => "開く",
            Self::Save => "保存",
            Self::SaveAs => "別名保存",
            Self::Review => "比較ツール",
            Self::Undo => "取消",
            Self::Redo => "やり直し",
            Self::Delete => "削除",
            Self::ZoomIn => "＋",
            Self::ZoomOut => "−",
            Self::Fit => "全体",
            Self::Select => "選択・移動",
            Self::Place(kind) => kind_label(kind),
            Self::Connect => "接続",
            Self::Previous => "前へ",
            Self::Next => "次へ",
            Self::Name => "名称を編集　F2",
            Self::Condition => "条件を編集",
            Self::DefaultFlow => "既定経路にする",
            Self::Canvas => "作図キャンバス",
        }
    }
}
pub(crate) fn kind_label(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Start => "開始イベント",
        NodeKind::End => "終了イベント",
        NodeKind::Task => "タスク",
        NodeKind::Exclusive => "排他分岐",
    }
}
