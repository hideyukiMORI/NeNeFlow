use crate::{ChangeItem, ChangeKind, FlowReview, ReviewReport};
use core::fmt::{self, Display, Formatter};
use flow_domain::{ComparisonLimits, Condition, FlowSource, SequenceFlow, Waypoint};

impl Display for ReviewReport<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        ReportLines::All(self).fmt(f)
    }
}

use crate::report_lines::ReportLines;

impl Display for ReportLines<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let report = match self {
            Self::All(report) | Self::WithoutLayout(report) => report,
        };
        writeln!(f, "業務フロー変更表　旧版 → 新版")?;
        scope(f, report)?;
        writeln!(
            f,
            "条件式は本文を比較し、実行しません。分岐の順序は記載順です。"
        )?;
        writeln!(
            f,
            "一覧 {}件（うち条件 {}件、配置 {}件、対応確認待ち {}件）",
            report.changes().count(),
            report.count(ChangeKind::Condition),
            report.count(ChangeKind::Layout),
            report.pending_count()
        )?;
        limits(f, "旧版", report.old_limits())?;
        limits(f, "新版", report.new_limits())?;
        let visible = || {
            report.visible_changes(match self {
                Self::All(_) => crate::LayoutVisibility::Visible,
                Self::WithoutLayout(_) => crate::LayoutVisibility::Hidden,
            })
        };
        if matches!(self, Self::WithoutLayout(_)) && report.count(ChangeKind::Layout) > 0 {
            writeln!(f, "配置を除いた表示 {}件", visible().count())?;
        }
        for (index, item) in visible().enumerate() {
            let title = label(item.kind(), item.row());
            write!(f, "\n{}. {}", index + 1, title)?;
            if let (ChangeKind::Layout, FlowReview::Matched(pair)) = (item.kind(), item.row()) {
                route_summary(f, pair)?;
            }
            writeln!(f)?;
            describe(f, item)?;
        }
        Ok(())
    }
}

fn scope(f: &mut Formatter<'_>, report: &ReviewReport<'_>) -> fmt::Result {
    let mut messages = false;
    let mut names = "";
    let mut notes = "";
    let mut annotations = "";
    let mut execution = "";
    let mut links = "";
    let mut io = "";
    let mut properties = "";
    let mut data = "";
    let mut definitions = "";
    for row in report.rows() {
        match row {
            FlowReview::OldOnly(f) | FlowReview::NewOnly(f) => messages |= f.is_message(),
            FlowReview::Matched(pair) => {
                messages |= pair.old_flow().is_message() || pair.new_flow().is_message();
            }
            FlowReview::Node(_) => {}
            FlowReview::Names(_) => names = "、プロセス名・内部参加者",
            FlowReview::Documentation { .. } => notes = "、プロセス・工程・経路の説明文",
            FlowReview::Annotation { .. } => annotations = "、図上の注釈・関連（配置を除く）",
            FlowReview::Execution { .. } => execution = "、実行指定",
            FlowReview::DataLink { .. } => links = "、解決済みのデータ関連（変換は除く）",
            FlowReview::TaskIo { .. } => io = "、タスクの基本入出力仕様",
            FlowReview::Property { .. } => properties = "、タスク内プロパティ",
            FlowReview::Data { .. } => data = "、データオブジェクト・データ参照",
            FlowReview::Definition { .. } => {
                definitions = "、項目型・メッセージ・シグナル・エラー・エスカレーション・共通タスク・データストアの定義"
            }
        }
    }
    let scope = if messages {
        "順序フロー・メッセージフロー"
    } else {
        "順序フロー"
    };
    if let Some(c) = report.collaboration() {
        return writeln!(
            f,
            "同一由来の協調図 {:?}（{}プロセス）。共通 ID の所属を照合。対象は{scope}と対応ノード{names}{execution}{notes}{annotations}{data}{links}{io}{properties}{definitions}。文書全体の一致は判定しません。",
            c.id().as_str(),
            c.processes().len()
        );
    }
    if report.pages() > 1 {
        writeln!(
            f,
            "独立したプロセス図 {}件を ID ごとに照合。",
            report.pages()
        )?;
    }
    writeln!(
        f,
        "対象は同一由来・同一プロセスの{scope}と対応ノード{names}{execution}{notes}{annotations}{data}{links}{io}{properties}{definitions}。文書全体の一致は判定しません。"
    )
}

fn limits(f: &mut Formatter<'_>, side: &str, limits: &ComparisonLimits) -> fmt::Result {
    writeln!(
        f,
        "{side}　未対応のモデル要素 {}件、拡張 {}件、図形要素 {}件、未評価の条件式 {}件",
        limits.unsupported_model(),
        limits.extensions(),
        limits.unsupported_diagram(),
        limits.unevaluated_conditions()
    )
}

