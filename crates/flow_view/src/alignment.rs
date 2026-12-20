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

    pub(crate) fn shape(
        bounds: &Bounds,
        nodes: &[FlowNode],
        moving: &FlowNode,
        scale: f64,
    ) -> (Point, Self) {
        let origin = (bounds.origin().x(), bounds.origin().y());
        let mut dx = None;
        let mut dy = None;
        for ratios in [&[0.5][..], &[0., 1.][..]] {
            for n in nodes {
                if n.id() == moving.id() {
                    continue;
                }
                let Some(other) = n.bounds() else {
                    continue;
                };
                let cx = other.origin().x() + other.width() / 2.;
                let cy = other.origin().y() + other.height() / 2.;
                for &ratio in ratios {
                    let x = other.origin().x() + ratio * other.width();
                    let y = other.origin().y() + ratio * other.height();
                    nearest(
                        &mut dx,
                        x - (origin.0 + ratio * bounds.width()),
                        (x, cy),
                        RANGE / scale,
                    );
                    nearest(
                        &mut dy,
                        y - (origin.1 + ratio * bounds.height()),
                        (cx, y),
                        RANGE / scale,
                    );
                }
            }
        }
        Self::resolve(origin, dx, dy)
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
