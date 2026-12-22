#![forbid(unsafe_code)]
#![windows_subsystem = "windows"]

use core::cell::RefCell;
use flow_app::{ReviewFailure, ReviewWorker};
use flow_review::{Origin, ReviewSnapshot};
use flow_storage::{OpenFailure, PairFailure, ReadFailure, XmlFailure};
use flow_view::{DrawingMessage, Intent, LayoutVisibility, Presentation, XmlMessage};
use std::path::PathBuf;
extern crate alloc;
mod drawing;
mod workspace;

fn main() -> Result<(), Box<dyn core::error::Error + Send + Sync>> {
    let worker = RefCell::new(ReviewWorker::idle());
    let session = workspace::Workspace::blank()?;
    let sheet = session.sheet();
    let session = RefCell::new(session);
    flow_view::run(
        sheet,
        move |language, request| session.borrow_mut().apply(language, request),
        move |intent| dispatch(&mut worker.borrow_mut(), intent),
    )
}

fn dispatch(worker: &mut ReviewWorker, intent: Intent) -> Option<Presentation> {
    let running = matches!(worker.snapshot(), ReviewSnapshot::Running(_));
    match intent {
        Intent::LoadLanguage => Some(Presentation::Language(restore_language(
            flow_storage::load_language(),
        ))),
        Intent::SaveLanguage(lang) => Some(Presentation::Language(
            flow_storage::store_language(lang.tag())
                .map(|()| lang)
                .map_err(|_| lang.save_error()),
        )),
        Intent::LoadGrid => Some(Presentation::Grid(load_grid().map_err(grid_error))),
        Intent::SaveGrid(grid) => Some(Presentation::Grid(
            flow_storage::store_grid(grid.enabled(), grid.spacing())
                .map(|()| grid)
                .map_err(grid_error),
        )),
        Intent::LoadTheme => Some(Presentation::Theme(load_theme().map_err(preference_error))),
        Intent::SaveTheme(theme) => {
            let (name, accent) = theme.names();
            Some(Presentation::Theme(
                flow_storage::store_theme(name, accent)
                    .map(|()| theme)
                    .map_err(preference_error),
            ))
        }
        Intent::Versions(pair) => {
            let (old, new) = *pair;
            worker.submit_versions(flow_storage::ParsedPair::from_processes(old, new));
            Some(display(worker.snapshot(), LayoutVisibility::Visible))
        }
        Intent::Compare { old, new } => {
            worker.submit(
                PathBuf::from(old),
                PathBuf::from(new),
                Origin::ConfirmedSame,
            );
            Some(display(worker.snapshot(), LayoutVisibility::Visible))
        }
        Intent::Cancel => {
            worker.cancel();
            running.then(|| Presentation::Message("比較を中止しました。".into()))
        }
        Intent::Clear => {
            worker.clear();
            None
        }
        Intent::Redisplay(mode) => matches!(worker.snapshot(), ReviewSnapshot::Complete(Ok(_)))
            .then(|| display(worker.snapshot(), mode)),
        Intent::Poll(mode) => {
            let state = worker.poll();
            (running && !matches!(state, ReviewSnapshot::Running(_))).then(|| display(state, mode))
        }
    }
}

fn restore_language(
    value: Result<Option<String>, flow_storage::PreferenceFailure>,
) -> Result<flow_view::Language, &'static str> {
    use flow_storage::PreferenceFailure;
    use flow_view::Language;
    match value {
        Ok(None) => Ok(Language::Ja),
        Err(PreferenceFailure::Version) => {
            Err("表示言語の設定が未対応の版です。日本語で起動しました")
        }
        Err(PreferenceFailure::Invalid) => Err("表示言語の設定が不正です。日本語で起動しました"),
        Err(PreferenceFailure::Read | PreferenceFailure::Write) => {
            Err("表示言語を読み込めません。日本語で起動しました")
        }
        Ok(Some(tag)) => {
            Language::from_tag(&tag).ok_or("未対応の表示言語です。日本語で起動しました")
        }
    }
}

fn load_grid() -> Result<flow_view::Grid, flow_storage::PreferenceFailure> {
    let Some((enabled, spacing)) = flow_storage::load_grid()? else {
        return Ok(flow_view::Grid::INITIAL);
    };
    flow_view::Grid::new(enabled, spacing).ok_or(flow_storage::PreferenceFailure::Invalid)
}

