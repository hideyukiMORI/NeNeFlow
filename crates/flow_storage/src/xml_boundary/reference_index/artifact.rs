use super::{ElementId, ReferenceIndex, StartTag, attribute, check_request};
use crate::xml_boundary::XmlFailure;
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use flow_domain::Artifact;
use xml::common::TextPosition;

pub(super) enum Pending {
    Group(ElementId, Option<ElementId>),
    Annotation(ElementId, Option<String>, bool),
    Association(ElementId, ElementId, ElementId, bool),
}

impl ReferenceIndex {
    pub(super) fn record_root(&mut self, tag: &StartTag<'_>, id: Option<&ElementId>) -> Option<()> {
        use flow_domain::RootDefinition;
        let key = id?;
        let roots = if self.seen {
            &mut self.after_roots
        } else {
            &mut self.before_roots
        };
        let text = |k| attribute(tag.attrs, k).map(String::from);
        match (tag.depth, tag.name.local_name.as_str()) {
            (2, kind @ ("globalTask" | "globalUserTask")) => {
                let item = if kind == "globalTask" {
                    RootDefinition::GlobalTask {
                        id: key.clone(),
                        name: text("name"),
                    }
                } else {
                    RootDefinition::GlobalUserTask {
                        id: key.clone(),
                        name: text("name"),
                    }
                };
                self.calls.register_global(&item);
                roots.push(item);
            }
            (2, "dataStore") => roots.push(RootDefinition::Store {
                id: key.clone(),
                name: text("name"),
            }),
            (2, "message") => roots.push(RootDefinition::Message {
                id: key.clone(),
                name: text("name"),
            }),
            (2, "category") => {
                roots.push(RootDefinition::Category(flow_domain::Category {
                    id: key.clone(),
                    name: text("name"),
                    values: Vec::new(),
                }));
                self.in_category = true;
            }
            (3, "categoryValue") if self.in_category => {
                let RootDefinition::Category(category) = roots.last_mut()? else {
                    return None;
                };
                category.values.push((key.clone(), text("value")));
            }
            _ => return None,
        }
        self.model -= 1;
        Some(())
    }

    pub(super) fn record_artifact(&mut self, tag: &StartTag<'_>) -> Option<()> {
        self.process?;
        let attr = |name| attribute(tag.attrs, name);
        let key = |name| ElementId::parse(attr(name)?).ok();
        match (tag.depth, tag.name.local_name.as_str()) {
            (3, "group") => {
                let value = attr("categoryValueRef")
                    .map(ElementId::parse)
                    .transpose()
                    .ok()?;
                self.artifacts.push(Pending::Group(key("id")?, value));
            }
            (3, "textAnnotation") if matches!(attr("textFormat"), None | Some("text/plain")) => {
                self.artifacts.push(Pending::Annotation(
                    key("id")?,
                    None,
                    attr("textFormat").is_some(),
                ));
                self.annotation = true;
            }
            (3, "association") if matches!(attr("associationDirection"), None | Some("None")) => {
                self.artifacts.push(Pending::Association(
                    key("id")?,
                    key("sourceRef")?,
                    key("targetRef")?,
                    attr("associationDirection").is_some(),
                ));
            }
            (4, "text") if self.annotation => {
                let Pending::Annotation(_, slot @ None, _) = self.artifacts.last_mut()? else {
                    return None;
                };
                *slot = Some(String::new());
                self.annotation_text = true;
            }
            _ => return None,
        }
        Some(())
    }

    pub(super) fn append_annotation(&mut self, value: &str) {
        if let Some(Pending::Annotation(_, Some(text), _)) = self.artifacts.last_mut() {
            if text.len() + value.len() <= crate::xml_boundary::VALUE {
                text.push_str(value);
            } else {
                self.model += 1;
            }
        }
    }

    fn available_annotations(&self) -> BTreeSet<ElementId> {
        self.artifacts
            .iter()
            .filter_map(|a| {
                let Pending::Annotation(id, ..) = a else {
                    return None;
                };
                self.shapes.get(id)?.bounds.as_ref()?;
                Some(id.clone())
            })
            .collect()
    }

    fn group(
        shapes: &mut alloc::collections::BTreeMap<ElementId, super::Shape>,
        labels: &mut alloc::collections::BTreeMap<ElementId, flow_domain::Label>,
        id: ElementId,
        value: Option<ElementId>,
    ) -> Option<Artifact> {
        let bounds = shapes.remove(&id)?.bounds?;
        let label = labels.remove(&id);
        Some(Artifact::Group {
            id,
            bounds,
            value,
            label,
        })
    }

    pub(super) fn take_artifacts(
        &mut self,
        cancelled: &dyn Fn() -> bool,
        position: TextPosition,
    ) -> Result<Vec<Artifact>, XmlFailure> {
        if self.artifacts.is_empty() {
            return Ok(Vec::new());
        }
        let annotations = self.available_annotations();
        let sources: BTreeSet<_> = self
            .nodes
            .iter()
            .filter(|n| n.parent().is_none() && n.kind() != flow_domain::NodeKind::Pool)
            .map(|n| n.id())
            .collect();
        let mut result = Vec::new();
        for pending in core::mem::take(&mut self.artifacts) {
            check_request(cancelled, position)?;
            match pending {
                Pending::Group(id, value) => {
                    match Self::group(&mut self.shapes, &mut self.labels, id, value) {
                        Some(g) => result.push(g),
                        None => self.model += 1,
                    }
                }
                Pending::Annotation(id, text, explicit_plain) => {
                    if let Some(bounds) = self.shapes.get(&id).and_then(|s| s.bounds.clone()) {
                        result.push(Artifact::Annotation {
                            id,
                            bounds,
                            text,
                            explicit_plain,
                        });
                    } else {
                        self.model += 1;
                    }
                }
                Pending::Association(id, source, target, explicit_none) => {
                    if !sources.contains(&source) || !annotations.contains(&target) {
                        self.model += 1;
                        continue;
                    }
                    let Some(edge) = self.edges.remove(&id) else {
                        self.model += 1;
                        continue;
                    };
                    if !edge.matches(&source, &target, &self.shapes) {
                        self.diagram += 1;
                    }
                    let shape_refs = edge.shape_refs();
                    result.push(Artifact::Association {
                        id,
                        source,
                        target,
                        layout: edge.layout()?,
                        explicit_none,
                        shape_refs,
                    });
                }
            }
        }
        for id in annotations {
            self.shapes.remove(&id);
        }
        Ok(result)
    }
}
