use super::Process;
use crate::{ElementId, ModelItem, NodeKind};
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};

impl Process {
    pub fn model(&self) -> Vec<ModelItem<'_>> {
        self.ordered_model(self.model_order.as_deref().map_or(&[], Vec::as_slice))
    }

    fn ordered_model(&self, order: &[ElementId]) -> Vec<ModelItem<'_>> {
        let nodes = self
            .nodes()
            .iter()
            .filter(|n| n.kind() != NodeKind::Pool)
            .map(ModelItem::Node);
        let flows = self
            .flows()
            .iter()
            .filter(|f| !f.is_message())
            .map(ModelItem::Flow);
        let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for item in nodes
            .chain(flows)
            .chain(self.data().iter().map(ModelItem::Data))
        {
            groups.entry(item.parent()).or_default().push(item);
        }
        if !order.is_empty() {
            let ranks: BTreeMap<_, _> = order.iter().enumerate().map(|(i, id)| (id, i)).collect();
            // 新規要素は所属先の末尾へ。既存の要素を消した場合も残りの相対順を維持する。
            for items in groups.values_mut() {
                items
                    .sort_by_cached_key(|item| ranks.get(item.id()).copied().unwrap_or(usize::MAX));
            }
        }
        let mut result = Vec::new();
        let mut pending = groups.remove(&None).unwrap_or_default();
        pending.reverse();
        while let Some(item) = pending.pop() {
            result.push(item);
            if let Some(children) = groups.remove(&Some(item.id())) {
                pending.extend(children.into_iter().rev());
            }
        }
        result
    }

    pub fn with_model_order(mut self, order: Vec<ElementId>) -> Self {
        self.model_order = Some(Arc::new(order));
        self.refresh_model();
        self
    }
    pub(super) fn refresh_model(&mut self) {
        let Some(order) = self.model_order.take() else {
            return;
        };
        let usual = self.ordered_model(&[]);
        if usual.iter().map(ModelItem::id).eq(order.iter()) {
            return;
        }
        let mixed = self.ordered_model(&order);
        if !mixed
            .iter()
            .map(ModelItem::id)
            .eq(usual.iter().map(ModelItem::id))
        {
            self.model_order = Some(Arc::new(mixed.iter().map(|i| i.id().clone()).collect()));
        }
    }
}
