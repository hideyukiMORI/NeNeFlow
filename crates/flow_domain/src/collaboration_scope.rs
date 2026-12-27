use crate::ElementId;
use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

/// 単一平面の協調図で確認した宣言の所属。外部プールとメッセージは協調図に属する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollaborationScope {
    id: ElementId,
    processes: BTreeMap<ElementId, Option<String>>,
    declarations: Vec<(ElementId, bool)>,
    position: usize,
    owners: BTreeMap<ElementId, Arc<ElementId>>,
}

impl CollaborationScope {
    pub(crate) fn add_party(&mut self, pool: ElementId, process: ElementId) {
        self.processes.insert(process.clone(), None);
        self.declarations.push((process.clone(), true));
        self.owners.insert(pool, Arc::new(process));
    }

    pub(crate) fn add_message_flow(&mut self, flow: ElementId) {
        self.owners.insert(flow, Arc::new(self.id.clone()));
    }

    pub fn new(
        id: ElementId,
        entries: impl Iterator<Item = (ElementId, Option<String>, bool)>,
        owners: BTreeMap<ElementId, Arc<ElementId>>,
        position: usize,
    ) -> Self {
        let (processes, declarations) = entries
            .map(|(key, name, explicit)| ((key.clone(), name), (key, explicit)))
            .unzip();
        Self {
            id,
            processes,
            declarations,
            position,
            owners,
        }
    }

    pub fn id(&self) -> &ElementId {
        &self.id
    }
    /// 文書順のプロセス ID と isExecutable の明示の有無。
    pub fn declarations(&self) -> impl ExactSizeIterator<Item = (&ElementId, bool)> {
        self.declarations
            .iter()
            .map(|(id, explicit)| (id, *explicit))
    }
    /// 協調宣言より前に出現したプロセス数。
    pub fn position(&self) -> usize {
        self.position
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
