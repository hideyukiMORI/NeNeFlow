use crate::action::Action;
use flow_domain::NodeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tool {
    New,
    Open,
    Save,
    SaveAs,
    Print,
    Library,
    Guide(crate::guide_tool::GuideTool),
    Book(crate::book_tool::BookTool),
    Review,
    Undo,
    Redo,
    Delete,
    ZoomIn,
    ZoomOut,
    Fit,
    Grid,
    Spacing,
    Select,
    Place(NodeKind),
    Connect,
    Previous,
    Next,
    Name,
    Condition,
    DefaultFlow,
    AddLane,
    LaneUp,
    LaneDown,
    Align,
    Straighten,
    Canvas,
}

impl Tool {
    pub(crate) const ACTIONS: [Action; 33] = [
        Action::Draw(Self::New),
        Action::Draw(Self::Open),
        Action::Draw(Self::Save),
        Action::Draw(Self::SaveAs),
        Action::Draw(Self::Print),
        Action::Draw(Self::Library),
        Action::Draw(Self::Undo),
        Action::Draw(Self::Redo),
        Action::Draw(Self::Delete),
        Action::Draw(Self::ZoomOut),
        Action::Draw(Self::ZoomIn),
        Action::Draw(Self::Fit),
        Action::Draw(Self::Grid),
        Action::Draw(Self::Spacing),
        Action::Draw(Self::Select),
        Action::Draw(Self::Place(NodeKind::Start)),
        Action::Draw(Self::Place(NodeKind::Task)),
        Action::Draw(Self::Place(NodeKind::Exclusive)),
        Action::Draw(Self::Place(NodeKind::End)),
        Action::Draw(Self::Connect),
        Action::Draw(Self::Canvas),
        Action::Draw(Self::Previous),
        Action::Draw(Self::Next),
        Action::Draw(Self::AddLane),
        Action::Draw(Self::LaneUp),
        Action::Draw(Self::LaneDown),
        Action::Draw(Self::Align),
        Action::Draw(Self::Straighten),
        Action::Draw(Self::Name),
        Action::Draw(Self::Condition),
        Action::Draw(Self::DefaultFlow),
        Action::Draw(Self::Review),
        Action::Themes,
    ];

    pub(crate) const PUBLISHED: [Action; 21] = [
        Action::Draw(Self::Save),
        Action::Draw(Self::Undo),
        Action::Draw(Self::Redo),
        Action::Draw(Self::Delete),
        Action::Draw(Self::New),
        Action::Draw(Self::Open),
        Action::Draw(Self::Library),
        Action::Draw(Self::Print),
        Action::Draw(Self::ZoomOut),
        Action::Draw(Self::ZoomIn),
        Action::Draw(Self::Fit),
        Action::Draw(Self::Canvas),
        Action::Draw(Self::Previous),
        Action::Draw(Self::Next),
        Action::Draw(Self::Name),
        Action::Draw(Self::Condition),
        Action::Draw(Self::Guide(crate::guide_tool::GuideTool::Show)),
        Action::Draw(Self::Guide(crate::guide_tool::GuideTool::Open)),
        Action::Draw(Self::Review),
        Action::Themes,
        Action::Draw(Self::SaveAs),
    ];
    pub(crate) const CONDITION_HEADER: i32 = 23;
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
        let extra = (h - 420).clamp(0, 36);
        match self {
            Self::Open => [324, 4, 50, 26],
            Self::Save => [376, 4, 50, 26],
            Self::SaveAs => [428, 4, 76, 26],
            Self::Library => [334, 40, 70, 24],
            Self::Guide(tool) => tool.bounds(w, h),
            Self::Book(tool) => tool.bounds(w, h),
            Self::Print => [406, 40, 72, 24],
            Self::New => [10, 40, 88, 24],
            Self::Undo => [110, 40, 64, 24],
            Self::Redo => [178, 40, 80, 24],
            Self::Delete => [266, 40, 64, 24],
            Self::Review => [w - 174, 4, 82, 24],
            Self::ZoomOut => [w - 202, 40, 30, 24],
            Self::ZoomIn => [w - 108, 40, 30, 24],
            Self::Spacing => [w - 390, h - 25, 80, 22],
            Self::Grid => [w - 306, h - 25, 134, 22],
            Self::Fit => [w - 74, 40, 62, 24],
            Self::Select => row(0),
            Self::Place(NodeKind::Start) => row(1),
            Self::Place(NodeKind::Task) => row(2),
            Self::Place(NodeKind::Exclusive) => row(3),
            Self::Place(NodeKind::End) => row(4),
            Self::Connect => row(5),
            Self::Previous => [8, 267, left / 2 - 10, 24],
            Self::Next => [left / 2 + 2, 267, left / 2 - 10, 24],
            Self::AddLane => [8, 319, left - 16, 24],
            Self::LaneUp => [8, 343, left / 2 - 10, 24],
            Self::LaneDown => [left / 2 + 2, 343, left / 2 - 10, 24],
            Self::Align => [8, 367, left - 16, 24],
            Self::Straighten => [right, 363 + extra, side - 24, 26],
            Self::Name => [right, 125, side - 24, 26],
            Self::Condition => [
                right,
                289 - Self::CONDITION_HEADER,
                side - 24,
                26 + extra + Self::CONDITION_HEADER,
            ],
            Self::DefaultFlow => [right, 326 + extra, side - 24, 26],
            Self::Canvas => [left, 68, w - left - side, h - 96],
        }
    }
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::New => "新規作成",
            Self::Open => "開く",
            Self::Save => "保存",
            Self::SaveAs => "別名保存",
            Self::Print => "印刷・PDF",
            Self::Library => "業務一覧",
            Self::Guide(tool) => tool.label(),
            Self::Book(tool) => tool.label(),
            Self::Review => "比較ツール",
            Self::Undo => "取消",
            Self::Redo => "やり直し",
            Self::Delete => "削除",
            Self::ZoomIn => "＋",
            Self::ZoomOut => "−",
            Self::Fit => "全体",
            Self::Grid => "グリッド吸着",
            Self::Spacing => "間隔",
            Self::Select => "選択・移動",
            Self::Place(kind) => kind_label(kind),
            Self::Connect => "接続",
            Self::Previous => "前へ",
            Self::Next => "次へ",
            Self::AddLane => "レーンを追加",
            Self::LaneUp => "上へ",
            Self::LaneDown => "下へ",
            Self::Align => "中央に揃える",
            Self::Straighten => "折れ点を解除",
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

