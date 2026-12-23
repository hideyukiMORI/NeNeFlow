mod gateway_labels;
pub(crate) use gateway_labels::GatewayLabels;
mod event_starts;
pub(crate) use event_starts::{start_diameter, start_marker};
pub(crate) use flow_domain::EventStarts;
mod task_insets;
pub(crate) use task_insets::{TaskInsets, side_edge, task_text_rect};
mod loop_layout;
pub(crate) use loop_layout::LoopLayout;
mod heading_limits;
use flow_domain::{Condition, SequenceFlow, Waypoint};
pub(crate) use heading_limits::HeadingLimits;

// 内部プールの参加者名は枠外の左。初めて改名する前から領域を確保する。
pub(crate) const POOL_MARGIN: i32 = 76;
pub(crate) const POOL_WIDTH: i32 = POOL_MARGIN - 6;
pub(crate) const POOL_HEIGHT: i32 = 18;

pub(crate) fn pool_heading(x: f32, center: f32) -> (f32, f32) {
    (x - POOL_MARGIN as f32, center - POOL_HEIGHT as f32 / 2.)
}

// 境界イベントは取付先より後に描く。選択はこの逆順。XML と巡回順は変えない。
pub(crate) fn paint_order(
    p: &flow_domain::Process,
) -> impl DoubleEndedIterator<Item = &flow_domain::FlowNode> {
    let visible = p.visible_nodes();
    let attached = |n: &&flow_domain::FlowNode| n.attachment().is_some();
    visible
        .clone()
        .filter(move |n| !attached(n))
        .chain(visible.filter(attached))
}

pub(crate) fn lane_headers(
    p: &flow_domain::Process,
) -> impl Iterator<Item = (&flow_domain::Lane, f64, bool)> {
    let left = p.lanes().first().map_or(0., |l| l.bounds().origin().x());
    let parent = p.lane_parent().map(|owner| {
        let size = owner
            .review_header(p.lanes())
            .unwrap_or(left - owner.lane.bounds().origin().x());
        (&owner.lane, size, true)
    });
    let mut heights = alloc::collections::BTreeMap::new();
    let width = if p.vertical_lanes() {
        for n in p.nodes() {
            if let (Some(row), Some(b)) = (p.lane_of(n), n.bounds()) {
                let gap = (b.origin().y() - row.bounds().origin().y() - 4.).max(1.);
                let h = heights.entry(row.id()).or_insert(30_f64);
                *h = h.min(gap);
            }
        }
        30.
    } else if p.lanes().is_empty() {
        0.
    } else {
        p.nodes()
            .iter()
            .filter_map(|n| {
                Some(n.bounds()?.origin().x() - p.lane_of(n)?.bounds().origin().x() - 8.)
            })
            .fold(96., f64::min)
            .max(1.)
    };
    parent.into_iter().chain(p.lanes().iter().map(move |l| {
        let size = if l.vertical() {
            heights
                .get(l.id())
                .copied()
                .unwrap_or(width)
                .min(l.bounds().height())
        } else {
            width.min(l.bounds().width())
        };
        (l, size, false)
    }))
}

pub(crate) fn data_state_name(item: &flow_domain::DataItem) -> Option<&str> {
    item.state()?
        .name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
}

/// 表示専用。定義の状態は参照側に補わない。
pub(crate) fn data_caption<'a>(
    process: &'a flow_domain::Process,
    item: &'a flow_domain::DataItem,
) -> Option<alloc::borrow::Cow<'a, str>> {
    use alloc::borrow::Cow;
    use flow_domain::DataItem;
    let DataItem::Reference { target, name, .. } = item else {
        return None;
    };
    let alias = name.as_deref().filter(|s| !s.is_empty());
    let Some(status) = data_state_name(item) else {
        return alias.map(Cow::Borrowed);
    };
    let definition = match process.referenced_object(target) {
        Some(DataItem::Object { name, .. }) => name.as_deref(),
        Some(DataItem::Reference { .. }) | None => None,
    };
    let title = definition.filter(|s| !s.trim().is_empty()).or(alias);
    Some(Cow::Owned(match title {
        Some(title) if !title.trim().is_empty() => alloc::format!("{title} [{status}]"),
        Some(_) | None => alloc::format!("[{status}]"),
    }))
}