fn label(kind: ChangeKind, row: &FlowReview<'_>) -> &'static str {
    if let FlowReview::Names(name) = row {
        return match name {
            crate::NameReview::Process { .. } => "プロセスの名称",
            crate::NameReview::Participant { .. } => "内部プールの名称",
            crate::NameReview::Pending { .. } => "内部プールの対応確認待ち",
        };
    }
    match kind {
        ChangeKind::Name if matches!(row, FlowReview::Matched(_)) => "経路の名称",
        ChangeKind::Name => "名称",
        ChangeKind::Execution => "プロセスの実行指定",
        ChangeKind::Annotation => "図上の注釈・関連",
        ChangeKind::DataLink => "データ関連の受渡先",
        ChangeKind::TaskIo => "タスクの入出力仕様",
        ChangeKind::Property => "タスク内プロパティの有無・名称・状態",
        ChangeKind::Data => "データの名称・集合指定・参照先",
        ChangeKind::Definition => "共通定義の変更",
        ChangeKind::Documentation => match row {
            FlowReview::Documentation { owner, .. } => documentation_label(*owner),
            FlowReview::Names(_)
            | FlowReview::Execution { .. }
            | FlowReview::DataLink { .. }
            | FlowReview::TaskIo { .. }
            | FlowReview::Property { .. }
            | FlowReview::Data { .. }
            | FlowReview::Definition { .. }
            | FlowReview::Annotation { .. }
            | FlowReview::Node(_)
            | FlowReview::Matched(_)
            | FlowReview::OldOnly(_)
            | FlowReview::NewOnly(_) => "説明文",
        },
        ChangeKind::Lane => "工程の所属レーン",
        ChangeKind::Pending => "対応確認待ち",
        ChangeKind::Condition => "条件式",
        ChangeKind::ConditionId => "条件式ID",
        ChangeKind::Immediate => "即時指定",
        ChangeKind::MessageRef => "メッセージフローの参照先",
        ChangeKind::Language => "式言語",
        ChangeKind::Source => "接続元",
        ChangeKind::SourceType => "接続元の種別",
        ChangeKind::Target => "接続先",
        ChangeKind::DefaultBranch => "既定経路",
        ChangeKind::DocumentOrder => "同じ分岐内の文書順",
        ChangeKind::OutgoingOrder => "明示された分岐順",
        ChangeKind::Layout => layout_label(row),
    }
}

fn layout_label(row: &FlowReview<'_>) -> &'static str {
    match row {
        FlowReview::Execution { .. } => "実行指定",
        FlowReview::Names(_) => "名称",
        FlowReview::DataLink { .. } => "データ関連の配置",
        FlowReview::TaskIo { .. } => "タスクの入出力仕様",
        FlowReview::Property { .. } => "タスク内プロパティ",
        FlowReview::Data { .. } => "データ参照の配置",
        FlowReview::Definition { .. } => "共通定義",
        FlowReview::Annotation { .. } => "図上の注釈・関連",
        FlowReview::Documentation { .. } => "説明文",
        FlowReview::Node(_) => "ノードの配置",
        FlowReview::Matched(_) | FlowReview::OldOnly(_) | FlowReview::NewOnly(_) => "経路の配置",
    }
}

fn describe(f: &mut Formatter<'_>, item: ChangeItem<'_, '_>) -> fmt::Result {
    match item.row() {
        FlowReview::Execution { id, old, new } => describe_execution(f, id, *old, *new),
        FlowReview::Names(names) => describe_names(f, names),
        FlowReview::TaskIo { id, old, new } => describe_task_io(f, id, *old, *new),
        FlowReview::Property { task, old, new } => describe_property(f, task, *old, *new),
        FlowReview::Data { id, old, new } => {
            identity_reason(f, "データ要素", id, item.kind())?;
            let layout = item.kind() == ChangeKind::Layout;
            data_value(f, "旧版", *old, layout)?;
            data_value(f, "新版", *new, layout)
        }
        FlowReview::DataLink { id, old, new } => {
            identity_reason(f, "データ関連", id, item.kind())?;
            let layout = item.kind() == ChangeKind::Layout;
            link_value(f, "旧版", *old, layout)?;
            link_value(f, "新版", *new, layout)
        }
        FlowReview::Definition { id, old, new } => {
            identity_reason(f, "共通定義", id, item.kind())?;
            definition(f, "旧版", *old)?;
            definition(f, "新版", *new)
        }
        FlowReview::Annotation { id, old, new } => {
            if item.kind() == ChangeKind::Pending {
                writeln!(
                    f,
                    "   根拠　注釈・関連 ID {:?} は片側のみ、または種別・所属が異なります。",
                    id.as_str()
                )?;
            } else {
                writeln!(
                    f,
                    "   根拠　同じ ID {:?}、種別、所属の注釈・関連。内容は未確認。",
                    id.as_str()
                )?;
            }
            annotation(f, "旧版", *old)?;
            annotation(f, "新版", *new)
        }
        FlowReview::Documentation { owner, old, new } => documentation(f, *owner, old, new),
        FlowReview::Node(node) => describe_node(f, node, item.kind()),
        FlowReview::OldOnly(flow) => pending(f, "旧版", flow),
        FlowReview::NewOnly(flow) => pending(f, "新版", flow),
        FlowReview::Matched(pair) => {
            let reason = if pair.old_flow().is_message() || pair.new_flow().is_message() {
                "接続線の ID が一致"
            } else {
                "同じプロセス内で順序フローの ID が一致"
            };
            writeln!(f, "   根拠　{reason}。内容は未確認。")?;
            write!(f, "   旧版　ID {:?}　", pair.old_flow().id().as_str())?;
            value(f, item.kind(), pair.old_flow(), pair.old_language())?;
            write!(f, "\n   新版　ID {:?}　", pair.new_flow().id().as_str())?;
            value(f, item.kind(), pair.new_flow(), pair.new_language())?;
            writeln!(f)
        }
    }
}

fn execution_value(value: flow_domain::ExecutionFlag) -> &'static str {
    use flow_domain::ExecutionFlag;
    match value {
        ExecutionFlag::Enabled => "true（実行指定あり）",
        ExecutionFlag::NotEnabled => "false または指定なし",
        ExecutionFlag::Invalid => "真偽値として解釈できない指定",
    }
}

fn describe_execution(
    f: &mut Formatter<'_>,
    id: &flow_domain::ElementId,
    old: flow_domain::ExecutionFlag,
    new: flow_domain::ExecutionFlag,
) -> fmt::Result {
    writeln!(
        f,
        "   根拠　プロセス ID {:?} が一致。実行可否は未検証。",
        id.as_str()
    )?;
    writeln!(f, "   旧版　isExecutable　{}", execution_value(old))?;
    writeln!(f, "   新版　isExecutable　{}", execution_value(new))
}

fn describe_task_io(
    f: &mut Formatter<'_>,
    id: &flow_domain::ElementId,
    old: Option<&flow_domain::IoSpecification>,
    new: Option<&flow_domain::IoSpecification>,
) -> fmt::Result {
    writeln!(
        f,
        "   根拠　タスク ID {:?}、種類、所属が一致。入出力仕様を照合。",
        id.as_str()
    )?;
    task_io(f, "旧版", old)?;
    task_io(f, "新版", new)
}

fn describe_property(
    f: &mut Formatter<'_>,
    task: &flow_domain::ElementId,
    old: Option<&flow_domain::DataProperty>,
    new: Option<&flow_domain::DataProperty>,
) -> fmt::Result {
    let Some(item) = old.or(new) else {
        return Ok(());
    };
    writeln!(
        f,
        "   根拠　タスク ID {:?} 内のプロパティ ID {:?} を照合。",
        task.as_str(),
        item.id.as_str()
    )?;
    for (side, item) in [("旧版", old), ("新版", new)] {
        write!(f, "   {side}　")?;
        if let Some(value) = item {
            item_value(
                f,
                value.name.as_deref(),
                value.state.as_ref(),
                value.subject.as_ref(),
            )?;
        } else {
            writeln!(f, "宣言なし")?;
        }
    }
    Ok(())
}

fn subject_value(f: &mut Formatter<'_>, id: Option<&flow_domain::ElementId>) -> fmt::Result {
    if let Some(key) = id {
        write!(f, "　型 ID {:?}", key.as_str())?;
    }
    Ok(())
}

fn item_value(
    f: &mut Formatter<'_>,
    name: Option<&str>,
    state: Option<&flow_domain::DataState>,
    subject: Option<&flow_domain::ElementId>,
) -> fmt::Result {
    name_value(f, name)?;
    subject_value(f, subject)?;
    state_value(f, state)?;
    writeln!(f)
}

fn state_value(f: &mut Formatter<'_>, state: Option<&flow_domain::DataState>) -> fmt::Result {
    if let Some(state) = state {
        write!(f, "　状態 ")?;
        if let Some(id) = &state.id {
            write!(f, "ID {:?}　", id.as_str())?;
        }
        name_value(f, state.name.as_deref())?;
    }
    Ok(())
}
fn task_io(
    f: &mut Formatter<'_>,
    side: &str,
    spec: Option<&flow_domain::IoSpecification>,
) -> fmt::Result {
    let Some(spec) = spec else {
        return writeln!(f, "   {side}　解決済みの入出力仕様なし");
    };
    write!(f, "   {side}　入出力仕様")?;
    if let Some(id) = spec.id() {
        write!(f, " ID {:?}", id.as_str())?;
    }
    writeln!(f)?;
    for (label, items, sets) in [
        ("入力", spec.inputs(), spec.input_sets()),
        ("出力", spec.outputs(), spec.output_sets()),
    ] {
        for item in items {
            let kind = if item.collection.unwrap_or(false) {
                "集合"
            } else {
                "単体"
            };
            write!(f, "     {label}項目 {:?}　{kind}　", item.id.as_str())?;
            item_value(
                f,
                item.name.as_deref(),
                item.state.as_ref(),
                item.subject.as_ref(),
            )?;
        }
        for (i, set) in sets.iter().enumerate() {
            write!(f, "     {label}集合 {}", i + 1)?;
            if let Some(id) = &set.id {
                write!(f, " ID {:?}", id.as_str())?;
            }
            write!(f, "　")?;
            name_value(f, set.name.as_deref())?;
            set_references(f, set)?;
            writeln!(f)?;
        }
    }
    Ok(())
}

fn set_references(f: &mut Formatter<'_>, set: &flow_domain::IoSet) -> fmt::Result {
    for (index, (label, keys)) in [
        ("参照", &set.members),
        ("任意", &set.optional),
        ("実行中", &set.while_executing),
        ("対応集合", &set.counterparts),
    ]
    .into_iter()
    .enumerate()
    {
        if keys.is_empty() && index != 0 {
            continue;
        }
        write!(f, "　{label} {}件", keys.len())?;
        for key in keys {
            write!(f, " {:?}", key.as_str())?;
        }
    }
    Ok(())
}

fn link_value(
    f: &mut Formatter<'_>,
    side: &str,
    value: Option<&flow_domain::DataLink>,
    layout: bool,
) -> fmt::Result {
    write!(f, "   {side}　")?;
    let Some(link) = value else {
        return writeln!(f, "解決済みの関連なし");
    };
    if layout {
        route_points(f, &link.layout)?;
        return writeln!(f);
    }
    let direction = if link.input { "入力" } else { "出力" };
    write!(
        f,
        "{direction}　工程 {:?}　データ参照 {:?}　",
        link.task.as_str(),
        link.data.as_str()
    )?;
    match &link.slot {
        Some(id) => writeln!(f, "工程内項目 {:?}", id.as_str()),
        None => writeln!(f, "工程内項目の指定なし"),
    }
}

fn identity_reason(
    f: &mut Formatter<'_>,
    category: &str,
    id: &flow_domain::ElementId,
    kind: ChangeKind,
) -> fmt::Result {
    let reason = if kind == ChangeKind::Pending {
        "片側のみ、または種類が異なります"
    } else {
        "ID と種類が一致"
    };
    writeln!(f, "   根拠　{category} ID {:?}　{reason}。", id.as_str())
}

fn data_value(
    f: &mut Formatter<'_>,
    side: &str,
    value: Option<crate::DataValue<'_>>,
    layout: bool,
) -> fmt::Result {
    use flow_domain::DataTarget;
    write!(f, "   {side}　")?;
    let Some(v) = value else {
        return writeln!(f, "要素なし");
    };
    if layout {
        return data_layout(f, v);
    }
    let (kind, target) = match v.target {
        None if v.collection => ("データオブジェクト（集合）", None),
        None => ("データオブジェクト（単体）", None),
        Some(DataTarget::Object(id)) => ("データオブジェクト参照", Some(Some(id))),
        Some(DataTarget::Store(id)) => ("データストア参照", Some(id.as_ref())),
    };
    write!(f, "{kind}　")?;
    name_value(f, v.name)?;
    subject_value(f, v.subject)?;
    state_value(f, v.state)?;
    match target {
        None => writeln!(f),
        Some(None) => writeln!(f, "　参照先未指定"),
        Some(Some(id)) => writeln!(f, "　参照先 {:?}", id.as_str()),
    }
}

fn data_layout(f: &mut Formatter<'_>, v: crate::DataValue<'_>) -> fmt::Result {
    if let Some(b) = v.bounds {
        write!(
            f,
            "図形 ({}, {}) 幅 {} 高さ {}　",
            b.origin().x(),
            b.origin().y(),
            b.width(),
            b.height()
        )?;
    }
    if let Some(position) = v.label {
        let [x, y, w, h] = position.dimensions();
        write!(f, "ラベル ({x}, {y}) 幅 {w} 高さ {h}　")?;
    } else {
        f.write_str("ラベル位置未指定　")?;
    }
    if let Some(style) = v.style {
        write!(f, "書式 {:?}", style.as_str())?;
    }
    writeln!(f)
}

fn definition(
    f: &mut Formatter<'_>,
    side: &str,
    value: Option<flow_domain::DefinitionValue<'_>>,
) -> fmt::Result {
    use flow_domain::DefinitionValue;
    write!(f, "   {side}　")?;
    let (kind, name, code) = match value {
        None => return writeln!(f, "定義なし"),
        Some(DefinitionValue::Item(kind, collection)) => {
            let nature = match kind {
                flow_domain::ItemKind::Information => "情報",
                flow_domain::ItemKind::Physical => "物理",
            };
            let quantity = if collection { "集合" } else { "単体" };
            return writeln!(f, "項目型　{nature}　{quantity}");
        }
        Some(DefinitionValue::GlobalTask(name)) => ("共通タスク", name, None),
        Some(DefinitionValue::GlobalUserTask(name)) => ("共通ユーザータスク", name, None),
        Some(DefinitionValue::Store(name, attributes)) => {
            write!(f, "データストア　")?;
            name_value(f, name)?;
            let unlimited = match attributes.unlimited {
                None => "指定なし",
                Some(true) => "はい",
                Some(false) => "いいえ",
            };
            write!(
                f,
                "　容量 {}　無制限 {unlimited}",
                attributes.capacity().unwrap_or("指定なし")
            )?;
            subject_value(f, attributes.subject.as_ref())?;
            state_value(f, attributes.state.as_ref())?;
            return writeln!(f);
        }
        Some(DefinitionValue::Message(name)) => ("メッセージ", name, None),
        Some(DefinitionValue::Signal(name)) => ("シグナル", name, None),
        Some(DefinitionValue::Error { name, code }) => ("エラー", name, Some(code)),
        Some(DefinitionValue::Escalation { name, code }) => ("エスカレーション", name, Some(code)),
    };
    write!(f, "{kind}　")?;
    name_value(f, name)?;
    match code {
        None => writeln!(f),
        Some(None) => writeln!(f, "　コード指定なし"),
        Some(Some(code)) => writeln!(f, "　コード {code:?}"),
    }
}

fn describe_names(f: &mut Formatter<'_>, change: &crate::NameReview<'_>) -> fmt::Result {
    use crate::NameReview;
    match change {
        NameReview::Process { id, old, new } => {
            writeln!(
                f,
                "   根拠　プロセス ID {:?} が一致。内容は未確認。",
                id.as_str()
            )?;
            for (side, value) in [("旧版", old), ("新版", new)] {
                write!(f, "   {side}　")?;
                name_value(f, *value)?;
                writeln!(f)?;
            }
            Ok(())
        }
        NameReview::Participant { old, new } => {
            writeln!(f, "   根拠　協調図と内部参加者の ID が一致。内容は未確認。")?;
            participant_name(f, "旧版", Some(old))?;
            participant_name(f, "新版", Some(new))
        }
        NameReview::Pending { old, new } => {
            writeln!(
                f,
                "   根拠　内部参加者が片側のみ、または協調図・参加者の ID が異なります。"
            )?;
            participant_name(f, "旧版", *old)?;
            participant_name(f, "新版", *new)
        }
    }
}

fn participant_name(
    f: &mut Formatter<'_>,
    side: &str,
    party: Option<&flow_domain::Participant>,
) -> fmt::Result {
    write!(f, "   {side}　")?;
    let Some(p) = party else {
        return writeln!(f, "明示なし");
    };
    name_value(f, p.name.as_deref())?;
    writeln!(
        f,
        "　参加者 {:?}　協調図 {:?}",
        p.id.as_str(),
        p.collaboration.as_str()
    )
}

fn annotation(
    f: &mut Formatter<'_>,
    side: &str,
    value: Option<crate::AnnotationValue<'_>>,
) -> fmt::Result {
    use crate::AnnotationValue;
    write!(f, "   {side}　")?;
    let parent = match value {
        None => return writeln!(f, "該当なし"),
        Some(AnnotationValue::Text {
            parent,
            text,
            explicit_plain,
        }) => {
            match text {
                Some(s) => write!(f, "注釈　{s:?}")?,
                None => f.write_str("注釈　本文なし")?,
            }
            if explicit_plain {
                f.write_str("　text/plain 明示")?;
            }
            parent
        }
        Some(AnnotationValue::Link {
            parent,
            source,
            target,
            explicit_none,
        }) => {
            write!(
                f,
                "関連　工程 {:?} と注釈 {:?}",
                source.as_str(),
                target.as_str()
            )?;
            if explicit_none {
                f.write_str("　None 明示")?;
            }
            parent
        }
    };
    if let Some(id) = parent {
        write!(f, "　親 {:?}", id.as_str())?;
    }
    writeln!(f)
}

fn documentation_label(owner: crate::DocumentationOwner<'_>) -> &'static str {
    use crate::DocumentationOwner;
    match owner {
        DocumentationOwner::Process(_) => "プロセスの説明文",
        DocumentationOwner::Node(_) => "工程の説明文",
        DocumentationOwner::Flow(_) => "経路の説明文",
    }
}

fn documentation(
    f: &mut Formatter<'_>,
    owner: crate::DocumentationOwner<'_>,
    old: &[flow_domain::Documentation],
    new: &[flow_domain::Documentation],
) -> fmt::Result {
    writeln!(
        f,
        "   根拠　同じ ID {:?} の説明文を記載順で比較。内容は未確認。",
        owner.id().as_str()
    )?;
    for i in 0..old.len().max(new.len()) {
        let (a, b) = (old.get(i), new.get(i));
        if a != b {
            note(f, "旧版", i + 1, a)?;
            note(f, "新版", i + 1, b)?;
        }
    }
    Ok(())
}

fn note(
    f: &mut Formatter<'_>,
    side: &str,
    index: usize,
    item: Option<&flow_domain::Documentation>,
) -> fmt::Result {
    write!(f, "   {side}　{index}件目　")?;
    let Some(value) = item else {
        return writeln!(f, "記載なし");
    };
    write!(f, "{:?}", value.text)?;
    if let Some(id) = &value.id {
        write!(f, "　ID {:?}", id.as_str())?;
    }
    if value.explicit_plain {
        f.write_str("　text/plain 明示")?;
    }
    writeln!(f)
}

fn pending(f: &mut Formatter<'_>, side: &str, flow: &SequenceFlow) -> fmt::Result {
    writeln!(
        f,
        "   根拠　{side}だけに ID {:?} があります。再採番の可能性があります。",
        flow.id().as_str()
    )?;
    writeln!(
        f,
        "   {side}　{:?} → {:?}",
        flow.source().as_str(),
        flow.target().as_str()
    )
}

fn value(
    f: &mut Formatter<'_>,
    kind: ChangeKind,
    flow: &SequenceFlow,
    language: Option<&str>,
) -> fmt::Result {
    match kind {
        ChangeKind::Name => name_value(f, flow.name()),
        ChangeKind::Execution
        | ChangeKind::TaskIo
        | ChangeKind::Property
        | ChangeKind::DataLink
        | ChangeKind::Data
        | ChangeKind::Definition
        | ChangeKind::Annotation
        | ChangeKind::Pending
        | ChangeKind::Lane
        | ChangeKind::Documentation => Err(fmt::Error),
        ChangeKind::ConditionId => {
            f.write_str(flow.condition_id().map_or("指定なし", |id| id.as_str()))
        }
        ChangeKind::MessageRef => {
            f.write_str(flow.message_ref().map_or("指定なし", |id| id.as_str()))
        }
        ChangeKind::Immediate => f.write_str(match flow.immediate() {
            Some(true) => "true",
            Some(false) => "false",
            None => "指定なし",
        }),
        ChangeKind::Condition => match flow.condition() {
            Condition::Absent => f.write_str("条件なし"),
            Condition::Expression(text) => write!(f, "{text:?}"),
        },
        ChangeKind::Language => match (flow.language(), language) {
            (Some(explicit), _) => write!(f, "明示 {explicit:?}"),
            (None, Some(inherited)) => write!(f, "文書から継承 {inherited:?}"),
            (None, None) => f.write_str("指定なし"),
        },
        ChangeKind::Source => write!(f, "{:?}", flow.source().as_str()),
        ChangeKind::Target => write!(f, "{:?}", flow.target().as_str()),
        ChangeKind::SourceType => match flow.origin() {
            FlowSource::Node(_) | FlowSource::ActivityDefault(_) => {
                f.write_str("排他・包含分岐以外")
            }
            FlowSource::Branch { .. } => f.write_str("排他・包含分岐"),
        },
        ChangeKind::DefaultBranch => f.write_str(if flow.is_default() {
            "既定"
        } else {
            "既定以外"
        }),
        ChangeKind::DocumentOrder => match flow.origin() {
            FlowSource::Branch { document, .. } => write!(f, "{document}番目"),
            FlowSource::Node(_) | FlowSource::ActivityDefault(_) => Err(fmt::Error),
        },
        ChangeKind::OutgoingOrder => match flow.origin() {
            FlowSource::Branch {
                outgoing: Some(order),
                ..
            } => write!(f, "{order}番目"),
            FlowSource::Branch { outgoing: None, .. } => f.write_str("指定なし"),
            FlowSource::Node(_) | FlowSource::ActivityDefault(_) => Err(fmt::Error),
        },
        ChangeKind::Layout => coordinates(f, flow),
    }
}

fn route_summary(f: &mut Formatter<'_>, pair: &crate::MatchedFlow<'_>) -> fmt::Result {
    match (pair.old_flow().layout(), pair.new_flow().layout()) {
        (Some(old), Some(new)) => {
            let old = old.points();
            let new = new.points();
            if old.len() == new.len() {
                axis_changes(
                    f,
                    "X",
                    old.iter().map(Waypoint::x),
                    new.iter().map(Waypoint::x),
                )?;
                axis_changes(
                    f,
                    "Y",
                    old.iter().map(Waypoint::y),
                    new.iter().map(Waypoint::y),
                )?;
            } else {
                write!(f, "　{}点 → {}点", old.len(), new.len())?;
            }
        }
        (None, Some(new)) => write!(f, "　図形なし → {}点", new.points().len())?,
        (Some(old), None) => write!(f, "　{}点 → 図形なし", old.points().len())?,
        (None, None) => f.write_str("　経路の座標なし")?,
    }
    if pair.old_flow().label_bounds() != pair.new_flow().label_bounds() {
        f.write_str("　ラベル位置・サイズの変更")?;
    }
    if pair.target_changed() {
        f.write_str("　接続先 ID が変更")
    } else {
        f.write_str("　接続先 ID は同じ")
    }
}

fn axis_changes(
    f: &mut Formatter<'_>,
    axis: &str,
    old: impl Iterator<Item = f64>,
    new: impl Iterator<Item = f64>,
) -> fmt::Result {
    let mut points = old.zip(new).enumerate().peekable();
    while let Some((start, (before, after))) = points.next() {
        if before == after {
            continue;
        }
        let mut end = start;
        while points
            .next_if(|(_, values)| *values == (before, after))
            .is_some()
        {
            end += 1;
        }
        write!(f, "　{}", start + 1)?;
        if start != end {
            write!(f, "〜{}", end + 1)?;
        }
        write!(f, "点目の {axis}　{before} → {after}")?;
    }
    Ok(())
}

fn coordinates(f: &mut Formatter<'_>, flow: &SequenceFlow) -> fmt::Result {
    label_area(f, flow.label_bounds())?;
    match flow.layout() {
        None => f.write_str("図形なし"),
        Some(layout) => route_points(f, layout),
    }
}
fn route_points(f: &mut Formatter<'_>, layout: &flow_domain::EdgeLayout) -> fmt::Result {
    for (index, point) in layout.points().iter().enumerate() {
        if index > 0 {
            f.write_str(" → ")?;
        }
        write!(f, "({}, {})", point.x(), point.y())?;
    }
    Ok(())
}

fn pending_node(
    f: &mut Formatter<'_>,
    old: &flow_domain::FlowNode,
    new: &flow_domain::FlowNode,
) -> fmt::Result {
    use crate::node_change::NodeChange;
    for change in NodeChange::between(old, new) {
        let field = match change {
            NodeChange::Parent => "同じ ID の工程で所属先",
            NodeChange::Interrupting => {
                let flag = |n: &flow_domain::FlowNode| {
                    if n.non_interrupting() {
                        "false（非割込）"
                    } else {
                        "true または指定なし（割込）"
                    }
                };
                writeln!(
                    f,
                    "   isInterrupting　旧版 {}　新版 {}",
                    flag(old),
                    flag(new)
                )?;
                "開始イベントの割込指定"
            }
            NodeChange::Trigger => "サブプロセスの起動指定",
            NodeChange::Loop => "反復の種類・指定または識別子",
            NodeChange::Call => "呼出先",
            NodeChange::Attachment => "境界イベントの取り付け先または指定",
            NodeChange::Link => "リンクの定義名",
            NodeChange::Expression => {
                if old.kind().is_conditional_event() {
                    "イベント条件式またはその指定"
                } else {
                    "タイマー式またはその指定"
                }
            }
            NodeChange::Error => "エラーの参照先",
            NodeChange::Signal => "シグナルの参照先",
            NodeChange::Escalation => "エスカレーションの参照先",
            NodeChange::Message => "メッセージの参照先",
            NodeChange::Implementation => "実装方式",
            NodeChange::ScriptFormat => "スクリプトの形式",
            NodeChange::ScriptBody => "スクリプトの本文",
        };
        writeln!(f, "   根拠　{field}が変わりました。")?;
    }
    node_name(f, "旧版", old)?;
    node_name(f, "新版", new)
}

fn lane_names(
    f: &mut Formatter<'_>,
    side: &str,
    node: &flow_domain::FlowNode,
    lane: Option<crate::LaneAssignment<'_>>,
) -> fmt::Result {
    write!(f, "   {side}　")?;
    if let Some(value) = lane {
        if let Some((_, name)) = value.parent {
            name_value(f, (!name.is_empty()).then_some(name))?;
            f.write_str(" / ")?;
        }
        let (_, name) = value.direct;
        name_value(f, (!name.is_empty()).then_some(name))?;
    } else {
        f.write_str("所属レーンを確認できません")?;
    }
    write!(f, "　{} ", kind_name(node.kind()))?;
    name_value(f, node.name())?;
    writeln!(f)
}

fn lane_ids(
    f: &mut Formatter<'_>,
    side: &str,
    node: &flow_domain::FlowNode,
    lane: Option<crate::LaneAssignment<'_>>,
) -> fmt::Result {
    write!(f, "   {side}　")?;
    if let Some(value) = lane {
        if let Some((id, _)) = value.parent {
            write!(f, "親レーン ID {:?}　", id.as_str())?;
        }
        write!(f, "レーン ID {:?}　", value.direct.0.as_str())?;
    }
    writeln!(f, "工程 ID {:?}", node.id().as_str())
}

fn describe_lanes(
    f: &mut Formatter<'_>,
    (old, before): (&flow_domain::FlowNode, Option<crate::LaneAssignment<'_>>),
    (new, after): (&flow_domain::FlowNode, Option<crate::LaneAssignment<'_>>),
) -> fmt::Result {
    lane_names(f, "旧版", old, before)?;
    lane_names(f, "新版", new, after)?;
    writeln!(f, "   根拠　工程の ID と種別が一致。所属先の変更は要確認。")?;
    lane_ids(f, "旧版", old, before)?;
    lane_ids(f, "新版", new, after)
}

fn describe_node(
    f: &mut Formatter<'_>,
    row: &crate::NodeReview<'_>,
    kind: ChangeKind,
) -> fmt::Result {
    use crate::NodeReview;
    match row {
        NodeReview::OldOnly(node) => {
            writeln!(
                f,
                "   根拠　旧版だけにあるノード。再採番の可能性があります。"
            )?;
            node_name(f, "旧版", node)
        }
        NodeReview::NewOnly(node) => {
            writeln!(
                f,
                "   根拠　新版だけにあるノード。再採番の可能性があります。"
            )?;
            node_name(f, "新版", node)
        }
        NodeReview::TypeConflict(old, new) => {
            writeln!(
                f,
                "   根拠　ID が同じでも種別が異なるため対応は未確定です。"
            )?;
            node_name(f, "旧版", old)?;
            node_name(f, "新版", new)
        }
        NodeReview::Matched(old, new, before, after) if kind == ChangeKind::Lane => {
            describe_lanes(f, (old, *before), (new, *after))
        }
        NodeReview::Matched(old, new, ..) if kind == ChangeKind::Pending => {
            pending_node(f, old, new)
        }
        NodeReview::Matched(old, new, ..) if kind == ChangeKind::Layout => {
            writeln!(
                f,
                "   根拠　同じ ID と種別のノードの{}を比較。内容は未確認。",
                if old.kind() == flow_domain::NodeKind::SubProcess {
                    "矩形と展開状態"
                } else if old.label_bounds() != new.label_bounds() {
                    "矩形とラベル位置・サイズ"
                } else {
                    "矩形"
                }
            )?;
            node_bounds(f, "旧版", old)?;
            node_bounds(f, "新版", new)
        }
        NodeReview::Matched(old, new, ..) => {
            if old.kind() == flow_domain::NodeKind::Pool {
                writeln!(f, "   根拠　参加者の ID が一致。内容は未確認。")?;
            } else {
                writeln!(
                    f,
                    "   根拠　同じプロセス内で ID と種別が一致。内容は未確認。"
                )?;
            }
            node_name(f, "旧版", old)?;
            node_name(f, "新版", new)
        }
    }
}

fn kind_name(kind: flow_domain::NodeKind) -> &'static str {
    use flow_domain::NodeKind;
    match kind {
        NodeKind::Start => "開始イベント",
        NodeKind::ConditionalStart => "条件開始",
        NodeKind::TimerStart => "タイマー開始",
        NodeKind::SignalStart => "シグナル開始",
        NodeKind::ErrorEnd => "エラー終了",
        NodeKind::SignalEnd => "シグナル終了",
        NodeKind::MessageStart => "メッセージ開始",
        NodeKind::EscalationEnd => "エスカレーション終了",
        NodeKind::TerminateEnd => "強制終了イベント",
        NodeKind::MessageEnd => "メッセージ終了",
        NodeKind::Boundary(event) => {
            use flow_domain::BoundaryEvent as B;
            match event {
                B::Unknown => "境界イベント",
                B::Message => "境界メッセージ",
                B::Conditional => "境界条件",
                B::Timer => "境界タイマー",
                B::Error => "境界エラー",
                B::Signal => "境界シグナル",
                B::Escalation => "境界エスカレーション",
            }
        }
        NodeKind::Intermediate(event) => {
            use flow_domain::IntermediateEvent as Event;
            match event {
                Event::Catch => "中間受信イベント",
                Event::Throw => "中間送出イベント",
                Event::LinkCatch => "中間リンク受信",
                Event::LinkThrow => "中間リンク送出",
                Event::ConditionalCatch => "中間条件受信",
                Event::TimerCatch => "中間タイマー",
                Event::SignalCatch => "中間シグナル受信",
                Event::SignalThrow => "中間シグナル送出",
                Event::MessageCatch => "中間メッセージ受信",
                Event::EscalationThrow => "中間エスカレーション送出",
                Event::MessageThrow => "中間メッセージ送出",
            }
        }
        NodeKind::End => "終了イベント",
        NodeKind::Pool => "外部プール",
        NodeKind::CallActivity(_) => "呼出アクティビティ",
        NodeKind::SubProcess => "サブプロセス",
        NodeKind::Task => "タスク",
        NodeKind::UserTask => "ユーザータスク",
        NodeKind::ServiceTask => "サービスタスク",
        NodeKind::SendTask => "送信タスク",
        NodeKind::ReceiveTask => "受信タスク",
        NodeKind::ManualTask => "手作業タスク",
        NodeKind::BusinessRuleTask => "業務ルールタスク",
        NodeKind::ScriptTask => "スクリプトタスク",
        NodeKind::Inclusive => "包含分岐・合流",
        NodeKind::Exclusive => "排他分岐",
        NodeKind::EventBased => "イベントベース分岐",
        NodeKind::Parallel => "並列分岐・合流",
    }
}

fn node_name(f: &mut Formatter<'_>, side: &str, node: &flow_domain::FlowNode) -> fmt::Result {
    let kind = if node.internal_pool() {
        "内部プール"
    } else {
        kind_name(node.kind())
    };
    write!(f, "   {side}　{kind} ID {:?}　", node.id().as_str())?;
    if node.kind() == flow_domain::NodeKind::SubProcess {
        let trigger = match node.trigger().event_triggered() {
            Some(true) => "イベント起動",
            Some(false) => "通常起動",
            None => "起動指定を解釈できません",
        };
        write!(f, "triggeredByEvent {trigger}　")?;
    }
    if let Some(value) = node.activity_loop() {
        loop_description(f, value)?;
    }
    if node.kind() == flow_domain::NodeKind::ScriptTask {
        script_details(f, node)?;
    }
    if let Some(value) = node.effective_implementation() {
        write!(f, "実装方式 {value:?}　")?;
    }
    if let Some(target) = node.called_element() {
        write!(f, "呼出先 {:?}　", target.as_str())?;
    }
    if let Some(parent) = node.parent() {
        write!(f, "親 {:?}　", parent.as_str())?;
    }
    if let Some(a) = node.attachment() {
        let flag = |v| match v {
            Some(true) => "あり",
            Some(false) => "なし",
            None => "指定なし",
        };
        write!(
            f,
            "取付先 {:?}　割込 {}　並列 {}　",
            a.activity.as_str(),
            flag(a.cancel),
            flag(a.parallel)
        )?;
    }
    event_details(f, node)?;
    name_value(f, node.name())?;
    writeln!(f)
}

fn script_details(f: &mut Formatter<'_>, node: &flow_domain::FlowNode) -> fmt::Result {
    for (key, value) in [("形式", node.script_format()), ("本文", node.script_body())] {
        match value {
            Some(text) => write!(f, "{key} {text:?}　")?,
            None => write!(f, "{key}指定なし　")?,
        }
    }
    Ok(())
}

fn event_details(f: &mut Formatter<'_>, node: &flow_domain::FlowNode) -> fmt::Result {
    for (label, target) in [
        ("エラー", node.error_ref()),
        ("シグナル", node.signal_ref()),
        ("エスカレーション", node.escalation_ref()),
        ("メッセージ", node.message_ref()),
    ] {
        if let Some(key) = target {
            write!(f, "{label} {:?}　", key.as_str())?;
        }
    }
    if let Some(link) = node.link_name() {
        write!(f, "リンク {link:?}　")?;
    }
    if let Some(expr) = node.event_expression() {
        let unit = match expr.kind {
            flow_domain::EventExpressionKind::Condition => "条件式",
            flow_domain::EventExpressionKind::Date => "日時",
            flow_domain::EventExpressionKind::Duration => "期間",
            flow_domain::EventExpressionKind::Cycle => "周期",
        };
        write!(f, "{unit} {:?}　", expr.text)?;
        if let Some(language) = &expr.language {
            write!(f, "言語 {language:?}　")?;
        }
    }
    Ok(())
}

fn name_value(f: &mut Formatter<'_>, name: Option<&str>) -> fmt::Result {
    match name {
        Some(value) => write!(f, "{value:?}"),
        None => f.write_str("名称なし"),
    }
}

fn label_area(f: &mut Formatter<'_>, bounds: Option<&flow_domain::Bounds>) -> fmt::Result {
    if let Some(b) = bounds {
        write!(
            f,
            "ラベル ({}, {}) 幅 {} 高さ {}　",
            b.origin().x(),
            b.origin().y(),
            b.width(),
            b.height()
        )?;
    }
    Ok(())
}

fn node_bounds(f: &mut Formatter<'_>, side: &str, node: &flow_domain::FlowNode) -> fmt::Result {
    write!(f, "   {side}　ID {:?}　", node.id().as_str())?;
    label_area(f, node.label_bounds())?;
    if node.internal_pool() {
        f.write_str(match node.pool_horizontal() {
            Some(true) => "プール横向き　",
            Some(false) => "プール縦向き　",
            None => "プール向き未指定　",
        })?;
    }
    if node.kind() == flow_domain::NodeKind::Exclusive {
        f.write_str(if node.marker_visible() {
            "×を表示　"
        } else {
            "×を非表示　"
        })?;
    }
    if node.kind() == flow_domain::NodeKind::SubProcess {
        let state = if node.collapsed() {
            "折りたたみ"
        } else {
            "展開"
        };
        write!(f, "{state}　")?;
    }
    match node.bounds() {
        None => writeln!(f, "図形なし"),
        Some(rect) => writeln!(
            f,
            "位置 ({}, {})　幅 {}　高さ {}",
            rect.origin().x(),
            rect.origin().y(),
            rect.width(),
            rect.height()
        ),
    }
}

fn loop_description(f: &mut Formatter<'_>, value: &flow_domain::ActivityLoop) -> fmt::Result {
    use flow_domain::LoopKind;
    let name = match value.kind {
        LoopKind::Standard {
            test_before: Some(true),
        } => "標準反復（前判定）",
        LoopKind::Standard {
            test_before: Some(false),
        } => "標準反復（後判定）",
        LoopKind::Standard { test_before: None } => "標準反復（判定時点の指定なし）",
        LoopKind::MultiInstance {
            sequential: Some(true),
        } => "複数インスタンス（逐次）",
        LoopKind::MultiInstance {
            sequential: Some(false),
        } => "複数インスタンス（並列）",
        LoopKind::MultiInstance { sequential: None } => "複数インスタンス（既定の並列）",
    };
    write!(f, "{name}　")?;
    if let Some(id) = &value.id {
        write!(f, "反復 ID {:?}　", id.as_str())?;
    }
    Ok(())
}