fn grid_error(error: flow_storage::PreferenceFailure) -> &'static str {
    use flow_storage::PreferenceFailure;
    match error {
        PreferenceFailure::Version => "グリッド設定が未対応の版です。初期値を使用します",
        PreferenceFailure::Invalid => "グリッド設定が不正です。初期値を使用します",
        PreferenceFailure::Read => "グリッド設定を読み込めません。初期値を使用します",
        PreferenceFailure::Write => "グリッド設定を保存できません。アクセス権を確認してください",
    }
}

fn load_theme() -> Result<flow_view::Theme, flow_storage::PreferenceFailure> {
    let Some((name, accent)) = flow_storage::load_theme()? else {
        return Ok(flow_view::Theme::NAVY);
    };
    flow_view::Theme::from_names(&name, &accent).ok_or(flow_storage::PreferenceFailure::Invalid)
}

fn preference_error(error: flow_storage::PreferenceFailure) -> &'static str {
    use flow_storage::PreferenceFailure;
    match error {
        PreferenceFailure::Version => "未対応の設定です。適用すると現在の形式で上書きします",
        PreferenceFailure::Invalid => "設定が不正です。適用すると選んだ配色で上書きします",
        PreferenceFailure::Read => "テーマ設定を読み込めません。アクセス権を確認してください",
        PreferenceFailure::Write => "保存できません。アクセス権を確認して再試行してください",
    }
}

fn display(
    state: &ReviewSnapshot<flow_app::ReportText, ReviewFailure>,
    mode: LayoutVisibility,
) -> Presentation {
    Presentation::Message(match state {
        ReviewSnapshot::Empty => String::new(),
        ReviewSnapshot::Running(_) => "比較しています…".into(),
        ReviewSnapshot::Cancelled => "比較を中止しました。".into(),
        ReviewSnapshot::Complete(Ok(text)) => return text.presentation(mode),
        ReviewSnapshot::Complete(Err(error)) => diagnose(error),
    })
}

fn diagnose(error: &ReviewFailure) -> String {
    match error {
        ReviewFailure::Open(OpenFailure::Old(e)) => read_error("旧版", e),
        ReviewFailure::Open(OpenFailure::New(e)) => read_error("新版", e),
        ReviewFailure::Parse(PairFailure::Old(e)) => parse_error("旧版", e),
        ReviewFailure::Parse(PairFailure::New(e)) => parse_error("新版", e),
        ReviewFailure::Compare(e) => comparison_reason(e).into(),
        ReviewFailure::Cancelled => "比較を中止しました。".into(),
        ReviewFailure::ReportTooLarge => "変更表が表示上限を超えました。".into(),
        ReviewFailure::StartFailed => "比較処理を開始できませんでした。".into(),
        ReviewFailure::WorkerFailed => "比較処理が異常終了しました。".into(),
    }
}

fn parse_error(side: &str, e: &XmlFailure) -> String {
    format!(
        "{side}を解析できません。{} 行 {} 列付近。{}",
        e.line(),
        e.column(),
        xml_reason(flow_view::Language::Ja, e.reason())
    )
}

fn read_error(side: &str, e: &ReadFailure) -> String {
    let reason = match e {
        ReadFailure::Empty => "空のファイルです。",
        ReadFailure::TooLarge => "32 MiB を超えています。",
        ReadFailure::Io => "ファイルの場所と読み取り権限を確認してください。",
        ReadFailure::NotFile => "通常のファイルを選択してください。",
        ReadFailure::Cancelled => "読み取りを中止しました。",
    };
    format!("{side}を読み取れません。{reason}")
}

fn comparison_reason(reason: &flow_review::ReviewRejection) -> &'static str {
    use flow_review::ReviewRejection;
    match reason {
        ReviewRejection::Cancelled => "比較を中止しました。",
        ReviewRejection::UnconfirmedOrigin => "新旧の版が同じ由来であることを確認してください。",
        ReviewRejection::MissingProcessId => {
            "プロセスの ID がありません。両方の process 要素を確認してください。"
        }
        ReviewRejection::DifferentProcess => {
            "新旧のプロセス ID が異なります。同じプロセスの版を選んでください。"
        }
        ReviewRejection::DuplicateFlowId => "順序フローの ID が重複しています。",
        ReviewRejection::DifferentCollaboration => {
            "協調図の ID とプロセスの組合せが同じ2つの版を選んでください。"
        }
        ReviewRejection::DifferentOwner => {
            "同じ ID の要素の所属が異なるため、協調図を比較できません。"
        }
        ReviewRejection::DuplicateNodeId => "ノードの ID が重複しています。",
        ReviewRejection::DuplicateAnnotationId => "注釈または関連の ID が重複しています。",
        ReviewRejection::DuplicateDataLinkId => "データ関連の ID が重複しています。",
        ReviewRejection::DuplicateDataId => "データ要素の ID が重複しています。",
        ReviewRejection::DuplicateDefinitionId => {
            "メッセージなどの共通定義の ID が重複しています。"
        }
    }
}

