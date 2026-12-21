use super::Process;
use crate::{DiagramRejection, GatewayDirection as Direction};
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};

impl Process {
    /// 具体的な指定のあるゲートウェイだけを対象にし、宣言と異なるものを列挙する。
    fn direction_changes(&self) -> Vec<(usize, Direction)> {
        let mut counts = BTreeMap::new();
        for (index, node) in self.nodes().iter().enumerate() {
            if let Some(d) = node.direction()
                && d != Direction::Unspecified
            {
                counts.insert(node.id(), (index, d, 0, 0));
            }
        }
        if counts.is_empty() {
            return Vec::new();
        }
        for flow in self.flows().iter().filter(|f| !f.is_message()) {
            if let Some((_, _, _, outgoing)) = counts.get_mut(flow.source()) {
                *outgoing += 1;
            }
            if let Some((_, _, incoming, _)) = counts.get_mut(flow.target()) {
                *incoming += 1;
            }
        }
        counts
            .into_values()
            .filter_map(|(i, old, incoming, outgoing)| {
                let direction = Direction::from_counts(incoming, outgoing);
                (old != direction).then_some((i, direction))
            })
            .collect()
    }
    pub(super) fn check_directions(&self) -> Result<(), DiagramRejection> {
        if self.direction_changes().is_empty() {
            Ok(())
        } else {
            Err(DiagramRejection::InvalidOutgoing)
        }
    }
    pub(super) fn refresh_directions(&mut self) {
        for (i, direction) in self.direction_changes() {
            Arc::make_mut(&mut self.nodes)[i].set_direction(Some(direction));
        }
    }
}
