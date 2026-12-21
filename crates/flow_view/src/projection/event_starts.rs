use flow_domain::{EventStarts, FlowNode};

pub(crate) fn start_marker<'a>(starts: &EventStarts<'a>, owner: &FlowNode) -> Option<&'a FlowNode> {
    if !owner.collapsed() {
        return None;
    }
    starts
        .unique(owner)
        .filter(|n| n.kind().is_triggered_start())
}

/// 左上の開始記号と下辺の展開記号が重ならない大きさにする。
pub(crate) fn start_diameter(w: f64, h: f64) -> f64 {
    22_f64.min(w * 0.28).min(h * 0.34)
}