fn xml_reason(language: flow_view::Language, reason: &flow_storage::XmlRejection) -> &'static str {
    use flow_storage::XmlRejection;
    match reason {
        XmlRejection::Cancelled => XmlMessage::Canceled.text(language),
        XmlRejection::Syntax => XmlMessage::Syntax.text(language),
        XmlRejection::Doctype => XmlMessage::Doctype.text(language),
        XmlRejection::WrongRoot => XmlMessage::Root.text(language),
        XmlRejection::Depth => XmlMessage::Depth.text(language),
        XmlRejection::Elements => XmlMessage::Elements.text(language),
        XmlRejection::Value => XmlMessage::Value.text(language),
        XmlRejection::Namespaces => XmlMessage::Namespaces.text(language),
        XmlRejection::DuplicateAttribute => XmlMessage::DuplicateAttribute.text(language),
        XmlRejection::DuplicateCondition => XmlMessage::DuplicateCondition.text(language),
        XmlRejection::MisplacedCondition => XmlMessage::MisplacedCondition.text(language),
        XmlRejection::NestedCondition => XmlMessage::NestedCondition.text(language),
        XmlRejection::ProcessCount => XmlMessage::ProcessCount.text(language),
        XmlRejection::OutsideProcess => XmlMessage::OutsideProcess.text(language),
        XmlRejection::InvalidId => XmlMessage::InvalidId.text(language),
        XmlRejection::InvalidEdge => XmlMessage::InvalidEdge.text(language),
        XmlRejection::InvalidShape => XmlMessage::InvalidShape.text(language),
        XmlRejection::InvalidBounds => XmlMessage::InvalidBounds.text(language),
        XmlRejection::DuplicateShape => XmlMessage::DuplicateShape.text(language),
        XmlRejection::DuplicateEdge => XmlMessage::DuplicateEdge.text(language),
        XmlRejection::InvalidWaypoint => XmlMessage::Waypoint.text(language),
        XmlRejection::InvalidDefault => XmlMessage::InvalidDefault.text(language),
        XmlRejection::InvalidOutgoing => XmlMessage::InvalidOutgoing.text(language),
        XmlRejection::DuplicateId => DrawingMessage::DuplicateId.text(language),
        XmlRejection::MissingSource => XmlMessage::MissingSource.text(language),
        XmlRejection::MissingTarget => XmlMessage::MissingTarget.text(language),
        XmlRejection::InvalidSource => XmlMessage::InvalidSource.text(language),
        XmlRejection::InvalidTarget => XmlMessage::InvalidTarget.text(language),
    }
}

#[test]
fn duplicate_task_shows_side_position_and_reason() -> Result<(), flow_storage::OpenFailure> {
    let mut session = flow_review::ReviewSession::<(), ()>::empty();
    let request = session.begin();
    let input = flow_storage::InputPair::open(
        &request,
        "../flow_storage/fixtures/purchase-old.bpmn".as_ref(),
        "../flow_storage/fixtures/duplicate-task.bpmn".as_ref(),
    )?;
    let message = input
        .parse_bpmn(&request)
        .err()
        .map(|error| diagnose(&ReviewFailure::Parse(error)));
    assert!(
        message.is_some_and(|text| text.starts_with("新版を解析できません。4 行 ")
            && text.contains("列付近。要素の ID が重複"))
    );
    Ok(())
}

#[test]
fn different_process_identifies_the_mismatch() {
    let message = diagnose(&ReviewFailure::Compare(
        flow_review::ReviewRejection::DifferentProcess,
    ));
    assert!(message.contains("新旧のプロセス ID が異なります"));
}

#[test]
fn language_restore_distinguishes_missing_and_unreadable_preferences() {
    use flow_storage::PreferenceFailure;
    use flow_view::Language;
    assert_eq!(restore_language(Ok(None)), Ok(Language::Ja));
    assert_eq!(restore_language(Ok(Some("zh-CN".into()))), Ok(Language::Zh));
    assert!(restore_language(Ok(Some("xx-XX".into()))).is_err());
    for reason in [
        PreferenceFailure::Read,
        PreferenceFailure::Version,
        PreferenceFailure::Invalid,
    ] {
        assert!(restore_language(Err(reason)).is_err());
    }
}
