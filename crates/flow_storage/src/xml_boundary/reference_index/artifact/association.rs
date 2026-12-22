use super::{Scope, XmlFailure};
use flow_domain::{Artifact, ElementId};

pub(in crate::xml_boundary::reference_index) struct Association {
    pub id: ElementId,
    pub source: ElementId,
    pub target: ElementId,
    pub explicit_none: bool,
    pub scope: Scope,
}
impl Association {
    pub fn resolve<'a>(
        &self,
        sources: &alloc::collections::BTreeMap<&ElementId, &'a flow_domain::FlowNode>,
        annotations: &alloc::collections::BTreeMap<ElementId, Scope>,
        multiple: bool,
    ) -> Option<&'a flow_domain::FlowNode> {
        if annotations.get(&self.target) != Some(&self.scope) {
            return None;
        }
        sources
            .get(&self.source)
            .copied()
            .filter(|n| self.scope.accepts(n, multiple))
    }
    pub fn attach(self, edge: super::super::Edge) -> Result<Artifact, XmlFailure> {
        let shape_refs = edge.shape_refs();
        Ok(Artifact::Association {
            id: self.id,
            source: self.source,
            target: self.target,
            layout: edge.layout()?,
            explicit_none: self.explicit_none,
            parent: self.scope.parent,
            shape_refs,
        })
    }
}