const STORE_MARK: &[&[(u8, u8)]] = &[
    &[
        (0, 12),
        (4, 7),
        (14, 4),
        (30, 1),
        (50, 0),
        (70, 1),
        (86, 4),
        (96, 7),
        (100, 12),
        (100, 88),
        (96, 93),
        (86, 96),
        (70, 99),
        (50, 100),
        (30, 99),
        (14, 96),
        (4, 93),
        (0, 88),
        (0, 12),
    ],
    &[
        (0, 12),
        (4, 17),
        (14, 20),
        (30, 23),
        (50, 24),
        (70, 23),
        (86, 20),
        (96, 17),
        (100, 12),
    ],
    &[
        (0, 23),
        (4, 28),
        (14, 31),
        (30, 34),
        (50, 35),
        (70, 34),
        (86, 31),
        (96, 28),
        (100, 23),
    ],
    &[
        (0, 34),
        (4, 39),
        (14, 42),
        (30, 45),
        (50, 46),
        (70, 45),
        (86, 42),
        (96, 39),
        (100, 34),
    ],
];

/// 単位は外接矩形に対する百分率。先頭の輪郭は閉じ、内側の線は別に描く。
pub(crate) fn data_mark(
    process: &flow_domain::Process,
    target: &flow_domain::DataTarget,
) -> impl Iterator<Item = &'static [(u8, u8)]> {
    const COLLECTION: &[&[(u8, u8)]] = &[
        &[(34, 66), (34, 90)],
        &[(50, 66), (50, 90)],
        &[(66, 66), (66, 90)],
    ];
    let shape: &'static [&[(u8, u8)]] = if target.is_object() {
        &[
            &[(0, 0), (72, 0), (100, 20), (100, 100), (0, 100), (0, 0)],
            &[(72, 0), (72, 20), (100, 20)],
        ]
    } else {
        STORE_MARK
    };
    let mark = if process.references_collection(target) {
        COLLECTION
    } else {
        &[]
    };
    shape.iter().chain(mark).copied()
}

const USER_MARK: &[&[(u8, u8)]] = &[
    &[
        (6, 5),
        (7, 2),
        (9, 1),
        (11, 1),
        (13, 2),
        (14, 5),
        (13, 9),
        (11, 11),
        (9, 11),
        (7, 9),
        (6, 5),
    ],
    &[
        (8, 10),
        (7, 12),
        (3, 14),
        (2, 16),
        (2, 19),
        (18, 19),
        (18, 16),
        (17, 14),
        (13, 12),
        (12, 10),
    ],
    &[(7, 12), (10, 16), (13, 12)],
];
const SERVICE_MARK: &[&[(u8, u8)]] = &[
    &[
        (8, 0),
        (12, 0),
        (12, 3),
        (14, 4),
        (16, 2),
        (18, 4),
        (16, 6),
        (17, 8),
        (20, 8),
        (20, 12),
        (17, 12),
        (16, 14),
        (18, 16),
        (16, 18),
        (14, 16),
        (12, 17),
        (12, 20),
        (8, 20),
        (8, 17),
        (6, 16),
        (4, 18),
        (2, 16),
        (4, 14),
        (3, 12),
        (0, 12),
        (0, 8),
        (3, 8),
        (4, 6),
        (2, 4),
        (4, 2),
        (6, 4),
        (8, 3),
        (8, 0),
    ],
    &[
        (7, 9),
        (9, 7),
        (11, 7),
        (13, 9),
        (13, 11),
        (11, 13),
        (9, 13),
        (7, 11),
        (7, 9),
    ],
];

const MANUAL_MARK: &[&[(u8, u8)]] = &[
    &[
        (1, 7),
        (5, 7),
        (9, 2),
        (11, 2),
        (12, 3),
        (10, 6),
        (18, 6),
        (19, 7),
        (19, 9),
        (17, 10),
        (18, 12),
        (17, 14),
        (16, 14),
        (16, 16),
        (15, 17),
        (7, 17),
        (5, 15),
        (1, 15),
        (1, 7),
    ],
    &[(5, 7), (5, 15)],
    &[(12, 10), (17, 10)],
    &[(12, 14), (16, 14)],
];

