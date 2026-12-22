use super::{Origin, ReviewFailure, ReviewSnapshot, ReviewWorker};
use flow_storage::OpenFailure;

const OLD: &str = "../flow_storage/fixtures/purchase-old.bpmn";
const NEW: &str = "../flow_storage/fixtures/purchase-new.bpmn";

#[test]
fn only_the_latest_waiting_pair_survives() {
    let mut worker = ReviewWorker::idle();
    worker.submit(OLD.into(), NEW.into(), Origin::ConfirmedSame);
    worker.submit("missing".into(), NEW.into(), Origin::ConfirmedSame);
    worker.submit(NEW.into(), OLD.into(), Origin::ConfirmedSame);
    assert!(worker.active.is_some() && worker.waiting.is_some());
    worker.collect();
    assert!(matches!(worker.snapshot(), ReviewSnapshot::Running(_)));
    assert!(worker.active.is_some() && worker.waiting.is_none());
    worker.collect();
    assert!(
        matches!(worker.poll(),ReviewSnapshot::Complete(Ok(text)) if text.full().contains("旧版　ID \"route\"　\"amount >= 500000\""))
    );
}

#[test]
fn failed_input_and_cancel_are_distinct() {
    let mut worker = ReviewWorker::idle();
    worker.submit(OLD.into(), "missing".into(), Origin::ConfirmedSame);
    worker.collect();
    assert!(matches!(
        worker.poll(),
        ReviewSnapshot::Complete(Err(ReviewFailure::Open(OpenFailure::New(_))))
    ));
    worker.submit(OLD.into(), NEW.into(), Origin::ConfirmedSame);
    worker.cancel();
    worker.collect();
    assert!(matches!(worker.poll(), ReviewSnapshot::Cancelled));
}

#[test]
fn report_limit_never_returns_a_fragment() -> Result<(), ReviewFailure> {
    use crate::report_buffer::ReportBuffer;
    let mut session = flow_review::ReviewSession::<(), ()>::empty();
    let request = session.begin();
    let inputs = flow_storage::InputPair::open(&request, OLD.as_ref(), NEW.as_ref())
        .map_err(ReviewFailure::Open)?;
    let pair = inputs.parse_bpmn(&request).map_err(ReviewFailure::Parse)?;
    let report = flow_review::review_flows(
        &request,
        pair.old_process(),
        pair.new_process(),
        Origin::ConfirmedSame,
    )
    .map_err(ReviewFailure::Compare)?;
    assert_eq!(
        ReportBuffer::render(&request, &report, 2),
        Err(ReviewFailure::ReportTooLarge)
    );
    session.cancel();
    assert_eq!(
        ReportBuffer::render(&request, &report, 1024),
        Err(ReviewFailure::Cancelled)
    );
    Ok(())
}

#[test]
fn hide_layout_preserves_conditions_and_clear_discards_both_views() {
    let mut worker = ReviewWorker::idle();
    worker.submit(OLD.into(), NEW.into(), Origin::ConfirmedSame);
    worker.collect();
    assert!(
        matches!(worker.snapshot(), ReviewSnapshot::Complete(Ok(text))
        if text.full().contains("2. 経路の配置")
        && !text.without_layout().contains("経路の配置")
        && text.without_layout().contains("配置を除いた表示 1件")
        && text.without_layout().contains("1. 条件式")
        && text.without_layout().contains("未評価の条件式 1件"))
    );
    worker.clear();
    assert!(matches!(worker.poll(), ReviewSnapshot::Empty));
}

#[test]
fn lane_review_marks_task_transfer_in_both_version_views() -> Result<(), &'static str> {
    let doc =
        flow_storage::DocumentFile::open("../flow_storage/fixtures/uneven-lanes.bpmn".as_ref())
            .map_err(|_| "レーン図を開けません")?;
    let old = doc.process();
    let task = old
        .nodes()
        .iter()
        .find(|n| n.id().as_str() == "Approve")
        .ok_or("工程がありません")?;
    let changed = old
        .moved(task.id(), 310., 80.)
        .map_err(|_| "移動できません")?;
    let mut worker = ReviewWorker::idle();
    worker.submit_versions(flow_storage::ParsedPair::from_processes(
        old.clone(),
        changed,
    ));
    worker.collect();
    let ReviewSnapshot::Complete(Ok(text)) = worker.snapshot() else {
        return Err("比較できません");
    };
    assert!(text.full().contains("ノードの配置"));
    assert!(text.full().contains("工程の所属レーン"));
    assert!(text.without_layout().contains("1. 工程の所属レーン"));
    assert!(!text.without_layout().contains("ノードの配置"));
    let filtered = text.without_layout();
    assert!(filtered.contains(r#"旧版　"審査"　タスク "承認""#));
    assert!(filtered.contains(r#"新版　"準備"　タスク "承認""#));
    assert!(filtered.contains(r#"旧版　レーン ID "Review"　工程 ID "Approve""#));
    assert!(filtered.contains(r#"新版　レーン ID "Row"　工程 ID "Approve""#));
    Ok(())
}

#[test]
fn approval_pair_has_one_condition_and_one_layout_change() {
    let mut worker = ReviewWorker::idle();
    worker.submit(
        "../flow_storage/fixtures/approval-old.bpmn".into(),
        "../flow_storage/fixtures/approval-new.bpmn".into(),
        Origin::ConfirmedSame,
    );
    worker.collect();
    assert!(
        matches!(worker.snapshot(),ReviewSnapshot::Complete(Ok(text))
        if text.full().contains("一覧 2件（うち条件 1件、配置 1件")
        && text.full().contains("2. 経路の配置　2〜3点目の X　320 → 407　接続先 ID は同じ")
        && !text.without_layout().contains("320 → 407")
        && text.without_layout().contains("amount >= 500000"))
    );
}
