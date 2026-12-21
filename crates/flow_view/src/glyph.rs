use alloc::{string::String, vec::Vec};
use flow_domain::NodeKind;
pub(crate) enum Glyph {
    Route(Vec<[f64; 2]>, bool, [crate::mark::Mark; 2]),
    Node(
        (NodeKind, bool),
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