const SCRIPT_MARK: &[&[(u8, u8)]] = &[
    &[(2, 5), (2, 3), (4, 1), (16, 1), (18, 3), (18, 5), (14, 5)],
    &[
        (16, 1),
        (14, 3),
        (14, 17),
        (12, 19),
        (2, 19),
        (1, 17),
        (1, 15),
        (5, 15),
    ],
    &[(5, 15), (5, 3), (4, 1)],
    &[(5, 15), (10, 15), (10, 17), (12, 19)],
    &[(7, 6), (12, 6)],
    &[(7, 9), (12, 9)],
    &[(7, 12), (12, 12)],
];

const RULE_MARK: &[&[(u8, u8)]] = &[
    &[(1, 2), (19, 2), (19, 18), (1, 18), (1, 2)],
    &[(1, 7), (19, 7)],
    &[(1, 12), (19, 12)],
    &[(7, 7), (7, 18)],
];

/// 20×20の座標でタスクの記号を定義し、画面・ツール・印刷で共有する。
pub(crate) fn task_mark(kind: flow_domain::NodeKind) -> &'static [&'static [(u8, u8)]] {
    use flow_domain::NodeKind;
    match kind {
        NodeKind::UserTask | NodeKind::CallActivity(flow_domain::CallKind::UserTask) => USER_MARK,
        NodeKind::CallActivity(
            flow_domain::CallKind::Task
            | flow_domain::CallKind::Process
            | flow_domain::CallKind::Unspecified,
        ) => &[],
        NodeKind::ServiceTask => SERVICE_MARK,
        NodeKind::ManualTask => MANUAL_MARK,
        NodeKind::BusinessRuleTask => RULE_MARK,
        NodeKind::ScriptTask => SCRIPT_MARK,
        NodeKind::ReceiveTask | NodeKind::SendTask => &[],
        NodeKind::Pool
        | NodeKind::SubProcess
        | NodeKind::Task
        | NodeKind::Start
        | NodeKind::Boundary(_)
        | NodeKind::Intermediate(_)
        | NodeKind::SignalStart
        | NodeKind::MessageStart
        | NodeKind::ConditionalStart
        | NodeKind::TimerStart
        | NodeKind::SignalEnd
        | NodeKind::MessageEnd
        | NodeKind::ErrorEnd
        | NodeKind::EscalationEnd
        | NodeKind::TerminateEnd
        | NodeKind::End
        | NodeKind::Exclusive
        | NodeKind::EventBased
        | NodeKind::Inclusive
        | NodeKind::Parallel => &[],
    }
}

/// 記号の左上に一辺の1/4の余白を置く。
pub(crate) fn task_mark_size(kind: flow_domain::NodeKind, w: f64, h: f64) -> f64 {
    if task_mark(kind).is_empty() && !(kind.is_task() && kind.message_direction().is_some()) {
        0.
    } else {
        20_f64.min(w / 5.).min(h / 2.5)
    }
}

/// 半径7のひし形の中心を原点とする2本の線。画面・ツール・印刷で共有する。
pub(crate) fn gateway_mark(kind: flow_domain::NodeKind, visible: bool) -> &'static [[i32; 4]] {
    use flow_domain::NodeKind;
    match kind {
        NodeKind::Exclusive if !visible => &[],
        NodeKind::Exclusive => &[[-2, -2, 2, 2], [-2, 2, 2, -2]],
        NodeKind::EventBased | NodeKind::Inclusive => &[],
        NodeKind::Parallel => &[[-3, 0, 3, 0], [0, -3, 0, 3]],
        NodeKind::CallActivity(_)
        | NodeKind::Pool
        | NodeKind::SubProcess
        | NodeKind::Start
        | NodeKind::Boundary(_)
        | NodeKind::Intermediate(_)
        | NodeKind::SignalStart
        | NodeKind::MessageStart
        | NodeKind::ConditionalStart
        | NodeKind::TimerStart
        | NodeKind::SignalEnd
        | NodeKind::MessageEnd
        | NodeKind::ErrorEnd
        | NodeKind::EscalationEnd
        | NodeKind::TerminateEnd
        | NodeKind::End
        | NodeKind::Task
        | NodeKind::UserTask
        | NodeKind::ServiceTask
        | NodeKind::ManualTask
        | NodeKind::BusinessRuleTask
        | NodeKind::ScriptTask
        | NodeKind::SendTask
        | NodeKind::ReceiveTask => &[],
    }
}

