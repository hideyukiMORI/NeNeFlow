use flow_domain::{Condition, FlowSource, SequenceFlow};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RouteKind {
    Regular,
    Conditional,
    Default,
    Message,
}

impl From<&SequenceFlow> for RouteKind {
    fn from(flow: &SequenceFlow) -> Self {
        if flow.is_message() {
            Self::Message
        } else if flow.is_default() {
            Self::Default
        } else if matches!(flow.origin(), FlowSource::Node(_))
            && matches!(flow.condition(), Condition::Expression(_))
        {
            Self::Conditional
        } else {
            Self::Regular
        }
    }
}

impl RouteKind {
    /// BPMN 図8.33・8.34。重複点を飛ばし、最初の区間の後半を矢印に残す。
    pub(crate) fn vertices(
        self,
        mut points: impl Iterator<Item = (f64, f64)>,
    ) -> impl Iterator<Item = (f64, f64)> {
        let shape: &[(f64, f64)] = match self {
            Self::Regular | Self::Message => &[],
            // 同じポートから出る隣の線と重ならないよう、始点の近くに余白を取る。
            Self::Default => &[(12., -3.), (17., 4.)],
            Self::Conditional => &[(12., 0.), (18., -4.), (24., 0.), (18., 4.)],
        };
        let (x, y) = points.next().unwrap_or((0., 0.));
        let (u, v) = points.find(|&p| p != (x, y)).unwrap_or((x, y));
        let (dx, dy) = (u - x, v - y);
        let length = dx.hypot(dy);
        let unit = length.max(48.);
        let vertices = if length > 0. { shape } else { &[] };
        vertices
            .iter()
            .map(move |&(a, b)| (x + (dx * a - dy * b) / unit, y + (dy * a + dx * b) / unit))
    }
}

#[test]
fn sequence_marker_follows_first_nonempty_segment() {
    let points = [(5., 5.), (5., 5.), (5., 65.), (90., 65.)];
    assert!(
        RouteKind::Default
            .vertices(points.into_iter())
            .eq([(8., 17.), (1., 22.)])
    );
    let short = [(8., 1.), (0., 1.)];
    assert_eq!(
        RouteKind::Conditional.vertices(short.into_iter()).nth(2),
        Some((4., 1.))
    );
    for kind in [RouteKind::Regular, RouteKind::Message] {
        assert_eq!(kind.vertices(points.into_iter()).count(), 0);
    }
    assert_eq!(
        RouteKind::Default
            .vertices([(5., 5.); 2].into_iter())
            .count(),
        0
    );
}

#[test]
fn sequence_marker_leaves_the_middle_branch_clear() {
    for kind in [RouteKind::Conditional, RouteKind::Default] {
        let points = [(224., 212.), (409., 320.)];
        let mut vertices = kind.vertices(points.into_iter());
        assert!(vertices.all(|(x, y)| x > 224. && y > 215.));
    }
}
