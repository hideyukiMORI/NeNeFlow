use super::IoSpecification;
use crate::{ElementId, IoSet, IoSetChange as Change, IoSetTarget};
use alloc::vec::Vec;

fn set_reference(list: &mut Vec<ElementId>, id: &ElementId, enabled: bool) {
    if !enabled {
        list.retain(|i| i != id);
    } else if !list.contains(id) {
        list.push(id.clone());
    }
}

impl IoSpecification {
    pub fn can_remove_set(&self, input: bool, index: usize) -> bool {
        let sets = self.sets(input);
        let Some(set) = sets.get(index) else {
            return false;
        };
        if sets.len() == 1 || !set.counterparts.is_empty() {
            return false;
        }
        if let Some(id) = &set.id
            && self
                .sets(!input)
                .iter()
                .any(|s| s.counterparts.contains(id))
        {
            return false;
        }
        let others: alloc::collections::BTreeSet<_> = sets
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .flat_map(|(_, s)| &s.members)
            .collect();
        set.members.iter().all(|id| others.contains(id))
    }

    pub fn can_detach(&self, input: bool, index: usize, id: &ElementId) -> bool {
        let sets = self.sets(input);
        sets.get(index).is_some_and(|s| s.members.contains(id))
            && sets
                .iter()
                .enumerate()
                .any(|(i, s)| i != index && s.members.contains(id))
    }

    pub fn needs_set_id(&self, input: bool, change: Change<'_>) -> bool {
        match change {
            Change::Add(_) => true,
            Change::Counterpart(index, enabled) => {
                enabled && self.sets(!input).get(index).is_some_and(|s| s.id.is_none())
            }
            Change::Rename(_)
            | Change::Remove
            | Change::Parameter(_)
            | Change::Member(..)
            | Change::Optional(..)
            | Change::WhileExecuting(..) => false,
        }
    }

    pub(crate) fn edited_set(
        &self,
        target: IoSetTarget<'_>,
        change: Change<'_>,
        issued: Option<ElementId>,
    ) -> Option<Self> {
        let IoSetTarget { input, index, .. } = target;
        self.sets(input).get(index)?;
        if let Change::Parameter(name) = change {
            return Self::with_parameter(
                Some(self),
                input,
                Some(index),
                crate::IoParameter::new(issued?, name),
            );
        }
        if !self.valid_set_change(target, change, issued.is_some()) {
            return None;
        }
        let mut next = self.clone();
        let (sets, opposite) = if input {
            (&mut next.input_sets, &mut next.output_sets)
        } else {
            (&mut next.output_sets, &mut next.input_sets)
        };
        match change {
            Change::Add(name) => sets.push(IoSet::new(issued, name.map(Into::into))),
            Change::Rename(name) => sets[index].name = name.map(Into::into),
            Change::Remove => {
                if !self.can_remove_set(input, index) {
                    return None;
                }
                sets.remove(index);
            }
            Change::Member(id, enabled) => {
                if !enabled && !self.can_detach(input, index, id) {
                    return None;
                }
                let set = &mut sets[index];
                if enabled {
                    set_reference(&mut set.members, id, true);
                } else {
                    set.detach(id);
                }
            }
            Change::Optional(id, value) => set_reference(&mut sets[index].optional, id, value),
            Change::WhileExecuting(id, value) => {
                set_reference(&mut sets[index].while_executing, id, value)
            }
            Change::Counterpart(i, value) => {
                let other = opposite.get_mut(i)?;
                if other.id.is_none() {
                    other.id = issued;
                }
                set_reference(&mut sets[index].counterparts, other.id.as_ref()?, value);
            }
            Change::Parameter(_) => return None,
        }
        Self::new(
            next.id,
            (next.inputs, next.input_sets),
            (next.outputs, next.output_sets),
        )
    }

    fn valid_set_change(&self, target: IoSetTarget<'_>, change: Change<'_>, issued: bool) -> bool {
        let IoSetTarget { input, index, .. } = target;
        if let Change::Optional(id, _) | Change::WhileExecuting(id, _) = change
            && !self.sets(input)[index].members.contains(id)
        {
            return false;
        }
        self.needs_set_id(input, change) == issued
    }
}
