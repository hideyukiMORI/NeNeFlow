use crate::{DuplicateId, ElementId, FlowNode, SequenceFlow};
use alloc::{collections::BTreeMap, string::String, sync::Arc, vec::Vec};

mod calls;
mod categories;
mod collaboration;
mod directions;
mod items;
mod notes;
use notes::Notes;
mod editing;
mod messages;
mod model;
mod pages;
mod plane;
mod references;
mod styles;
use references::Order;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pages: Arc<Vec<Process>>,
    definitions: Arc<crate::Definitions>,
    diagram_info: Option<Arc<crate::DiagramInfo>>,
    data: Arc<Vec<crate::DataItem>>,
    object_indices: Arc<BTreeMap<ElementId, usize>>,
    data_links: Arc<Vec<crate::DataLink>>,
    link_indices: Arc<BTreeMap<ElementId, Vec<usize>>>,
    properties: Arc<BTreeMap<ElementId, Vec<crate::DataProperty>>>,
    io: Arc<BTreeMap<ElementId, crate::IoSpecification>>,
    roots: Arc<Vec<crate::RootDefinition>>,
    preceding_roots: usize,
    category_keys: Arc<alloc::collections::BTreeMap<ElementId, (usize, usize)>>,
    artifacts: Arc<Vec<crate::Artifact>>,
    notes: Arc<Notes>,
    styles: Arc<Vec<crate::LabelStyle>>,
    declarations: alloc::collections::BTreeSet<crate::Declaration>,
    execution_flags: Arc<alloc::collections::BTreeMap<ElementId, crate::ExecutionFlag>>,
    collaboration_scope: Option<Arc<crate::CollaborationScope>>,
    participant: Option<Arc<crate::Participant>>,
    lane_parent: Option<Arc<crate::LaneParent>>,
    lane_set: Option<ElementId>,
    lane_set_name: Option<String>,
    name: Option<String>,
    id: Option<ElementId>,
    expression_language: Option<String>,
    flows: Arc<Vec<SequenceFlow>>,
    nodes: Arc<Vec<FlowNode>>,
    model_order: Option<Arc<Vec<ElementId>>>,
    plane_order: Option<Arc<Vec<ElementId>>>,
    subplane: Option<ElementId>,
    lanes: Arc<Vec<crate::Lane>>,
    lane_order: Arc<Vec<usize>>,
    members: Arc<Order>,
    incoming: Arc<Order>,
    outgoing: Arc<Order>,
    review_only: bool,
    model: usize,
    extensions: usize,
    diagram: usize,
}

impl Process {
    pub fn new(
        id: Option<ElementId>,
        expression_language: Option<String>,
        flows: Vec<SequenceFlow>,
    ) -> Self {
        Self {
            id,
            expression_language,
            pages: Arc::new(Vec::new()),
            definitions: Arc::new(crate::Definitions::new(None, None, None, None)),
            diagram_info: None,
            data: Arc::new(Vec::new()),
            object_indices: Arc::new(BTreeMap::new()),
            data_links: Arc::new(Vec::new()),
            link_indices: Arc::new(BTreeMap::new()),
            properties: Arc::new(BTreeMap::new()),
            io: Arc::new(BTreeMap::new()),
            roots: Arc::new(Vec::new()),
            preceding_roots: 0,
            category_keys: Arc::new(alloc::collections::BTreeMap::new()),
            artifacts: Arc::new(Vec::new()),
            notes: Arc::new(Notes::new()),
            name: None,
            styles: Arc::new(Vec::new()),
            declarations: alloc::collections::BTreeSet::new(),
            execution_flags: Arc::new(alloc::collections::BTreeMap::new()),
            collaboration_scope: None,
            participant: None,
            lane_parent: None,
            lane_set: None,
            lane_set_name: None,
            flows: Arc::new(flows),
            nodes: Arc::new(Vec::new()),
            model_order: None,
            plane_order: None,
            subplane: None,
            lanes: Arc::new(Vec::new()),
            lane_order: Arc::new(Vec::new()),
            members: Arc::new(Order::new()),
            incoming: Arc::new(Order::new()),
            outgoing: Arc::new(Order::new()),
            review_only: false,
            model: 0,
            extensions: 0,
            diagram: 0,
        }
    }

    /// 比較用の投影から元の文書を復元できるとは限らない。
    pub fn into_review_only(mut self) -> Self {
        self.mark_review_only();
        if !self.pages.is_empty() {
            for page in Arc::make_mut(&mut self.pages) {
                page.mark_review_only();
            }
        }
        self
    }

    fn mark_review_only(&mut self) {
        if !self.review_only {
            self.model += self.lanes.len() + usize::from(self.lane_parent.is_some()) * 2;
        }
        self.review_only = true;
    }

    pub fn is_review_only(&self) -> bool {
        self.review_only
    }

