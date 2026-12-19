#![forbid(unsafe_code)]
#![windows_subsystem = "windows"]

use core::cell::RefCell;
use flow_app::{ReviewFailure, ReviewWorker};
use flow_review::{Origin, ReviewSnapshot};
use flow_storage::{OpenFailure, PairFailure, ReadFailure, XmlFailure};
use flow_view::Intent;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn core::error::Error + Send + Sync>> {
    let worker = RefCell::new(ReviewWorker::idle());
    flow_view::run(move |intent| dispatch(&mut worker.borrow_mut(), intent))
}

fn dispatch(worker: &mut ReviewWorker, intent: Intent) -> Option<String> {
    let running = matches!(worker.snapshot(), ReviewSnapshot::Running(_));
    match intent {
        Intent::Compare { old, new } => {
            worker.submit(
                PathBuf::from(old),
                PathBuf::from(new),
                Origin::ConfirmedSame,
            );
            Some(display(worker.snapshot()))
        }
        Intent::Cancel => {
            worker.cancel();
            running.then(|| "比較を中止しました。".into())
        }
        Intent::Poll => {
            let state = worker.poll();
            (running && !matches!(state, ReviewSnapshot::Running(_))).then(|| display(state))
        }
    }
}

fn display(state: &ReviewSnapshot<String, ReviewFailure>) -> String {
    match state {
        ReviewSnapshot::Empty => String::new(),
        ReviewSnapshot::Running(_) => "比較しています…".into(),
        ReviewSnapshot::Cancelled => "比較を中止しました。".into(),
        ReviewSnapshot::Complete(Ok(text)) => text.clone(),
        ReviewSnapshot::Complete(Err(error)) => diagnose(error),
    }
}

fn diagnose(error: &ReviewFailure) -> String {
    match error {
        ReviewFailure::Open(OpenFailure::Old(e)) => read_error("旧版", e),
        ReviewFailure::Open(OpenFailure::New(e)) => read_error("新版", e),
        ReviewFailure::Parse(PairFailure::Old(e)) => parse_error("旧版", e),
        ReviewFailure::Parse(PairFailure::New(e)) => parse_error("新版", e),
        ReviewFailure::Compare(e) => {
            format!("比較できません。プロセス ID と各要素の ID を確認してください。({e:?})")
        }
        ReviewFailure::Cancelled => "比較を中止しました。".into(),
        ReviewFailure::ReportTooLarge => "変更表が表示上限を超えました。".into(),
        ReviewFailure::StartFailed => "比較処理を開始できませんでした。".into(),
        ReviewFailure::WorkerFailed => "比較処理が異常終了しました。".into(),
    }
}

fn parse_error(side: &str, e: &XmlFailure) -> String {
    format!(
        "{side}を解析できません。{} 行 {} 列付近の BPMN を確認してください。({:?})",
        e.line(),
        e.column(),
        e.reason()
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