pub(crate) fn caption<'a>(
    flow: &'a SequenceFlow,
    preview: Option<&flow_domain::EdgeLayout>,
    text: &'static crate::canvas_text::CanvasText,
) -> Option<(&'a str, f64, f64)> {
    let label = if flow.is_default() {
        text.default_label
    } else if let Condition::Expression(text) = flow.condition() {
        text
    } else {
        flow.name().unwrap_or("")
    };
    if label.is_empty() {
        return None;
    }
    if let Some(area) = flow.label_bounds() {
        let (x, y) = area.center();
        return Some((label, x, y));
    }
    let pair = preview
        .or_else(|| flow.layout())?
        .points()
        .windows(2)
        .max_by(|a, b| length(a).total_cmp(&length(b)))?;
    Some((
        label,
        (pair[0].x() + pair[1].x()) / 2.,
        (pair[0].y() + pair[1].y()) / 2.,
    ))
}
fn length(pair: &[Waypoint]) -> f64 {
    (pair[0].x() - pair[1].x()).abs() + (pair[0].y() - pair[1].y()).abs()
}

pub(crate) const TERMINATE_RADIUS: f64 = 0.29;

/// タイマー文字盤と針。中心を原点に半径18で画面と印刷に共用する。
pub(crate) const CLOCK_RADIUS: i32 = 11;
pub(crate) const CONDITION_LINES: [[i32; 4]; 8] = [
    [-7, -9, 7, -9],
    [7, -9, 7, 9],
    [7, 9, -7, 9],
    [-7, 9, -7, -9],
    [-4, -6, 4, -6],
    [-4, -2, 4, -2],
    [-4, 2, 4, 2],
    [-4, 6, 4, 6],
];
pub(crate) const CLOCK_LINES: [[i32; 4]; 14] = [
    [0, -11, 0, -9],
    [5, -9, 4, -7],
    [9, -5, 7, -4],
    [11, 0, 9, 0],
    [9, 5, 7, 4],
    [5, 9, 4, 7],
    [0, 11, 0, 9],
    [-5, 9, -4, 7],
    [-9, 5, -7, 4],
    [-11, 0, -9, 0],
    [-9, -5, -7, -4],
    [-5, -9, -4, -7],
    [0, 0, -4, -4],
    [0, 0, 6, -4],
];

/// 50単位の菱形内の二重円と五角形。画面と印刷が参照する。
pub(crate) const INCLUSIVE_RADIUS: f64 = 0.24;
pub(crate) const WAIT_RINGS: [i32; 2] = [15, 12];
pub(crate) const WAIT_MARK: [[i32; 2]; 6] = [[0, -9], [9, -3], [5, 7], [-5, 7], [-9, -3], [0, -9]];
pub(crate) fn event_polygon(kind: flow_domain::NodeKind) -> Option<&'static [[i32; 2]]> {
    if kind.is_link() {
        Some(&[
            [-10, -4],
            [2, -4],
            [2, -8],
            [11, 0],
            [2, 8],
            [2, 4],
            [-10, 4],
            [-10, -4],
        ])
    } else if kind.is_error_event() {
        Some(&[
            [-10, 7],
            [-3, -9],
            [2, 1],
            [10, -7],
            [3, 9],
            [-2, -1],
            [-10, 7],
        ])
    } else if kind.is_signal() {
        Some(&[[0, -10], [9, 7], [-9, 7], [0, -10]])
    } else if kind.is_escalation() {
        Some(&ESCALATION_MARK)
    } else {
        None
    }
}
const ESCALATION_MARK: [[i32; 2]; 5] = [[0, -9], [8, 8], [0, 3], [-8, 8], [0, -9]];
