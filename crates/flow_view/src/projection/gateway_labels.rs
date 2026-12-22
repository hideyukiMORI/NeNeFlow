use alloc::collections::BTreeMap;
use flow_domain::{Bounds, ElementId, Process, Waypoint};

/// ラベル座標のない分岐・合流の下端に接する線。値は右に避ける場合に真。
pub(crate) struct GatewayLabels<'a>(BTreeMap<&'a ElementId, bool>);

impl<'a> GatewayLabels<'a> {
    pub(crate) fn new(process: &'a Process) -> Self {
        let frames: BTreeMap<_, _> = process
            .visible_nodes()
            .filter(|n| {
                n.kind().external_label()
                    && !n.kind().is_event()
                    && n.label_bounds().is_none()
                    && n.name().is_some_and(|s| !s.is_empty())
            })
            .filter_map(|n| Some((n.id(), n.bounds()?)))
            .collect();
        let mut sides = BTreeMap::new();
        if frames.is_empty() {
            return Self(sides);
        }
        for flow in process.visible_flows().filter(|f| !f.is_message()) {
            let Some(line) = flow.layout() else {
                continue;
            };
            let points = line.points();
            let last = points.len() - 1;
            for (id, i, j, entering) in [
                (flow.source(), 0, 1, false),
                (flow.target(), last, last - 1, true),
            ] {
                if let Some(b) = frames.get(id)
                    && let Some(right) = avoid(b, &points[i], &points[j], entering)
                {
                    sides.entry(id).or_insert(right);
                }
            }
        }
        Self(sides)
    }

    pub(crate) fn offset(&self, id: &ElementId, width: f64) -> f64 {
        let dx = width / 2. + 6.;
        match self.0.get(id) {
            Some(true) => dx,
            Some(false) => -dx,
            None => 0.,
        }
    }
}

fn avoid(b: &Bounds, end: &Waypoint, next: &Waypoint, entering: bool) -> Option<bool> {
    let (cx, cy) = b.center();
    if end.y() < cy + b.height() * 0.25 || next.y() <= end.y() {
        return None;
    }
    let dx = next.x() - cx;
    Some(if dx.abs() < 1. { entering } else { dx < 0. })
}

#[test]
fn gateway_label_offsets_use_both_ends_and_keep_explicit_bounds()
-> Result<(), flow_domain::DiagramRejection> {
    use flow_domain::{DiagramRejection, EdgeLayout, FlowNode, FlowSource, NodeKind, SequenceFlow};
    let id = |s| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
    let a = FlowNode::new(id("A")?, NodeKind::Inclusive, Some("分岐".into()))
        .with_bounds(Bounds::new(0., 0., 40., 40.)?);
    let b = FlowNode::new(id("B")?, NodeKind::Parallel, Some("合流".into()))
        .with_bounds(Bounds::new(200., 0., 40., 40.)?);
    let flow = SequenceFlow::new(
        id("F")?,
        FlowSource::Node(a.id().clone()),
        b.id().clone(),
        None,
    )
    .with_layout(EdgeLayout::new(alloc::vec![
        Waypoint::new(20., 40.)?,
        Waypoint::new(20., 120.)?,
        Waypoint::new(220., 120.)?,
        Waypoint::new(220., 40.)?
    ])?);
    let doc =
        Process::new(None, None, alloc::vec![flow]).with_nodes(alloc::vec![a.clone(), b.clone()]);
    let labels = GatewayLabels::new(&doc);
    assert_eq!(labels.offset(a.id(), 40.), -26.);
    assert_eq!(labels.offset(b.id(), 40.), 26.);
    let positioned = a
        .clone()
        .with_label_bounds(Some(Bounds::new(2., 68., 20., 20.)?));
    let doc = doc.with_nodes(alloc::vec![positioned, b]);
    assert_eq!(GatewayLabels::new(&doc).offset(a.id(), 40.), 0.);
    Ok(())
}

#[test]
fn gateway_label_ignores_top_and_side_connections() -> Result<(), flow_domain::LayoutRejection> {
    let frame = Bounds::new(10., 10., 40., 40.)?;
    let other = Waypoint::new(30., 100.)?;
    for start in [Waypoint::new(30., 10.)?, Waypoint::new(50., 30.)?] {
        assert_eq!(avoid(&frame, &start, &other, false), None);
    }
    Ok(())
}
