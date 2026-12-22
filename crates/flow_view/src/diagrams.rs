use crate::labels::Labels;
use alloc::{string::String, vec::Vec};
use flow_domain::Process;

pub struct Diagrams {
    pub(crate) sides: [Vec<crate::glyph::Glyph>; 2],
    pub(crate) bounds: [f64; 4],
    pub(crate) limited: bool,
    pub(crate) summary: [String; 5],
}

impl Diagrams {
    pub fn project(old: &Process, new: &Process, report: &flow_review::ReviewReport<'_>) -> Self {
        use flow_review::ChangeKind;
        let counts = [
            report.count(ChangeKind::Condition),
            report.count(ChangeKind::Layout),
            report.pending_count(),
        ];
        Self::assemble(old, new, counts, &Labels::new(report))
    }

    fn assemble(old: &Process, new: &Process, counts: [usize; 3], labels: &Labels<'_>) -> Self {
        let a = old.comparison_limits();
        let b = new.comparison_limits();
        let [conditions, layout, pending] = counts;
        let summary = [
            alloc::format!("条件 {conditions}　配置 {layout}"),
            alloc::format!("対応保留　{pending}"),
            alloc::format!(
                "対象外　{} / {}",
                a.unsupported_model() + a.unsupported_diagram(),
                b.unsupported_model() + b.unsupported_diagram()
            ),
            alloc::format!("拡張　{} / {}", a.extensions(), b.extensions()),
            alloc::format!(
                "未評価式　{} / {}",
                a.unevaluated_conditions(),
                b.unevaluated_conditions()
            ),
        ];
        let mut out = Self {
            sides: [Vec::new(), Vec::new()],
            bounds: [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            limited: false,
            summary,
        };
        for (index, process) in [old, new].into_iter().enumerate() {
            if !out.collect(index, process, labels) {
                out.sides = [Vec::new(), Vec::new()];
                out.limited = true;
                break;
            }
        }
        out
    }

    fn collect(&mut self, index: usize, process: &Process, labels: &Labels<'_>) -> bool {
        use crate::glyph::Glyph;
        let mut budget = 4000;
        for flow in process.visible_flows() {
            let Some(edge) = flow.layout() else { continue };
            if edge.points().len() > budget {
                return false;
            }
            budget -= edge.points().len();
            let mut points = Vec::new();
            for p in edge.points() {
                let point = [p.x(), p.y()];
                if !self.include(point) {
                    return false;
                }
                points.push(point);
            }
            self.sides[index].push(Glyph::Route(
                points,
                flow.into(),
                labels.numbers(crate::element_key::ElementKey::Flow(flow.id())),
            ));
        }
        let starts = crate::projection::EventStarts::new(process);
        let insets = crate::projection::TaskInsets::new(process);
        for node in crate::projection::paint_order(process) {
            if let Some(area) = node.bounds() {
                if budget == 0 {
                    return false;
                }
                budget -= 1;
                let a = [area.origin().x(), area.origin().y()];
                let b = [a[0] + area.width(), a[1] + area.height()];
                if !self.include(a) || !self.include(b) || b[0] <= a[0] || b[1] <= a[1] {
                    return false;
                }
                let name = node
                    .name()
                    .unwrap_or(node.id().as_str())
                    .chars()
                    .take(96)
                    .collect::<String>();
                let start = crate::projection::start_marker(&starts, node);
                let mut symbol = crate::node_symbol::NodeSymbol::project(node, start);
                symbol.insets = insets.for_node(node);
                self.sides[index].push(Glyph::Node(
                    symbol,
                    a,
                    b,
                    name,
                    labels.numbers(crate::element_key::ElementKey::Node(node.id())),
                    start.map(|n| {
                        alloc::boxed::Box::new(
                            labels.numbers(crate::element_key::ElementKey::Node(n.id())),
                        )
                    }),
                ));
            }
        }
        true
    }

    fn include(&mut self, [x, y]: [f64; 2]) -> bool {
        if x.abs() > 1e100 || y.abs() > 1e100 {
            return false;
        }
        let [a, b, c, d] = self.bounds;
        self.bounds = [a.min(x), b.min(y), c.max(x), d.max(y)];
        true
    }

    pub(crate) fn has_content(&self) -> bool {
        self.limited || self.sides.iter().any(|side| !side.is_empty())
    }
}

#[test]
fn empty_and_unsupported_coordinates_never_create_shapes() {
    let empty = Process::new(None, None, Vec::new());
    let mut view = Diagrams::assemble(&empty, &empty, [0; 3], &Labels::empty());
    assert!(!view.has_content());
    assert!(!view.include([1e110, 2.]));
    assert!(view.sides.iter().all(Vec::is_empty));
}

#[test]
fn boundary_insets_compare_each_side_independently() -> Result<(), flow_domain::DiagramRejection> {
    use flow_domain::{
        Attachment, BoundaryEvent, Bounds, DiagramRejection, ElementId, FlowNode, NodeKind,
    };
    let key = |id| ElementId::parse(id).map_err(|_| DiagramRejection::UnknownNode);
    let host = FlowNode::new(key("Host")?, NodeKind::Task, None)
        .with_bounds(Bounds::new(10., 20., 160., 80.)?);
    let event = FlowNode::new(
        key("Alert")?,
        NodeKind::Boundary(BoundaryEvent::Signal),
        None,
    )
    .with_attachment(Some(Attachment {
        activity: key("Host")?,
        cancel: None,
        parallel: None,
    }))
    .with_bounds(Bounds::new(74., 84., 32., 32.)?);
    let old = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![host.clone()]);
    let new = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![event, host]);
    let view = Diagrams::assemble(&old, &new, [0; 3], &Labels::empty());
    for (side, bottom) in view.sides.iter().zip([0., 0.2]) {
        let Some(crate::glyph::Glyph::Node(symbol, ..)) = side.first() else {
            return Err(DiagramRejection::UnknownNode);
        };
        assert_eq!(symbol.insets, [0., 0., 0., bottom]);
    }
    Ok(())
}

