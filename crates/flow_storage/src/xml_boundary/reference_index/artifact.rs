use super::{ElementId, ReferenceIndex, StartTag, attribute, check_request};
use crate::xml_boundary::XmlFailure;
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use flow_domain::Artifact;
use xml::common::TextPosition;

pub(super) enum Pending {
    Group(ElementId, Option<ElementId>),
    Annotation(ElementId, Option<String>, bool, Option<ElementId>),
    Association(ElementId, ElementId, ElementId, bool, Option<ElementId>),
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
                let id = key.clone();
                let name = text("name");
                let item = if kind == "globalTask" {
                    RootDefinition::GlobalTask { id, name }
                } else {
                    RootDefinition::GlobalUserTask { id, name }
                };
                self.calls.register_global(&item);
                roots.push(item);
            }
            (2, "dataStore") => roots.push(RootDefinition::Store {
                id: key.clone(),
                name: text("name"),
            }),
            (2, "signal") => roots.push(RootDefinition::Signal {
                id: key.clone(),
                name: text("name"),
            }),
            (2, "error") => roots.push(RootDefinition::Error {
                id: key.clone(),
                name: text("name"),
                code: text("errorCode"),
            }),
            (2, "escalation") => roots.push(RootDefinition::Escalation {
                id: key.clone(),
                name: text("name"),
                code: text("escalationCode"),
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
        let depth = tag.depth.checked_sub(self.sub.len())?;
        let parent = self.sub.last();
        match (depth, tag.name.local_name.as_str()) {
            (3, "group") => self.record_group(tag, key("id")?)?,
            (3, "textAnnotation") if matches!(attr("textFormat"), None | Some("text/plain")) => {
                self.artifacts.push(Pending::Annotation(
                    key("id")?,
                    None,
                    attr("textFormat").is_some(),
                    parent.cloned(),
                ));
                self.annotation = true;
            }
            (3, "association") if matches!(attr("associationDirection"), None | Some("None")) => {
                self.artifacts.push(Pending::Association(
                    key("id")?,
                    key("sourceRef")?,
                    key("targetRef")?,
                    attr("associationDirection").is_some(),
                    parent.cloned(),
                ));
            }
            (4, "text") => self.begin_annotation_text()?,
            _ => return None,
        }
        Some(())
    }

    fn record_group(&mut self, tag: &StartTag<'_>, id: ElementId) -> Option<()> {
        if !self.sub.is_empty() {
            return None;
        }
        let value = attribute(tag.attrs, "categoryValueRef")
            .map(ElementId::parse)
            .transpose()
            .ok()?;
        self.artifacts.push(Pending::Group(id, value));
        Some(())
    }

    fn begin_annotation_text(&mut self) -> Option<()> {
        if !self.annotation {
            return None;
        }
        let Pending::Annotation(_, slot @ None, ..) = self.artifacts.last_mut()? else {
            return None;
        };
        *slot = Some(String::new());
        self.annotation_text = true;
        Some(())
    }

    pub(super) fn append_annotation(&mut self, value: &str) {
        if let Some(Pending::Annotation(_, Some(text), ..)) = self.artifacts.last_mut() {
            if text.len() + value.len() <= crate::xml_boundary::VALUE {
                text.push_str(value);
            } else {
                self.model += 1;
            }
        }
    }

    fn available_annotations(&self) -> BTreeMap<ElementId, Option<ElementId>> {
        self.artifacts
            .iter()
            .filter_map(|a| {
                let Pending::Annotation(id, _, _, parent) = a else {
                    return None;
                };
                self.shapes.get(id)?.bounds.as_ref()?;
                Some((id.clone(), parent.clone()))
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

    fn association_sources(
        nodes: &[flow_domain::FlowNode],
    ) -> BTreeMap<&ElementId, Option<&ElementId>> {
        nodes
            .iter()
            .filter(|n| n.kind() != flow_domain::NodeKind::Pool)
            .map(|n| (n.id(), n.parent()))
            .collect()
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
        let sources = Self::association_sources(&self.nodes);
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
                Pending::Annotation(id, text, explicit_plain, parent) => {
                    if let Some(bounds) = self.shapes.get(&id).and_then(|s| s.bounds.clone()) {
                        result.push(Artifact::Annotation {
                            id,
                            bounds,
                            text,
                            explicit_plain,
                            parent,
                        });
                    } else {
                        self.model += 1;
                    }
                }
                Pending::Association(id, source, target, explicit_none, parent) => {
                    if sources.get(&source) != Some(&parent.as_ref())
                        || annotations.get(&target) != Some(&parent)
                    {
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
                        parent,
                        shape_refs,
                    });
                }
            }
        }
        for id in annotations.into_keys() {
            self.shapes.remove(&id);
        }
        self.model += result.iter().filter(|a| a.parent().is_some()).count();
        Ok(result)
    }
}
