use super::{Arc, ElementId, Process, Vec};
use crate::DiagramRejection as Reject;

impl Process {
    /// 先頭のプロセスが文書の共通定義を所有する。各図の工程・線・配置は独立。
    pub fn diagrams(&self) -> impl Iterator<Item = &Self> + Clone {
        core::iter::once(self).chain(self.pages.iter())
    }

    pub fn page_ids(&self) -> impl Iterator<Item = &ElementId> {
        self.local_ids()
            .chain(self.id())
            .chain(self.nodes().iter().map(crate::FlowNode::id))
            .chain(self.flows().iter().map(crate::SequenceFlow::id))
            .chain(self.lanes().iter().map(crate::Lane::id))
    }

    pub fn with_process_diagrams(mut self, pages: Vec<Self>) -> Result<Self, Reject> {
        let mut ids = alloc::collections::BTreeSet::new();
        for p in core::iter::once(&self).chain(&pages) {
            if p.id().is_none()
                || p.collaboration_scope().is_some()
                || p.participant().is_some()
                || p.pools().next().is_some()
                || p.subplane().is_some()
            {
                return Err(Reject::InvalidTarget);
            }
            if p.page_ids().any(|id| !ids.insert(id)) {
                return Err(Reject::DuplicateId(crate::DuplicateId));
            }
        }
        if pages
            .iter()
            .any(|p| !p.pages.is_empty() || !p.roots.is_empty() || p.definitions().id().is_some())
        {
            return Err(Reject::InvalidTarget);
        }
        self.pages = Arc::new(pages);
        Ok(self)
    }
}
