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
        Option<alloc::boxed::Box<[crate::mark::Mark; 2]>>,
    ),
}

impl Glyph {
    pub(super) fn start_mark(&self, mode: usize) -> Option<&crate::mark::Mark> {
        match self {
            Glyph::Route(..) => None,
            Glyph::Node(_, _, _, _, _, marks) => marks
                .as_ref()
                .map(|m| &m[mode])
                .filter(|m| !m.label().is_empty()),
        }
    }

    pub(super) fn mark(&self, mode: usize) -> &crate::mark::Mark {
        match self {
            Glyph::Route(_, _, numbers) | Glyph::Node(_, _, _, _, numbers, _) => &numbers[mode],
        }
    }
}
