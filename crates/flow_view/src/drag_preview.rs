use crate::alignment::Alignment;
use flow_domain::{Bounds, EdgeLayout};

pub(crate) enum DragPreview {
    Shape(Bounds, Alignment),
    Route(EdgeLayout, (f64, f64), Alignment),
}
