use flow_domain::{BranchRole, Condition, FlowSource, SequenceFlow, Waypoint};

pub(crate) const LANE_HEADER: f64 = 96.;

pub(crate) fn caption(flow: &SequenceFlow) -> Option<(&str, f64, f64)> {
    let label = if matches!(
        flow.origin(),
        FlowSource::Exclusive {
            role: BranchRole::Default,
            ..
        }
    ) {
        "既定"
    } else if let Condition::Expression(text) = flow.condition() {
        text
    } else {
        flow.name().unwrap_or("")
    };
    if label.is_empty() {
        return None;
    }
    let pair = flow
        .layout()?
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