#[test]
fn shared_extent_keeps_both_origins() {
    let empty = Process::new(None, None, Vec::new());
    let mut view = Diagrams::assemble(&empty, &empty, [0; 3], &Labels::empty());
    assert!(view.include([-30., 20.]));
    assert!(view.include([100., 50.]));
    assert!(view.include([0., -10.]));
    assert_eq!(view.bounds, [-30., -10., 100., 50.]);
}

#[test]
fn folded_start_numbers_are_independent_of_parent_and_layout()
-> Result<(), flow_domain::DiagramRejection> {
    use flow_domain::{Bounds, DiagramRejection, ElementId, FlowNode, NodeKind, SubprocessTrigger};
    use flow_review::{Origin, ReviewSession, review_flows};
    let key = |id| ElementId::parse(id).map_err(|_| DiagramRejection::UnknownNode);
    let owner = key("A")?;
    let model = |name: &str, x: f64, interrupt: bool| -> Result<_, DiagramRejection> {
        let parent = FlowNode::new(owner.clone(), NodeKind::SubProcess, Some(name.into()))
            .with_bounds(Bounds::new(x, 0., 320., 150.)?)
            .with_collapsed(true)
            .with_subprocess_trigger(SubprocessTrigger::Event);
        let start = FlowNode::new(key("B")?, NodeKind::MessageStart, None)
            .with_bounds(Bounds::new(55., 45., 36., 36.)?)
            .with_parent(Some(owner.clone()))
            .with_start_interrupting(Some(interrupt));
        Ok(Process::new(Some(key("P")?), None, alloc::vec![])
            .with_nodes(alloc::vec![parent, start]))
    };
    let old = model("旧", 0., true)?;
    let new = model("新", 10., false)?;
    let mut session = ReviewSession::<(), ()>::empty();
    let report = review_flows(&session.begin(), &old, &new, Origin::ConfirmedSame)
        .map_err(|_| DiagramRejection::UnknownNode)?;
    let view = Diagrams::project(&old, &new, &report);
    for side in &view.sides {
        let [parent] = side.as_slice() else {
            return Err(DiagramRejection::UnknownNode);
        };
        assert_eq!(parent.mark(0).label(), "1–2");
        assert_eq!(parent.mark(1).label(), "1");
        assert_eq!(
            parent.start_mark(0).map(crate::mark::Mark::label),
            Some("3")
        );
        assert_eq!(
            parent.start_mark(1).map(crate::mark::Mark::label),
            Some("2")
        );
    }
    let expanded = old.toggled(&owner)?;
    let report = review_flows(&session.begin(), &expanded, &new, Origin::ConfirmedSame)
        .map_err(|_| DiagramRejection::UnknownNode)?;
    let view = Diagrams::project(&expanded, &new, &report);
    assert!(view.sides[0].iter().all(|g| g.start_mark(0).is_none()));
    assert_eq!(
        view.sides[0]
            .iter()
            .filter(|g| g.mark(0).includes(3))
            .count(),
        1
    );
    Ok(())
}
