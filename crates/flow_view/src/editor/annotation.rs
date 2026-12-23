use super::{Drawing, Edit, Editor, ElementId, Tool};
use flow_domain::{AnnotationEdit as A, Artifact, Bounds};

impl Editor {
    pub(crate) fn note(&self) -> Option<&Artifact> {
        self.sheet.process.annotation(self.selected.as_ref()?)
    }
    pub(crate) fn note_line(&self) -> Option<&Artifact> {
        self.sheet.process.annotation_line(self.selected.as_ref()?)
    }
    pub(crate) fn note_bounds(&self) -> Option<&Bounds> {
        self.note()?.bounds()
    }
    pub(super) fn note_text(&self) -> Option<&str> {
        if let Artifact::Annotation { text, .. } = self.note()? {
            return Some(text.as_deref().unwrap_or(""));
        }
        None
    }
    pub(crate) fn note_input(&self, tool: Tool) -> bool {
        (tool == Tool::Canvas && self.tool == Tool::Annotation)
            || (tool == Tool::Name && self.note().is_some())
    }
    pub(super) fn place_note(&mut self, value: Option<&str>) {
        let Some(text) = value else { return };
        if text.trim().is_empty() {
            self.notice = self.text().io_required;
            return;
        }
        let (x, y) = self.placement_center();
        let (w, h) = Artifact::NOTE_SIZE;
        let edit = Edit::Annotation(A::Place {
            text,
            x: x - w / 2.,
            y: y - h / 2.,
        });
        if self.apply(Drawing::Edit(edit)) {
            self.selected = self
                .sheet
                .process
                .artifacts()
                .last()
                .map(|a| a.id().clone());
        }
    }
    pub(super) fn can_associate(&self) -> bool {
        self.available(Tool::Annotation)
            && self
                .note()
                .is_some_and(|n| !self.sheet.process.annotation_sources(n.id()).is_empty())
    }
    pub(crate) fn note_sources(&self) -> Option<alloc::collections::BTreeSet<&ElementId>> {
        Some(
            self.sheet
                .process
                .annotation_sources(self.note_target.as_ref()?),
        )
    }
    pub(super) fn associate(&mut self, source: Option<ElementId>) {
        let Some(target) = self.note_target.clone() else {
            return;
        };
        let Some(source) =
            source.filter(|id| self.sheet.process.annotation_sources(&target).contains(id))
        else {
            self.notice = self.text().note_pick;
            return;
        };
        if self.apply(Drawing::Edit(Edit::Annotation(A::Associate {
            source: &source,
            target: &target,
        }))) {
            self.selected = self
                .sheet
                .process
                .artifacts()
                .last()
                .map(|a| a.id().clone());
        }
    }
    pub(super) fn resize_note(&mut self, id: &ElementId, w: f64, h: f64) {
        if self.available(Tool::Annotation) {
            let (min_w, min_h) = Artifact::NOTE_MIN;
            self.apply(Drawing::Edit(Edit::Annotation(A::Resize {
                id,
                width: w.max(min_w),
                height: h.max(min_h),
            })));
        }
    }
    pub(super) fn nudge_note(&mut self, (dx, dy): (i32, i32)) {
        if let Some(b) = self.note_bounds()
            && let Some(id) = self.selected.clone()
        {
            self.resize_note(
                &id,
                b.width() + f64::from(dx * 8),
                b.height() + f64::from(dy * 8),
            );
        }
    }
    pub(super) fn note_at(&self, at: (i32, i32)) -> Option<ElementId> {
        if matches!(self.tool, Tool::Connect | Tool::Associate) {
            return None;
        }
        self.sheet
            .process
            .visible_artifacts()
            .filter(|a| matches!(a, Artifact::Annotation { .. }))
            .filter_map(|a| {
                let ((x, y), (r, b)) = self.view.area(a.bounds()?);
                ((x..=r).contains(&(at.0 as f32)) && (y..=b).contains(&(at.1 as f32)))
                    .then(|| a.id().clone())
            })
            .last()
    }
    pub(super) fn resize_handle(&self, at: (i32, i32)) -> bool {
        if self.tool != Tool::Select || !self.available(Tool::Annotation) {
            return false;
        }
        self.note_bounds().is_some_and(|area| {
            let (_, (r, b)) = self.view.area(area);
            (at.0 as f32 - r).abs() <= 12. && (at.1 as f32 - b).abs() <= 12.
        })
    }
}

#[cfg(test)]
mod tests;
