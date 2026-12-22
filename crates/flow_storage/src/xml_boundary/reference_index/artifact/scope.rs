use alloc::sync::Arc;
use flow_domain::{ElementId, FlowNode};

#[derive(Clone, PartialEq, Eq)]
pub(in crate::xml_boundary::reference_index) struct Scope {
    pub process: Option<Arc<ElementId>>,
    pub parent: Option<ElementId>,
}
impl Scope {
    pub fn accepts(&self, node: &FlowNode, multiple: bool) -> bool {
        if multiple && node.process_scope() != self.process.as_deref() {
            return false;
        }
        self.parent.as_ref() == node.parent() || (self.parent.is_none() && node.kind().is_task())
    }
}