#[test]
fn lane_controls_stay_above_the_status_bar() {
    for w in [680, 960, 1280] {
        for tool in [
            Tool::AddLane,
            Tool::LaneUp,
            Tool::LaneDown,
            Tool::Align,
            Tool::Straighten,
        ] {
            let [x, y, width, height] = tool.bounds(w, 420);
            assert!(y + height <= 420 - 28);
            assert!(
                Action::find(&Tool::ACTIONS, w, 420, (x + width / 2, y + height / 2))
                    == Some(Action::Draw(tool))
            );
        }
    }
}

#[test]
fn condition_and_route_controls_share_the_available_height() {
    for (w, h) in [(680, 420), (800, 448), (960, 474), (1280, 720)] {
        let mut top = 266;
        let [x, _, width, _] = Tool::Condition.bounds(w, h);
        assert!(
            Action::find(&Tool::ACTIONS, w, h, (x + width - 20, 276))
                == Some(Action::Draw(Tool::Condition))
        );
        for tool in [Tool::Condition, Tool::DefaultFlow, Tool::Straighten] {
            let [x, y, width, height] = tool.bounds(w, h);
            assert!(y >= top && y + height <= h - 28);
            assert!(
                Action::find(&Tool::ACTIONS, w, h, (x + width / 2, y + height - 1))
                    == Some(Action::Draw(tool))
            );
            top = y + height;
        }
    }
}

#[test]
fn grid_toggle_stays_in_the_status_bar() {
    for (w, h) in [(680, 420), (950, 540), (960, 540), (1280, 720)] {
        let [x, y, width, height] = Tool::Grid.bounds(w, h);
        assert!(x >= w - 312 && y >= h - 28 && x + width <= w - 170 && y + height <= h);
        for point in [(x, y), (x + width - 1, y + height - 1)] {
            assert!(Action::find(&Tool::ACTIONS, w, h, point) == Some(Action::Draw(Tool::Grid)));
        }
    }
}

#[test]
fn grid_spacing_has_its_own_target_beside_the_toggle() {
    for (w, h) in [(680, 420), (959, 540), (960, 540), (1280, 720)] {
        let [x, y, a, b] = Tool::Spacing.bounds(w, h);
        assert!(x >= w - 396 && x + a < Tool::Grid.bounds(w, h)[0]);
        for point in [(x, y), (x + a - 1, y + b - 1)] {
            assert!(Action::find(&Tool::ACTIONS, w, h, point) == Some(Action::Draw(Tool::Spacing)));
        }
    }
}
