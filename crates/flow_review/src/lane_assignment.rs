use flow_domain::{ElementId, FlowNode, Lane, Process};

/// レーンの並び順や寸法は所属の同一性に含まない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneAssignment<'a> {
    pub direct: (&'a ElementId, &'a str),
    pub parent: Option<(&'a ElementId, &'a str)>,
}

impl<'a> LaneAssignment<'a> {
    pub(crate) fn lookup(process: &'a Process) -> impl Fn(&FlowNode) -> Option<Self> {
        let parent = process.lane_parent();
        let marked = parent
            .and_then(|p| p.review_header(process.lanes()))
            .is_some();
        let outer = parent.map(|p| identity(&p.lane));
        move |node| {
            let lane = process.lane_of(node)?;
            Some(Self {
                direct: identity(lane),
                parent: if marked && !lane.review_child() {
                    None
                } else {
                    outer
                },
            })
        }
    }
}

fn identity(lane: &Lane) -> (&ElementId, &str) {
    (lane.id(), lane.name())
}
