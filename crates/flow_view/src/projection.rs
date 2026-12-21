use flow_domain::{BranchRole, Condition, FlowSource, SequenceFlow, Waypoint};

pub(crate) const LANE_HEADER: f64 = 96.;

/// 半径7のひし形の中心を原点とする2本の線。画面・ツール・印刷で共有する。
pub(crate) fn gateway_mark(kind: flow_domain::NodeKind) -> &'static [[i32; 4]] {
    use flow_domain::NodeKind;
    match kind {
        NodeKind::Exclusive => &[[-2, -2, 2, 2], [-2, 2, 2, -2]],
        NodeKind::Parallel => &[[-3, 0, 3, 0], [0, -3, 0, 3]],
        NodeKind::Start | NodeKind::End | NodeKind::Task => &[],
    }
}

pub(crate) fn caption<'a>(
    flow: &'a SequenceFlow,
    preview: Option<&flow_domain::EdgeLayout>,
    text: &'static crate::canvas_text::CanvasText,
) -> Option<(&'a str, f64, f64)> {
    let label = if matches!(
        flow.origin(),
        FlowSource::Exclusive {
            role: BranchRole::Default,
            ..
        }
    ) {
        text.default_label
    } else if let Condition::Expression(text) = flow.condition() {
        text
    } else {
        flow.name().unwrap_or("")
    };
    if label.is_empty() {
        return None;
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
