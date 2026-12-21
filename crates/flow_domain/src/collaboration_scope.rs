use crate::ElementId;
use alloc::{collections::BTreeMap, string::String, sync::Arc};

/// 単一平面の協調図で確認した宣言の所属。外部プールとメッセージは協調図に属する。
#[derive(Debug, PartialEq, Eq)]
pub struct CollaborationScope {
    id: ElementId,
    processes: BTreeMap<ElementId, Option<String>>,
    owners: BTreeMap<ElementId, Arc<ElementId>>,
}

impl CollaborationScope {
    pub fn new(
        id: ElementId,
        processes: BTreeMap<ElementId, Option<String>>,
        owners: BTreeMap<ElementId, Arc<ElementId>>,
    ) -> Self {
        Self {
            id,
            processes,
            owners,
        }
    }

    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn processes(&self) -> &BTreeMap<ElementId, Option<String>> {
        &self.processes
    }
    pub fn owners(&self) -> impl Iterator<Item = (&ElementId, &ElementId)> {
        self.owners.iter().map(|(id, owner)| (id, owner.as_ref()))
    }
    pub fn owner(&self, id: &ElementId) -> Option<&ElementId> {
        self.owners.get(id).map(Arc::as_ref)
    }
}
