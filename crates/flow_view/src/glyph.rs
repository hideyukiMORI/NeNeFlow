use alloc::{string::String, vec::Vec};
use flow_domain::NodeKind;
pub(crate) enum Glyph {
    Route(Vec<[f64; 2]>, [String; 2]),
    Node(NodeKind, [f64; 2], [f64; 2], String, [String; 2]),
}
