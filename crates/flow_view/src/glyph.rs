use crate::node_symbol::NodeSymbol;
use alloc::{string::String, vec::Vec};
pub(crate) enum Glyph {
    Route(
        Vec<[f64; 2]>,
        crate::route_kind::RouteKind,
        [crate::mark::Mark; 2],
    ),
    Node(
        NodeSymbol,
        [f64; 2],
        [f64; 2],
        String,
        [crate::mark::Mark; 2],
    ),
}

impl Glyph {
    pub(super) fn mark(&self, mode: usize) -> &crate::mark::Mark {
        match self {
            Glyph::Route(_, _, numbers) | Glyph::Node(_, _, _, _, numbers) => &numbers[mode],
        }
    }
}
