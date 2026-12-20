use flow_edit::{EditRejection, EditSession};
use flow_view::{DiagramRejection, Drawing, Sheet};

pub(super) fn sheet(session: &EditSession) -> Sheet {
    Sheet::new(
        session.process().clone(),
        session.can_undo(),
        session.can_redo(),
    )
}

pub(super) fn apply(
    session: &mut EditSession,
    request: Drawing<'_>,
) -> Result<Sheet, &'static str> {
    let next = match request {
        Drawing::New => EditSession::blank().map_err(reason)?,
        Drawing::Undo => session.undo().ok_or("取り消せる操作がありません")?,
        Drawing::Redo => session.redo().ok_or("やり直せる操作がありません")?,
        Drawing::Edit(edit) => session.apply(edit).map_err(reason)?,
    };
    *session = next;
    Ok(sheet(session))
}

pub(super) fn reason(error: EditRejection) -> &'static str {
    match error {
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
            DiagramRejection::TaskNameRequired => "タスクの名称を入力してください",
        },
    }
}

#[test]
fn rejection_preserves_history_and_new_starts_blank() -> Result<(), &'static str> {
    let mut session = EditSession::blank()
        .and_then(|s| s.place_task("申請", 40., 50.))
        .map_err(reason)?;
    let id = session.process().nodes()[0].id().clone();
    let rename = |name| Drawing::Edit(flow_edit::Edit::Rename { id: &id, name });
    apply(&mut session, rename(Some("購買申請")))?;
    apply(&mut session, Drawing::Undo)?;
    assert!(apply(&mut session, rename(None)).is_err());
    assert_eq!(session.process().nodes()[0].name(), Some("申請"));
    apply(&mut session, Drawing::Redo)?;
    assert_eq!(session.process().nodes()[0].name(), Some("購買申請"));
    apply(&mut session, Drawing::New)?;
    assert!(session.process().nodes().is_empty() && !session.can_undo());
    Ok(())
}
