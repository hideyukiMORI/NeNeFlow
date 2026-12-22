use super::{ElementId, Process, Reject};
use alloc::collections::BTreeMap;

impl Process {
    pub(super) fn check_event_connections(
        &self,
        extra: Option<(&ElementId, &ElementId)>,
    ) -> Result<(), Reject> {
        self.check_event_subprocesses(extra)?;
        self.check_waits(extra)?;
        if self.nodes().iter().any(|node| node.kind().is_link()) {
            self.check_link_pairs()?;
            self.check_link_routes(extra)?;
        }
        Ok(())
    }

    fn check_link_pairs(&self) -> Result<(), Reject> {
        let mut groups = BTreeMap::new();
        for node in self.nodes().iter().filter(|node| node.kind().is_link()) {
            let name = node.link_name().ok_or(Reject::InvalidTarget)?;
            let group = groups
                .entry((node.process_scope(), node.parent(), name))
                .or_insert((false, 0));
            if node.kind().is_throwing() {
                group.0 = true;
            } else {
                group.1 += 1;
            }
        }
        if groups.values().any(|pair| *pair != (true, 1)) {
            return Err(Reject::InvalidTarget);
        }
        Ok(())
    }

    fn check_link_routes(&self, extra: Option<(&ElementId, &ElementId)>) -> Result<(), Reject> {
        let mut links: BTreeMap<_, _> = self
            .nodes()
            .iter()
            .filter(|n| n.kind().is_link())
            .map(|n| (n.id(), (n.kind(), false)))
            .collect();
        let edges = self
            .flows()
            .iter()
            .filter(|f| !f.is_message())
            .map(|f| (f.source(), f.target()));
        for (source, target) in edges.chain(extra) {
            if let Some((kind, connected)) = links.get_mut(source) {
                if !kind.can_start_flow() || *connected {
                    return Err(Reject::InvalidSource);
                }
                *connected = true;
            }
            if let Some((kind, connected)) = links.get_mut(target) {
                if !kind.can_end_flow() {
                    return Err(Reject::InvalidTarget);
                }
                *connected = true;
            }
        }
        if links.values().any(|(_, connected)| !*connected) {
            return Err(Reject::InvalidTarget);
        }
        Ok(())
    }
}

#[test]
fn link_event_pairs_stay_on_the_same_level() -> Result<(), crate::InvalidId> {
    use crate::{FlowNode, IntermediateEvent as E, NodeKind};
    let mut send = FlowNode::new(
        ElementId::parse("send")?,
        NodeKind::Intermediate(E::Throw),
        None,
    );
    let mut again = FlowNode::new(
        ElementId::parse("again")?,
        NodeKind::Intermediate(E::Throw),
        None,
    );
    let mut receive = FlowNode::new(
        ElementId::parse("receive")?,
        NodeKind::Intermediate(E::Catch),
        None,
    );
    let mut duplicate = FlowNode::new(
        ElementId::parse("duplicate")?,
        NodeKind::Intermediate(E::Catch),
        None,
    );
    for n in [&mut send, &mut again, &mut receive, &mut duplicate] {
        assert!(n.define_link(None, "go"));
    }
    let check = |nodes| {
        Process::new(None, None, alloc::vec![])
            .with_nodes(nodes)
            .check_link_pairs()
    };
    assert!(check(alloc::vec![send.clone(), receive.clone(), again]).is_ok());
    assert!(check(alloc::vec![send.clone(), receive.clone(), duplicate]).is_err());
    assert!(
        check(alloc::vec![
            send.clone(),
            receive
                .clone()
                .with_parent(Some(ElementId::parse("inner")?))
        ])
        .is_err()
    );
    receive.set_process_scope(Some(alloc::sync::Arc::new(ElementId::parse("elsewhere")?)));
    assert!(check(alloc::vec![send, receive]).is_err());
    Ok(())
}
