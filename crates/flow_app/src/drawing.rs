use flow_edit::EditRejection;
use flow_view::DiagramRejection;

pub(super) fn reason(error: EditRejection) -> &'static str {
    match error {
        EditRejection::ReadOnly => "読取専用の図は編集できません",
        EditRejection::EmptyName => "タスクの名称を入力してください",
        EditRejection::IdExhausted
        | EditRejection::InvalidId(_)
        | EditRejection::DuplicateId(_) => "要素の ID を作成できません",
        EditRejection::InvalidLayout(_) => "配置する位置を確認してください",
        EditRejection::Diagram(issue) => match issue {
            DiagramRejection::InvalidSource => "終了イベントからは接続できません",
            DiagramRejection::InvalidTarget => "開始イベントには接続できません",
            DiagramRejection::InvalidCondition => "開始や既定の経路には条件を設定できません",
            DiagramRejection::InvalidDefault => "排他分岐から出る条件のない経路を選んでください",
            DiagramRejection::InvalidOutgoing => "分岐の順序を確認してください",
            DiagramRejection::UnknownNode | DiagramRejection::UnknownFlow => {
                "要素を選択してください"
            }
            DiagramRejection::MissingBounds | DiagramRejection::InvalidLayout(_) => {
                "図形の位置を確認してください"
            }
            DiagramRejection::DuplicateId(_) => "要素の ID が重複しています",
            DiagramRejection::InvalidLane => "レーンの名称と移動先を確認してください",
            DiagramRejection::AlignmentOverlap => {
                "工程が重なります。左右に離してから整列してください"
            }
            DiagramRejection::TaskNameRequired => "タスクの名称を入力してください",
        },
    }
}
