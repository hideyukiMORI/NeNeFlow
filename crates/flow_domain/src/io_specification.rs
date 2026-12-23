mod editing;
use crate::{ElementId, IoParameter, IoSet};
use alloc::{collections::BTreeSet, vec::Vec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IoSpecification {
    id: Option<ElementId>,
    inputs: Vec<IoParameter>,
    outputs: Vec<IoParameter>,
    input_sets: Vec<IoSet>,
    output_sets: Vec<IoSet>,
}

fn subset(keys: &[ElementId], allowed: &BTreeSet<&ElementId>) -> bool {
    let mut seen = BTreeSet::new();
    keys.iter()
        .all(|key| allowed.contains(key) && seen.insert(key))
}

fn covered(items: &[IoParameter], sets: &[IoSet], opposite: &[IoSet]) -> bool {
    let opposite_ids = opposite.iter().filter_map(|s| s.id.as_ref()).collect();
    let mut referenced = BTreeSet::new();
    for set in sets {
        let mut local = BTreeSet::new();
        for key in &set.members {
            if !local.insert(key) {
                return false;
            }
            referenced.insert(key);
        }
        if !subset(&set.optional, &local)
            || !subset(&set.while_executing, &local)
            || !subset(&set.counterparts, &opposite_ids)
        {
            return false;
        }
    }
    !sets.is_empty()
        && referenced.len() == items.len()
        && items.iter().all(|item| referenced.remove(&item.id))
}

impl IoSpecification {
    pub(crate) fn with_parameter(
        spec: Option<&Self>,
        input: bool,
        index: Option<usize>,
        parameter: IoParameter,
    ) -> Option<Self> {
        let mut next = spec.cloned().unwrap_or_else(|| Self {
            id: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            input_sets: alloc::vec![IoSet::new(None, None)],
            output_sets: alloc::vec![IoSet::new(None, None)],
        });
        let (items, sets) = if input {
            (&mut next.inputs, &mut next.input_sets)
        } else {
            (&mut next.outputs, &mut next.output_sets)
        };
        let set = match index {
            Some(i) => sets.get_mut(i)?,
            None if sets.len() == 1 => sets.first_mut()?,
            None => return None,
        };
        set.members.push(parameter.id.clone());
        items.push(parameter);
        Self::new(
            next.id,
            (next.inputs, next.input_sets),
            (next.outputs, next.output_sets),
        )
    }

    pub fn new(
        id: Option<ElementId>,
        (inputs, input_sets): (Vec<IoParameter>, Vec<IoSet>),
        (outputs, output_sets): (Vec<IoParameter>, Vec<IoSet>),
    ) -> Option<Self> {
        if (inputs.is_empty() && outputs.is_empty())
            || !covered(&inputs, &input_sets, &output_sets)
            || !covered(&outputs, &output_sets, &input_sets)
        {
            return None;
        }
        let spec = Self {
            id,
            inputs,
            outputs,
            input_sets,
            output_sets,
        };
        let mut ids = BTreeSet::new();
        if !spec.ids().all(|key| ids.insert(key)) {
            return None;
        }
        Some(spec)
    }
    pub fn id(&self) -> Option<&ElementId> {
        self.id.as_ref()
    }
    pub(crate) fn parameter_mut(&mut self, id: &ElementId) -> Option<&mut IoParameter> {
        self.inputs
            .iter_mut()
            .chain(&mut self.outputs)
            .find(|p| &p.id == id)
    }
    pub fn inputs(&self) -> &[IoParameter] {
        &self.inputs
    }
    pub fn outputs(&self) -> &[IoParameter] {
        &self.outputs
    }
    pub fn input_sets(&self) -> &[IoSet] {
        &self.input_sets
    }
    pub fn output_sets(&self) -> &[IoSet] {
        &self.output_sets
    }
    pub fn sets(&self, input: bool) -> &[IoSet] {
        if input {
            self.input_sets()
        } else {
            self.output_sets()
        }
    }
    pub(crate) fn ids(&self) -> impl Iterator<Item = &ElementId> {
        self.id
            .iter()
            .chain(self.inputs.iter().chain(&self.outputs).flat_map(|p| {
                core::iter::once(&p.id).chain(p.state.as_ref().and_then(|s| s.id.as_ref()))
            }))
            .chain(
                self.input_sets
                    .iter()
                    .chain(&self.output_sets)
                    .filter_map(|s| s.id.as_ref()),
            )
    }

    pub(crate) fn permits_removal(&self) -> bool {
        let minimal = |sets: &[IoSet]| matches!(sets,[s] if s.id.is_none() && s.name.is_none() && s.counterparts.is_empty());
        self.inputs.len() + self.outputs.len() > 1
            || (self.id.is_none() && minimal(&self.input_sets) && minimal(&self.output_sets))
    }

    pub(crate) fn changed(
        &self,
        id: &ElementId,
        change: crate::ParameterChange<'_>,
    ) -> Result<Option<Self>, crate::DiagramRejection> {
        use crate::{DiagramRejection::InvalidTarget, ParameterChange};
        let mut next = self.clone();
        let (items, sets) = if next.inputs.iter().any(|item| &item.id == id) {
            (&mut next.inputs, &mut next.input_sets)
        } else {
            (&mut next.outputs, &mut next.output_sets)
        };
        let index = items
            .iter()
            .position(|item| &item.id == id)
            .ok_or(InvalidTarget)?;
        match change {
            ParameterChange::Name(name) => items[index].name = name.map(Into::into),
            ParameterChange::StateName(name) => {
                crate::DataState::rename(&mut items[index].state, name)
            }
            ParameterChange::Collection(value) => items[index].collection = value,
            ParameterChange::Remove => {
                items.remove(index);
                for set in sets {
                    set.detach(id);
                }
                if next.inputs.is_empty() && next.outputs.is_empty() {
                    return Ok(None);
                }
            }
        }
        Self::new(
            next.id,
            (next.inputs, next.input_sets),
            (next.outputs, next.output_sets),
        )
        .map(Some)
        .ok_or(InvalidTarget)
    }
}
