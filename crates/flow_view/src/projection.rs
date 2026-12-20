use flow_domain::{BranchRole, Condition, FlowSource, SequenceFlow, Waypoint};

pub(crate) const LANE_HEADER: f64 = 96.;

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