    pub fn with_unsupported(mut self, model: usize, extensions: usize, diagram: usize) -> Self {
        self.model = model;
        self.extensions = extensions;
        self.diagram = diagram;
        self
    }

    pub fn with_declarations(
        mut self,
        values: alloc::collections::BTreeSet<crate::Declaration>,
    ) -> Self {
        self.declarations = values;
        self
    }
    pub fn declares(&self, value: crate::Declaration) -> bool {
        self.declarations.contains(&value)
    }

    pub fn with_document_info(
        mut self,
        definitions: crate::Definitions,
        name: Option<String>,
    ) -> Self {
        self.definitions = Arc::new(definitions);
        self.name = name;
        self
    }
    pub fn with_diagram_info(mut self, info: Option<crate::DiagramInfo>) -> Self {
        self.diagram_info = info.filter(|i| !i.is_empty()).map(Arc::new);
        self
    }
    pub fn diagram_info(&self) -> Option<&crate::DiagramInfo> {
        self.diagram_info.as_deref()
    }
    pub fn definitions(&self) -> &crate::Definitions {
        &self.definitions
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn with_nodes(mut self, nodes: Vec<FlowNode>) -> Self {
        self.nodes = Arc::new(nodes);
        self.refresh_members();
        self.refresh_model();
        self.refresh_plane();
        self
    }

    /// 既存の図を保ったまま、文書内で未使用の ID を持つノードを追加する。
    pub fn with_added_node(&self, node: FlowNode) -> Result<Self, DuplicateId> {
        self.check_new_id(node.id())?;
        let mut next = self.clone();
        let nodes = Arc::make_mut(&mut next.nodes);
        let at = if let Some(parent) = node.parent() {
            nodes
                .iter()
                .rposition(|n| n.id() == parent || n.parent() == Some(parent))
                .map_or(nodes.len(), |i| i + 1)
        } else if node.kind() == crate::NodeKind::Pool {
            nodes.len()
        } else {
            nodes.partition_point(|n| n.kind() != crate::NodeKind::Pool)
        };
        nodes.insert(at, node);
        next.refresh_members();
        next.refresh_model();
        next.refresh_plane();
        Ok(next)
    }

    fn check_new_id(&self, id: &ElementId) -> Result<(), DuplicateId> {
        if self.document_ids().any(|key| key == id)
            || self.id() == Some(id)
            || self.lanes.iter().any(|lane| lane.id() == id)
            || self.nodes.iter().any(|existing| existing.id() == id)
            || self.flows.iter().any(|flow| flow.id() == id)
        {
            return Err(DuplicateId);
        }
        Ok(())
    }

    pub fn nodes(&self) -> &[FlowNode] {
        &self.nodes
    }

    pub fn has_drawing(&self) -> bool {
        !self.nodes.is_empty()
            || self.pages.iter().any(Self::has_drawing)
            || !self.lanes.is_empty()
            || !self.artifacts.is_empty()
            || self.data_shapes().next().is_some()
    }

    pub fn data(&self) -> &[crate::DataItem] {
        &self.data
    }

    pub fn data_links(&self) -> &[crate::DataLink] {
        &self.data_links
    }

    pub fn data_link(&self, id: &ElementId) -> Option<&crate::DataLink> {
        self.data_links.iter().find(|link| &link.id == id)
    }

    pub fn with_data_links(mut self, links: Vec<crate::DataLink>) -> Self {
        let mut index = BTreeMap::<ElementId, Vec<usize>>::new();
        for (i, link) in links.iter().enumerate() {
            index.entry(link.task.clone()).or_default().push(i);
        }
        self.link_indices = Arc::new(index);
        self.data_links = Arc::new(links);
        self.refresh_plane();
        self
    }

    pub fn with_properties(mut self, items: BTreeMap<ElementId, Vec<crate::DataProperty>>) -> Self {
        self.properties = Arc::new(items);
        self
    }

    pub fn task_properties(&self, task: &ElementId) -> &[crate::DataProperty] {
        self.properties.get(task).map_or(&[], Vec::as_slice)
    }

    pub fn task_links(&self, task: &ElementId) -> impl Iterator<Item = &crate::DataLink> {
        self.link_indices
            .get(task)
            .into_iter()
            .flatten()
            .map(|i| &self.data_links[*i])
    }

    pub fn has_task_data(&self, task: &ElementId) -> bool {
        self.properties.contains_key(task)
            || self.link_indices.contains_key(task)
            || self.io.contains_key(task)
    }

    pub fn with_task_io(mut self, specs: BTreeMap<ElementId, crate::IoSpecification>) -> Self {
        self.io = Arc::new(specs);
        self
    }

    pub fn task_io(&self, task: &ElementId) -> Option<&crate::IoSpecification> {
        self.io.get(task)
    }

    pub fn data_shapes(&self) -> impl DoubleEndedIterator<Item = &crate::DataItem> + Clone {
        self.data().iter().filter(|item| item.bounds().is_some())
    }

    pub fn references_collection(&self, target: &crate::DataTarget) -> bool {
        self.referenced_object(target)
            .is_some_and(crate::DataItem::is_collection)
    }

    /// 状態名を持つ参照で、別名よりも優先される定義名。
    pub fn data_definition_name(&self, item: &crate::DataItem) -> Option<&str> {
        item.state_name()?;
        let crate::DataItem::Reference { target, .. } = item else {
            return None;
        };
        let crate::DataItem::Object { name, .. } = self.referenced_object(target)? else {
            return None;
        };
        name.as_deref().filter(|s| !s.trim().is_empty())
    }

    pub fn referenced_object(&self, target: &crate::DataTarget) -> Option<&crate::DataItem> {
        match target {
            crate::DataTarget::Object(key) => self.data.get(*self.object_indices.get(key)?),
            crate::DataTarget::Store(_) => None,
        }
    }

    pub fn with_data(mut self, data: Vec<crate::DataItem>) -> Self {
        self.object_indices = Arc::new(
            data.iter()
                .enumerate()
                .filter_map(|(i, d)| match d {
                    crate::DataItem::Object { id, .. } => Some((id.clone(), i)),
                    crate::DataItem::Reference { .. } => None,
                })
                .collect(),
        );
        self.data = Arc::new(data);
        self.refresh_model();
        self.refresh_plane();
        self
    }

    pub fn with_execution_flags(
        mut self,
        flags: alloc::collections::BTreeMap<ElementId, crate::ExecutionFlag>,
    ) -> Self {
        self.execution_flags = Arc::new(flags);
        self
    }

    pub fn execution_flag(&self, id: &ElementId) -> crate::ExecutionFlag {
        self.execution_flags
            .get(id)
            .copied()
            .unwrap_or(crate::ExecutionFlag::NotEnabled)
    }

    pub fn with_collaboration_scope(mut self, scope: Option<crate::CollaborationScope>) -> Self {
        self.collaboration_scope = scope.map(Arc::new);
        self
    }

    pub fn collaboration_scope(&self) -> Option<&crate::CollaborationScope> {
        self.collaboration_scope.as_deref()
    }

    pub fn artifacts(&self) -> &[crate::Artifact] {
        &self.artifacts
    }

    pub fn with_artifacts(mut self, items: Vec<crate::Artifact>) -> Self {
        self.artifacts = Arc::new(items);
        self.refresh_plane();
        self
    }

    pub fn comparison_limits(&self) -> crate::ComparisonLimits {
        self.pages
            .iter()
            .fold(self.page_comparison_limits(), |acc, p| {
                acc.plus(p.page_comparison_limits())
            })
    }
    fn page_comparison_limits(&self) -> crate::ComparisonLimits {
        self.page_limits().excluding(
            self.artifacts.len()
                + self
                    .roots
                    .iter()
                    .filter(|r| crate::DefinitionValue::project(r).is_none())
                    .count()
                + self.category_keys.len(),
            self.artifacts.len(),
        )
    }

    pub fn limits(&self) -> crate::ComparisonLimits {
        self.pages
            .iter()
            .fold(self.page_limits(), |acc, p| acc.plus(p.page_limits()))
    }
    fn page_limits(&self) -> crate::ComparisonLimits {
        let opaque = self
            .flows
            .iter()
            .filter(|flow| matches!(flow.condition(), crate::Condition::Expression(_)))
            .count();
        crate::ComparisonLimits::new(self.model, self.extensions, self.diagram, opaque)
    }
    pub fn id(&self) -> Option<&ElementId> {
        self.id.as_ref()
    }
    pub fn expression_language(&self) -> Option<&str> {
        self.expression_language.as_deref()
    }
    pub fn flows(&self) -> &[SequenceFlow] {
        &self.flows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FlowSource, InvalidId, NodeKind};
    use alloc::vec;

    #[test]
    fn new_node_id_must_be_unique_across_the_process() -> Result<(), InvalidId> {
        let start = ElementId::parse("Start_1")?;
        let end = ElementId::parse("End_1")?;
        let flow = SequenceFlow::new(
            ElementId::parse("Flow_1")?,
            FlowSource::Node(start.clone()),
            end.clone(),
            None,
        );
        let original = Process::new(Some(ElementId::parse("Process_1")?), None, vec![flow])
            .with_nodes(vec![
                FlowNode::new(start, NodeKind::Start, None),
                FlowNode::new(end, NodeKind::End, None),
            ]);
        let before = original.clone();
        for id in ["Process_1", "Start_1", "End_1", "Flow_1"] {
            let node = FlowNode::new(
                ElementId::parse(id)?,
                NodeKind::Task,
                Some("申請する".into()),
            );
            assert_eq!(original.with_added_node(node), Err(DuplicateId));
        }
        assert_eq!(original, before);
        Ok(())
    }
}
