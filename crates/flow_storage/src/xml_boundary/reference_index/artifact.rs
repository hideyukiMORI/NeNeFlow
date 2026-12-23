mod association;
mod scope;
use super::{ElementId, ReferenceIndex, StartTag, attribute, check_request};
use crate::xml_boundary::XmlFailure;
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use association::Association;
use flow_domain::Artifact;
use scope::Scope;
use xml::common::TextPosition;

pub(super) enum Pending {
    Group(ElementId, Option<ElementId>),
    Annotation(ElementId, Option<String>, bool, Scope),
    Association(Association),
}

fn item_definition(tag: &StartTag<'_>, key: &ElementId) -> Option<flow_domain::RootDefinition> {
    use flow_domain::ItemKind;
    if tag.attrs.iter().any(|a| {
        a.name.namespace.is_some()
            || !matches!(
                a.name.local_name.as_str(),
                "id" | "itemKind" | "isCollection"
            )
    }) {
        return None;
    }
    let kind = match attribute(tag.attrs, "itemKind") {
        None => None,
        Some("Information") => Some(ItemKind::Information),
        Some("Physical") => Some(ItemKind::Physical),
        Some(_) => return None,
    };
    let collection = attribute(tag.attrs, "isCollection")
        .map(str::parse)
        .transpose()
        .ok()?;
    Some(flow_domain::RootDefinition::Item {
        id: key.clone(),
        kind,
        collection,
    })
}

impl ReferenceIndex {
    pub(super) fn record_store(
        &mut self,
        tag: &StartTag<'_>,
        id: Option<&ElementId>,
    ) -> Option<()> {
        let roots = if self.seen {
            &mut self.after_roots
        } else {
            &mut self.before_roots
        };
        if tag.depth == 2 && tag.name.local_name == "dataStore" {
            let mut attributes = flow_domain::StoreAttributes::EMPTY
                .with_capacity(attribute(tag.attrs, "capacity"))?;
            attributes.subject = super::subject(tag)?;
            attributes.unlimited = attribute(tag.attrs, "isUnlimited")
                .map(str::parse)
                .transpose()
                .ok()?;
            roots.push(flow_domain::RootDefinition::Store {
                id: id?.clone(),
                name: attribute(tag.attrs, "name").map(String::from),
                attributes,
            });
            self.in_store = true;
        } else if self.in_store && tag.depth == 3 && tag.name.local_name == "dataState" {
            let flow_domain::RootDefinition::Store { attributes, .. } = roots.last_mut()? else {
                return None;
            };
            if attributes.state.is_some() {
                return None;
            }
            attributes.state = Some(super::data_links::read_state(tag)?);
        } else {
            return None;
        }
        self.model -= 1;
        Some(())
    }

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
            (2, "itemDefinition") => roots.push(item_definition(tag, key)?),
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
        let scope = || Scope {
            process: self.scopes.current(),
            parent: self.parent_id(),
        };
        match (depth, tag.name.local_name.as_str()) {
            (3, "group") => self.record_group(tag, key("id")?)?,
            (3, "textAnnotation") if matches!(attr("textFormat"), None | Some("text/plain")) => {
                self.artifacts.push(Pending::Annotation(
                    key("id")?,
                    None,
                    attr("textFormat").is_some(),
                    scope(),
                ));
                self.annotation = true;
            }
            (3, "association") if matches!(attr("associationDirection"), None | Some("None")) => {
                self.artifacts.push(Pending::Association(Association {
                    id: key("id")?,
                    source: key("sourceRef")?,
                    target: key("targetRef")?,
                    explicit_none: attr("associationDirection").is_some(),
                    scope: scope(),
                }));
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

    fn available_annotations(&self) -> BTreeMap<ElementId, Scope> {
        self.artifacts
            .iter()
            .filter_map(|a| {
                let Pending::Annotation(id, _, _, scope) = a else {
                    return None;
                };
                self.shapes.get(id)?.bounds.as_ref()?;
                Some((id.clone(), scope.clone()))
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
    ) -> BTreeMap<&ElementId, &flow_domain::FlowNode> {
        nodes
            .iter()
            .filter(|n| n.kind() != flow_domain::NodeKind::Pool)
            .map(|n| (n.id(), n))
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
                Pending::Annotation(id, text, explicit_plain, scope) => {
                    if let Some(bounds) = self.shapes.get(&id).and_then(|s| s.bounds.clone()) {
                        result.push(Artifact::Annotation {
                            id,
                            bounds,
                            text,
                            explicit_plain,
                            parent: scope.parent,
                        });
                    } else {
                        self.model += 1;
                    }
                }
                Pending::Association(link) => {
                    let Some(node) = link.resolve(&sources, &annotations, self.scopes.multiple())
                    else {
                        self.model += 1;
                        continue;
                    };
                    let Some(edge) = self.edges.remove(&link.id) else {
                        self.model += 1;
                        continue;
                    };
                    let matches = edge.matches(&link.source, &link.target, &self.shapes);
                    if node.parent() != link.scope.parent.as_ref() {
                        self.model += 1;
                        if !matches || !self.shapes.contains_key(&link.source) {
                            edge.layout()?;
                            self.diagram += 1;
                            continue;
                        }
                    } else if !matches {
                        self.diagram += 1;
                    }
                    result.push(link.attach(edge)?);
                }
            }
        }
        for id in annotations.into_keys() {
            self.shapes.remove(&id);
        }
        Ok(result)
    }
}
