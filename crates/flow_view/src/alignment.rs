mod axis;
use axis::Axis;
use flow_domain::{Bounds, FlowNode, Waypoint};

const RANGE: f64 = 6.;
type Point = (f64, f64);
type Match = (f64, Point);

pub(crate) struct Alignment {
    pub(crate) vertical: Option<Point>,
    pub(crate) horizontal: Option<Point>,
}

fn nearest(best: &mut Option<Match>, delta: f64, anchor: Point, limit: f64) {
    if delta.abs() <= limit && best.is_none_or(|(old, _)| delta.abs() < old.abs()) {
        *best = Some((delta, anchor));
    }
}

impl Alignment {
    pub(crate) const NONE: Self = Self {
        vertical: None,
        horizontal: None,
    };

    pub(crate) fn shape<'a>(
        &self,
        bounds: &Bounds,
        nodes: impl Iterator<Item = &'a FlowNode>,
        scale: f64,
    ) -> (Point, Self) {
        let origin = (bounds.origin().x(), bounds.origin().y());
        let center = (
            origin.0 + bounds.width() / 2.,
            origin.1 + bounds.height() / 2.,
        );
        let mut dx = Axis::new(self.vertical.map(|p| p.0), scale);
        let mut dy = Axis::new(self.horizontal.map(|p| p.1), scale);
        for other in nodes.filter_map(FlowNode::bounds) {
            let cx = other.origin().x() + other.width() / 2.;
            let cy = other.origin().y() + other.height() / 2.;
            for ratio in [0.5, 0., 1.] {
                let x = other.origin().x() + ratio * other.width();
                let y = other.origin().y() + ratio * other.height();
                let edge = ratio != 0.5;
                dx.consider(
                    x - (origin.0 + ratio * bounds.width()),
                    (x, cy),
                    (x, cy - center.1, edge),
                );
                dy.consider(
                    y - (origin.1 + ratio * bounds.height()),
                    (cx, y),
                    (y, cx - center.0, edge),
                );
            }
        }
        Self::resolve(origin, dx.selected(), dy.selected())
    }

    pub(crate) fn bend(at: Point, a: &Waypoint, b: &Waypoint, scale: f64) -> (Point, Self) {
        let mut dx = None;
        let mut dy = None;
        for p in [a, b] {
            let anchor = (p.x(), p.y());
            nearest(&mut dx, p.x() - at.0, anchor, RANGE / scale);
            nearest(&mut dy, p.y() - at.1, anchor, RANGE / scale);
        }
        let (position, guides) = Self::resolve(at, dx, dy);
        if [a, b].iter().any(|p| position == (p.x(), p.y())) {
            return (at, Self::NONE);
        }
        (position, guides)
    }

    fn resolve(at: Point, dx: Option<Match>, dy: Option<Match>) -> (Point, Self) {
        let pos = (at.0 + dx.map_or(0., |m| m.0), at.1 + dy.map_or(0., |m| m.0));
        (
            pos,
            Self {
                vertical: dx.map(|m| m.1),
                horizontal: dy.map(|m| m.1),
            },
        )
    }
}
