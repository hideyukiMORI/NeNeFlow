use super::{ElementId, Process, Reject, routing::route};
use crate::{Artifact, Bounds, NodeKind};
use alloc::sync::Arc;

impl Process {
    pub fn annotation(&self, id: &ElementId) -> Option<&Artifact> {
        self.artifacts()
            .iter()
            .find(|a| a.id() == id && matches!(a, Artifact::Annotation { .. }))
    }

    pub fn annotation_line(&self, id: &ElementId) -> Option<&Artifact> {
        self.artifacts()
            .iter()
            .find(|a| a.id() == id && matches!(a, Artifact::Association { .. }))
    }

    pub fn can_annotate(&self) -> bool {
        self.check_data_edit().is_ok()
    }

    fn insert_artifact(&self, item: Artifact) -> Result<Self, Reject> {
        self.check_new_id(item.id()).map_err(Reject::DuplicateId)?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.artifacts).push(item);
        next.refresh_plane();
        Ok(next)
    }

    pub fn placed_annotation(
        &self,
        id: ElementId,
        text: &str,
        (x, y): (f64, f64),
    ) -> Result<Self, Reject> {
        self.check_data_edit()?;
        let bounds = Bounds::new(x, y, Artifact::NOTE_SIZE.0, Artifact::NOTE_SIZE.1)?;
        self.check_root_position(&bounds)?;
        if text.trim().is_empty() {
            return Err(Reject::InvalidTarget);
        }
        self.insert_artifact(Artifact::Annotation {
            parent: None,
            id,
            bounds,
            text: Some(text.into()),
            explicit_plain: false,
        })
    }

    pub fn edited_annotation(&self, id: &ElementId, body: &str) -> Result<Self, Reject> {
        self.check_data_edit()?;
        let mut next = self.clone();
        let Some(Artifact::Annotation { text, .. }) = Arc::make_mut(&mut next.artifacts)
            .iter_mut()
            .find(|a| a.id() == id)
        else {
            return Err(Reject::InvalidTarget);
        };
        if text.as_deref().unwrap_or("") != body {
            *text = Some(body.into());
        }
        Ok(next)
    }

    pub fn resized_annotation(
        &self,
        id: &ElementId,
        width: f64,
        height: f64,
    ) -> Result<Self, Reject> {
        let b = self
            .annotation(id)
            .and_then(Artifact::bounds)
            .ok_or(Reject::UnknownNode)?;
        if width < Artifact::NOTE_MIN.0 || height < Artifact::NOTE_MIN.1 {
            return Err(Reject::InvalidTarget);
        }
        self.reshape_annotation(
            id,
            Bounds::new(b.origin().x(), b.origin().y(), width, height)?,
        )
    }

    pub(super) fn reshape_annotation(&self, id: &ElementId, area: Bounds) -> Result<Self, Reject> {
        self.check_data_edit()?;
        self.check_root_position(&area)?;
        let mut next = self.clone();
        for a in Arc::make_mut(&mut next.artifacts) {
            if let Artifact::Annotation {
                id: key, bounds, ..
            } = a
                && id == key
            {
                *bounds = area.clone();
            }
            if let Artifact::Association {
                source,
                target,
                layout,
                ..
            } = a
                && target == id
            {
                let from = self.node(source)?.bounds().ok_or(Reject::MissingBounds)?;
                let points = layout.points();
                if points.len() == 2 {
                    *layout = route((from, false), (&area, false), &[])?;
                } else {
                    let mut updated = points.to_vec();
                    let last = updated.len() - 1;
                    updated[last] = super::routing::port((&area, false), &points[last - 1])?;
                    *layout = crate::EdgeLayout::new(updated)?;
                }
            }
        }
        Ok(next)
    }

    pub fn annotation_sources(
        &self,
        target: &ElementId,
    ) -> alloc::collections::BTreeSet<&ElementId> {
        if !self.can_annotate() || self.annotation(target).is_none() {
            return alloc::collections::BTreeSet::new();
        }
        let mut nodes: alloc::collections::BTreeSet<_> = self
            .nodes()
            .iter()
            .filter(|n| n.parent().is_none() && n.kind() != NodeKind::Pool && n.bounds().is_some())
            .map(crate::FlowNode::id)
            .collect();
        for item in self.artifacts() {
            if let Artifact::Association {
                source,
                target: note,
                ..
            } = item
                && note == target
            {
                nodes.remove(source);
            }
        }
        nodes
    }

    pub fn associated(
        &self,
        id: ElementId,
        source: &ElementId,
        target: &ElementId,
    ) -> Result<Self, Reject> {
        if !self.annotation_sources(target).contains(source) {
            return Err(Reject::InvalidTarget);
        }
        let a = self.node(source)?.bounds().ok_or(Reject::MissingBounds)?;
        let b = self
            .annotation(target)
            .and_then(Artifact::bounds)
            .ok_or(Reject::MissingBounds)?;
        let layout = route((a, false), (b, false), &[])?;
        self.insert_artifact(Artifact::Association {
            parent: None,
            id,
            source: source.clone(),
            target: target.clone(),
            layout,
            explicit_none: false,
            shape_refs: (false, false),
        })
    }

    pub(super) fn remove_annotation_part(&self, id: &ElementId) -> Result<Self, Reject> {
        self.check_data_edit()?;
        let mut next = self.clone();
        Arc::make_mut(&mut next.artifacts).retain(|a| {
            a.id() != id && !matches!(a,Artifact::Association{target,..} if target==id)
        });
        next.prune_documentation();
        next.refresh_plane();
        Ok(next)
    }
}
