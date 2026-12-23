//! 編集状態を保持しない、印刷用の読取投影。
mod page;
mod svg;

use crate::{Language, Sheet, Theme};
use alloc::{format, string::String};

type Output<T> = Result<T, &'static str>;
const LIMIT: usize = 8 * 1024 * 1024;

pub fn print_preview(sheet: &Sheet, theme: Theme, language: Language) -> Output<String> {
    let t = language.text();
    let p = &sheet.process;
    if p.is_review_only() || !p.has_drawing() {
        return Err(t.printing.unavailable);
    }
    if p.diagrams()
        .map(|p| {
            p.nodes().len()
                + p.lanes().len()
                + p.flows().len()
                + p.artifacts().len()
                + p.data_shapes().count()
                + p.data_links().len()
        })
        .sum::<usize>()
        > 10000
        || p.diagrams().count() > 120
    {
        return Err(t.printing.large);
    }
    let mut html = page::head(t);
    html.push_str(page::STYLE);
    html.push_str(&format!("<style>:root{{--paper:#{:06x};--panel:#{:06x};--ink:#{:06x};--muted:#{:06x};--accent:#{:06x};--rule:#{:06x}}}</style>",theme.paper(),theme.panel(),theme.ink(),theme.muted(),theme.control(),theme.focus()));
    html.push_str(&page::controls(t));
    html.push_str(&escape(sheet.title_for(t)));
    html.push_str("</span></header><main></main><svg id='source' width='0' height='0' aria-hidden='true'><defs><marker id='circle' viewBox='0 0 10 10' refX='5' refY='5' markerWidth='6' markerHeight='6'><circle cx='5' cy='5' r='4' fill='white' stroke='#25415b' stroke-width='1.5'/></marker><marker id='open' viewBox='0 0 10 10' refX='9' refY='5' markerWidth='7' markerHeight='7' orient='auto'><path d='M1 1L9 5L1 9' stroke='#25415b' fill='none' stroke-width='1.5'/></marker><marker id='tip' viewBox='0 0 10 10' refX='9' refY='5' markerWidth='7' markerHeight='7' orient='auto'><path d='M0 0L10 5L0 10Z' fill='#25415b'/></marker>");
    diagrams(&mut html, p, t)?;
    html.push_str("</defs></svg>");
    html.push_str(page::SCRIPT);
    if html.len() > LIMIT {
        return Err(t.printing.large);
    }
    Ok(html)
}

fn diagrams(
    html: &mut String,
    document: &flow_domain::Process,
    t: &'static crate::canvas_text::CanvasText,
) -> Output<()> {
    let multiple = document.diagrams().nth(1).is_some();
    let targets: alloc::collections::BTreeMap<_, _> = document
        .call_targets()
        .map(|(id, _, name)| (id, name.unwrap_or("")))
        .collect();
    for (index, p) in document.diagrams().enumerate() {
        if multiple {
            let key = p.id().ok_or(t.printing.missing)?;
            html.push_str(&format!(
                "<g id='drawing-{index}' data-process='{} [{}]'>",
                escape(p.name().unwrap_or("")),
                escape(key.as_str())
            ));
        } else {
            html.push_str("<g id='drawing'>");
        }
        for node in p.nodes() {
            if let Some(key) = node.called_element() {
                let to = targets.get(key).ok_or(t.printing.missing)?;
                html.push_str(&format!(
                    "<desc>{} [{}] → {} [{}]</desc>",
                    escape(node.name().unwrap_or("")),
                    escape(node.id().as_str()),
                    escape(to),
                    escape(key.as_str())
                ));
                if html.len() > LIMIT {
                    return Err(t.printing.large);
                }
            }
        }
        svg::draw(html, p, t).map_err(|error| match error {
            svg::Failure::Missing => t.printing.missing,
            svg::Failure::Large => t.printing.large,
        })?;
        html.push_str("</g>");
        if html.len() > LIMIT {
            return Err(t.printing.large);
        }
    }
    Ok(())
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use flow_domain::{DiagramRejection, ElementId, FlowNode, NodeKind, Process};

    #[test]
    fn process_calls_print_distinct_diagrams_and_escaped_destinations()
    -> Result<(), DiagramRejection> {
        let id = |s: &str| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let document = Process::new(Some(id("Main")?), None, alloc::vec![]).created_target(
            id("Detail")?,
            flow_domain::CallKind::Process,
            "機材 & <準備>",
        )?;
        let target = document
            .call_targets()
            .nth(1)
            .ok_or(DiagramRejection::UnknownNode)?;
        let p = document.placed_call(id("Call")?, (80., 80.), target)?;
        let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::InvalidTarget)?;
        assert_eq!(html.matches(" data-process='").count(), 2);
        assert!(html.contains("[Call] → 機材 &amp; &lt;準備&gt; [Detail]"));
        assert!(html.contains("id='drawing-1'"));
        Ok(())
    }

    #[test]
    fn data_state_labels_use_definition_and_explicit_center() -> Result<(), DiagramRejection> {
        use flow_domain::{Bounds, DataItem, DataState, DataTarget, Label};
        let id = |s: &str| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let object = DataItem::Object {
            subject: None,
            id: id("doc")?,
            name: Some("伝票 & 控".into()),
            collection: Some(true),
            state: Some(DataState {
                id: None,
                name: Some("定義側".into()),
            }),
        };
        let reference = |key: &str, x, status: &str| -> Result<DataItem, DiagramRejection> {
            Ok(DataItem::Reference {
                subject: None,
                id: id(key)?,
                name: Some("別名".into()),
                target: DataTarget::Object(id("doc")?),
                state: Some(DataState {
                    id: None,
                    name: Some(status.into()),
                }),
                label: Some(Label::positioned(Bounds::new(x, 75., 160., 45.)?)),
                bounds: Bounds::new(x + 60., 10., 40., 50.)?,
            })
        };
        let p = Process::new(None, None, alloc::vec![]).with_data(alloc::vec![
            reference("a", 10., "<提出>")?,
            object,
            reference("b", 210., "承認済")?,
            reference("c", 410., "")?,
        ]);
        let labels: alloc::vec::Vec<_> = p
            .data_shapes()
            .filter_map(|d| crate::projection::data_caption(&p, d))
            .collect();
        assert_eq!(labels, ["伝票 & 控 [<提出>]", "伝票 & 控 [承認済]", "別名"]);
        let sheet = Sheet::new(p, false, false);
        let html = print_preview(&sheet, Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert!(
            html.contains("x='90' y='97.5' data-w='160' data-h='45'>伝票 &amp; 控 [&lt;提出&gt;]")
        );
        assert!(html.contains("伝票 &amp; 控 [承認済]"));
        assert!(!html.contains("定義側"));
        Ok(())
    }

    #[test]
    fn data_state_labels_keep_unnamed_and_store_separate() -> Result<(), DiagramRejection> {
        use flow_domain::{Bounds, DataItem, DataState, DataTarget};
        let id = |s: &str| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let item = |key: &str,
                    x,
                    name: Option<&str>,
                    state: Option<&str>|
         -> Result<DataItem, DiagramRejection> {
            Ok(DataItem::Reference {
                subject: None,
                id: id(key)?,
                name: name.map(String::from),
                target: DataTarget::Store(None),
                state: Some(DataState {
                    id: Some(id(&format!("state_{key}"))?),
                    name: state.map(String::from),
                }),
                label: None,
                bounds: Bounds::new(x, 10., 50., 50.)?,
            })
        };
        let p = Process::new(None, None, alloc::vec![]).with_data(alloc::vec![
            item("a", 80., None, Some("照合中"))?,
            item("b", 280., Some("台帳"), Some("確定"))?,
            item("c", 480., None, None)?,
            item("d", 680., Some("在庫"), Some("  "))?,
        ]);
        let sheet = Sheet::new(p, false, false);
        let html = print_preview(&sheet, Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert!(html.contains(">[照合中]</text>") && html.contains(">台帳 [確定]</text>"));
        assert!(html.contains(">在庫</text>") && !html.contains("state_c"));
        Ok(())
    }

    #[test]
    fn annotation_prints_bracket_and_escaped_text_without_tasks() -> Result<(), DiagramRejection> {
        let item = flow_domain::Artifact::Annotation {
            parent: None,
            id: ElementId::parse("note").map_err(|_| DiagramRejection::UnknownNode)?,
            bounds: flow_domain::Bounds::new(5., 7., 120., 60.)?,
            text: Some("A&B<伝票>".into()),
            explicit_plain: false,
        };
        let p = Process::new(None, None, alloc::vec![]).with_artifacts(alloc::vec![item]);
        let sheet = Sheet::new(p, false, false);
        assert!(
            print_preview(&sheet, Theme::NAVY, Language::Ja)
                .is_ok_and(|s| s.contains("M15 7H5v60H15' stroke=")
                    && s.matches("A&amp;B&lt;伝票&gt;").count() == 1)
        );
        Ok(())
    }

    #[test]
    fn participant_prints_name_once_escaped() -> Result<(), DiagramRejection> {
        let id = |s: &str| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let owner = flow_domain::Participant {
            id: id("desk")?,
            horizontal: Some(true),
            collaboration: id("office")?,
            name: Some("R&D <受付>".into()),
            bounds: flow_domain::Bounds::new(0., 0., 460., 160.)?,
            before_process: true,
            label: None,
        };
        let node = FlowNode::placed(
            id("check")?,
            NodeKind::Task,
            Some("確認"),
            NodeKind::Task.initial_bounds(200., 80.)?,
        )?;
        let p = Process::new(None, None, alloc::vec![])
            .with_nodes(alloc::vec![node])
            .with_participant(Some(owner));
        let sheet = Sheet::new(p, false, false);
        assert!(
            print_preview(&sheet, Theme::NAVY, Language::Ja)
                .is_ok_and(|s| s.matches("R&amp;D &lt;受付&gt;").count() == 1)
        );
        Ok(())
    }

    #[test]
    fn typed_tasks_print_distinct_marks_and_reserve_space() -> Result<(), DiagramRejection> {
        let mut nodes = alloc::vec![];
        for (id, kind, x) in [
            ("user", NodeKind::UserTask, 0.),
            ("service", NodeKind::ServiceTask, 200.),
            ("manual", NodeKind::ManualTask, 600.),
            ("rule", NodeKind::BusinessRuleTask, 1200.),
            ("script", NodeKind::ScriptTask, 1400.),
            ("plain", NodeKind::Task, 400.),
            ("send", NodeKind::SendTask, 800.),
            ("receive", NodeKind::ReceiveTask, 1000.),
        ] {
            nodes.push(FlowNode::placed(
                ElementId::parse(id).map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                Some(id),
                kind.initial_bounds(x, 0.)?,
            )?);
        }
        let p = Process::new(None, None, alloc::vec![]).with_nodes(nodes);
        let sheet = Sheet::new(p, false, false);
        assert!(
            print_preview(&sheet, Theme::NAVY, Language::Ja).is_ok_and(|s| {
                s.matches("stroke-linejoin='round' d='M").count() == 5
                    && s.contains("d='M2 5 2 3 4 1 16 1")
                    && s.contains("data-w='113' data-h='76'>script</text>")
                    && s.contains("d='M1 2 19 2 19 18 1 18 1 2")
                    && s.contains("data-w='113' data-h='76'>rule</text>")
                    && s.contains("d='M1 7 5 7")
                    && s.contains("data-w='113' data-h='76'>manual</text>")
                    && s.contains("d='M6 5 7 2")
                    && s.contains("d='M8 0 12 0")
                    && s.contains("data-w='113' data-h='76'>user</text>")
                    && s.contains("data-w='113' data-h='76'>service</text>")
                    && s.contains("data-w='138' data-h='76'>plain</text>")
                    && s.contains("data-w='113' data-h='76'>send</text>")
                    && s.contains("data-w='113' data-h='76'>receive</text>")
                    && s.matches("M-9 -6L0 1L9 -6").count() == 2
                    && s.contains("height='12' fill='white'")
                    && s.contains("height='12' fill='#203e5a'")
            })
        );
        Ok(())
    }

    #[test]
    fn parallel_and_exclusive_print_different_marks() -> Result<(), DiagramRejection> {
        let id = |s: &str| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let gateway = |name: &str, kind, x| {
            FlowNode::placed(
                id(name)?,
                kind,
                Some(name),
                flow_domain::Bounds::new(x, 0., 70., 70.)?,
            )
        };
        let p = Process::new(Some(id("p")?), None, alloc::vec![]).with_nodes(alloc::vec![
            gateway("並列", NodeKind::Parallel, 0.)?,
            gateway("排他", NodeKind::Exclusive, 100.)?,
            gateway("包含", NodeKind::Inclusive, 200.)?,
            gateway("非表示", NodeKind::Exclusive, 300.)?.with_explicit_marker(Some(false)),
        ]);
        let sheet = Sheet::new(p, false, false);
        let html = print_preview(&sheet, Theme::NAVY, Language::Ja);
        assert!(
            html.is_ok_and(|doc| doc.contains("M20 35L50 35 M35 20L35 50")
                && doc.contains("M125 25L145 45 M125 45L145 25")
                && doc.contains("並列")
                && doc.contains("包含")
                && doc.contains("M335 0L370 35L335 70L300 35Z'")
                && !doc.contains("M325 25L345 45")
                && doc.contains("<circle cx='235' cy='35' r='16.8' fill='none'")
                && doc.contains("排他"))
        );
        Ok(())
    }

    #[test]
    fn preview_escapes_xml_and_ignores_editor_state() -> Result<(), DiagramRejection> {
        let key = |text: &str| ElementId::parse(text).map_err(|_| DiagramRejection::UnknownNode);
        let text = "長い日本語名称</text><script>alert(1)</script> & \"確認\"";
        let b = NodeKind::Task.initial_bounds(-30., -50.)?;
        let task = FlowNode::placed(key("t")?, NodeKind::Task, Some(text), b)?;
        let p = Process::new(Some(key("p")?), None, alloc::vec![])
            .with_nodes(alloc::vec![task])
            .add_lane(key("l")?, "申請者 < 責任者")?;
        let sheet = Sheet::new(p.clone(), true, true).with_file(
            Some(text.into()),
            true,
            crate::FileStatus::Idle,
        );
        let html = print_preview(&sheet, Theme::NAVY, Language::Ja);
        assert!(html.is_ok_and(|doc| doc.matches("<script>").count() == 1
            && !doc.contains(text)
            && doc.contains("申請者 &lt; 責任者")
            && doc.contains("長い日本語名称&lt;/text&gt;")
            && doc.contains("x='-30' y='-50'")
            && doc.contains("default-src 'none'")));
        assert!(sheet.undo && sheet.redo && sheet.dirty && sheet.process == p);
        assert!(
            print_preview(
                &Sheet::new(p.into_review_only(), false, false),
                Theme::NAVY,
                Language::Ja
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn preview_localizes_controls_and_default_flow_without_translating_user_text()
    -> Result<(), DiagramRejection> {
        let id = |s: &str| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let gateway = id("g")?;
        let end = id("e")?;
        let flow = id("f")?;
        let shape = |key, kind: NodeKind, x, name| {
            FlowNode::placed(key, kind, name, kind.initial_bounds(x, 0.)?)
        };
        let p = Process::new(None, None, alloc::vec![])
            .with_nodes(alloc::vec![
                shape(
                    gateway.clone(),
                    NodeKind::Exclusive,
                    0.,
                    Some("承認 <確認>")
                )?,
                shape(end.clone(), NodeKind::End, 240., None)?,
            ])
            .with_connection(flow.clone(), &gateway, &end)?
            .with_default_flow(&gateway, Some(&flow))?;
        let sheet = Sheet::new(p.clone(), true, true);
        for language in Language::ALL {
            let t = language.text();
            let html = print_preview(&sheet, Theme::NAVY, language)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert!(html.contains(&format!("<html lang=\"{}\">", t.tag)));
            assert!(html.contains(&format!(
                "<title>{} ｜ NeNe Flow",
                escape(t.printing.preview)
            )));
            assert!(html.contains(&format!("data-each=\"{}\"", escape(t.printing.each))));
            assert!(html.contains(&format!(">{}</text>", escape(t.default_label))));
            assert!(html.contains(&format!("id=\"title\">{}</span>", escape(t.blank))));
            assert!(html.contains("承認 &lt;確認&gt;"));
            assert!(html.ends_with(page::SCRIPT));
        }
        assert_eq!(sheet.process, p);
        Ok(())
    }

    #[test]
    fn timer_event_print_shows_clock_and_ring_count() -> Result<(), DiagramRejection> {
        for (kind, count) in [
            (NodeKind::TimerStart, 1),
            (
                NodeKind::Intermediate(flow_domain::IntermediateEvent::TimerCatch),
                2,
            ),
        ] {
            let n = FlowNode::placed(
                ElementId::parse("timer").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), count);
            assert!(html.contains("<circle r='11'/>"));
            assert!(html.contains("M0 0L-4 -4M0 0L6 -4"));
        }
        Ok(())
    }
    #[test]
    fn boundary_insets_print_uses_each_edge_once() -> Result<(), DiagramRejection> {
        use flow_domain::{Attachment, BoundaryEvent, Bounds};
        let key = |id| ElementId::parse(id).map_err(|_| DiagramRejection::UnknownNode);
        let task = FlowNode::new(key("Host")?, NodeKind::Task, Some("手配".into()))
            .with_bounds(Bounds::new(10., 20., 160., 80.)?);
        let mut nodes = alloc::vec![task];
        for (id, cx, cy, r) in [
            ("left", 10., 60., 16.),
            ("top", 50., 20., 16.),
            ("bottom", 70., 100., 16.),
            ("other", 125., 100., 12.),
            ("right", 170., 60., 16.),
        ] {
            let node = FlowNode::new(key(id)?, NodeKind::Boundary(BoundaryEvent::Signal), None)
                .with_attachment(Some(Attachment {
                    activity: key("Host")?,
                    cancel: None,
                    parallel: None,
                }))
                .with_bounds(Bounds::new(cx - r, cy - r, r * 2., r * 2.)?);
            nodes.push(node);
        }
        let p = Process::new(None, None, alloc::vec![]).with_nodes(nodes);
        let insets = crate::projection::TaskInsets::new(&p).for_node(&p.nodes()[0]);
        assert_eq!(insets, [0.1, 0.2, 0.1, 0.2]);
        let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert!(html.contains("x='90' y='60' data-w='126' data-h='46'>手配</text>"));
        Ok(())
    }

    #[test]
    fn boundary_event_dashed_and_solid_rings() -> Result<(), DiagramRejection> {
        use flow_domain::{Attachment, BoundaryEvent};
        let key = |id| ElementId::parse(id).map_err(|_| DiagramRejection::UnknownNode);
        let kind = NodeKind::Boundary(BoundaryEvent::Escalation);
        let n = FlowNode::placed(key("alert")?, kind, None, kind.initial_bounds(0., 0.)?)?;
        for cancel in [true, false] {
            let attached = n.clone().with_attachment(Some(Attachment {
                activity: key("host")?,
                cancel: Some(cancel),
                parallel: None,
            }));
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![attached]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), 2);
            assert_eq!(
                html.matches("stroke-dasharray='5 3'").count(),
                if cancel { 0 } else { 2 }
            );
            assert!(html.contains("points='0,-9 8,8 0,3 -8,8 0,-9 "));
        }
        Ok(())
    }

    #[test]
    fn event_gateway_print() -> Result<(), DiagramRejection> {
        let kind = NodeKind::EventBased;
        let n = FlowNode::placed(
            ElementId::parse("stop").map_err(|_| DiagramRejection::UnknownNode)?,
            kind,
            None,
            kind.initial_bounds(0., 0.)?,
        )?;
        let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
        let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert!(html.contains("<circle r='15'/><circle r='12'/>"));
        assert!(html.contains("<polygon points='0,-9 9,-3 5,7 -5,7 -9,-3 0,-9 "));
        Ok(())
    }

    #[test]
    fn error_event_marker_fill_and_rings() -> Result<(), DiagramRejection> {
        use flow_domain::BoundaryEvent;
        for (kind, rings, fill) in [
            (NodeKind::ErrorEnd, 1, "#203e5a"),
            (NodeKind::Boundary(BoundaryEvent::Error), 2, "none"),
        ] {
            let n = FlowNode::placed(
                ElementId::parse("notice").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), rings);
            assert!(html.contains(&alloc::format!(
                "fill='{fill}' stroke-width='1.3' points='-10,7 -3,-9 2,1 10,-7 3,9 -2,-1 -10,7 "
            )));
        }
        Ok(())
    }

    #[test]
    fn link_event_marker_fill_and_rings() -> Result<(), DiagramRejection> {
        use flow_domain::IntermediateEvent as E;
        for (kind, rings, fill) in [
            (NodeKind::Intermediate(E::LinkThrow), 2, "#203e5a"),
            (NodeKind::Intermediate(E::LinkCatch), 2, "none"),
        ] {
            let n = FlowNode::placed(
                ElementId::parse("notice").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), rings);
            assert!(html.contains(&alloc::format!("fill='{fill}' stroke-width='1.3' points='-10,-4 2,-4 2,-8 11,0 2,8 2,4 -10,4 -10,-4 ")));
        }
        Ok(())
    }

    #[test]
    fn conditional_event_marker_has_ruled_sheet() -> Result<(), DiagramRejection> {
        use flow_domain::{BoundaryEvent, IntermediateEvent};
        for (kind, rings) in [
            (NodeKind::ConditionalStart, 1),
            (
                NodeKind::Intermediate(IntermediateEvent::ConditionalCatch),
                2,
            ),
            (NodeKind::Boundary(BoundaryEvent::Conditional), 2),
        ] {
            let n = FlowNode::placed(
                ElementId::parse("notice").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), rings);
            assert!(html.contains("M-7 -9L7 -9M7 -9L7 9"));
            assert!(html.contains("M-4 -6L4 -6M-4 -2L4 -2M-4 2L4 2M-4 6L4 6"));
        }
        Ok(())
    }

    #[test]
    fn signal_event_marker_fill_and_rings() -> Result<(), DiagramRejection> {
        use flow_domain::{BoundaryEvent, IntermediateEvent};
        for (kind, rings, fill) in [
            (NodeKind::SignalStart, 1, "none"),
            (NodeKind::SignalEnd, 1, "#203e5a"),
            (
                NodeKind::Intermediate(IntermediateEvent::SignalCatch),
                2,
                "none",
            ),
            (
                NodeKind::Intermediate(IntermediateEvent::SignalThrow),
                2,
                "#203e5a",
            ),
            (NodeKind::Boundary(BoundaryEvent::Signal), 2, "none"),
        ] {
            let n = FlowNode::placed(
                ElementId::parse("notice").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), rings);
            assert!(html.contains(&alloc::format!(
                "fill='{fill}' stroke-width='1.3' points='0,-10 9,7 -9,7 0,-10 "
            )));
        }
        Ok(())
    }

    #[test]
    fn escalation_throw_uses_filled_marker_and_correct_rings() -> Result<(), DiagramRejection> {
        use flow_domain::{BoundaryEvent, IntermediateEvent};
        for (kind, rings, fill) in [
            (NodeKind::EscalationEnd, 1, "#203e5a"),
            (
                NodeKind::Intermediate(IntermediateEvent::EscalationThrow),
                2,
                "#203e5a",
            ),
            (NodeKind::Boundary(BoundaryEvent::Escalation), 2, "none"),
        ] {
            let n = FlowNode::placed(
                ElementId::parse("alert").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), rings);
            assert!(html.contains(&alloc::format!(
                "fill='{fill}' stroke-width='1.3' points='0,-9 8,8 0,3 -8,8 0,-9 "
            )));
        }
        Ok(())
    }

    #[test]
    fn terminate_end_print_has_solid_disk() -> Result<(), DiagramRejection> {
        let kind = NodeKind::TerminateEnd;
        let n = FlowNode::placed(
            ElementId::parse("stop").map_err(|_| DiagramRejection::UnknownNode)?,
            kind,
            None,
            kind.initial_bounds(0., 0.)?,
        )?;
        let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
        let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert_eq!(html.matches("<ellipse ").count(), 1);
        assert!(html.contains("ry='18' stroke-width='4'"));
        assert!(html.contains("fill='#203e5a' stroke='none'"));
        assert!(!html.contains("M-9 -6L0 1L9 -6"));
        Ok(())
    }

    #[test]
    fn message_event_print_has_single_ring_and_correct_weight() -> Result<(), DiagramRejection> {
        for (kind, weight, flap) in [
            (NodeKind::MessageStart, 2, "#203e5a"),
            (NodeKind::MessageEnd, 4, "white"),
        ] {
            let n = FlowNode::placed(
                ElementId::parse("e").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), 1);
            assert!(html.contains(&alloc::format!("ry='18' stroke-width='{weight}'")));
            assert!(html.contains(&alloc::format!(
                "M-9 -6L0 1L9 -6' fill='none' stroke='{flap}'"
            )));
        }
        Ok(())
    }

    #[test]
    fn intermediate_print_has_double_ring_and_message_direction() -> Result<(), DiagramRejection> {
        use flow_domain::IntermediateEvent as E;
        for (event, mark) in [
            (E::MessageCatch, "stroke='#203e5a'"),
            (E::MessageThrow, "stroke='white'"),
            (E::Throw, ""),
        ] {
            let kind = NodeKind::Intermediate(event);
            let n = FlowNode::placed(
                ElementId::parse("e").map_err(|_| DiagramRejection::UnknownNode)?,
                kind,
                None,
                kind.initial_bounds(0., 0.)?,
            )?;
            let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![n]);
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.matches("<ellipse ").count(), 2);
            assert_eq!(html.contains("M-9 -6L0 1L9 -6"), event != E::Throw);
            assert!(html.contains(mark));
        }
        Ok(())
    }

    #[test]
    fn label_bounds_preview_uses_the_external_center() -> Result<(), DiagramRejection> {
        let id = |s| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let start = FlowNode::placed(
            id("s")?,
            NodeKind::Start,
            Some("受注"),
            NodeKind::Start.initial_bounds(0., 0.)?,
        )?
        .with_label_bounds(Some(flow_domain::Bounds::new(4., 230., 76., 24.)?));
        let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![start]);
        let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert!(html.contains("x='42' y='242' data-w='76' data-h='24'>受注</text>"));
        assert_eq!(html.matches("受注").count(), 1);
        Ok(())
    }

    #[test]
    fn loop_markers_print_apart_from_caption_and_plus() -> Result<(), DiagramRejection> {
        use flow_domain::{ActivityLoop, LoopKind};
        let mut nodes = alloc::vec![];
        for (id, x, k, kind) in [
            (
                "multi",
                0.,
                NodeKind::SubProcess,
                LoopKind::MultiInstance { sequential: None },
            ),
            (
                "single",
                600.,
                NodeKind::Task,
                LoopKind::MultiInstance {
                    sequential: Some(true),
                },
            ),
            (
                "repeat",
                800.,
                NodeKind::Task,
                LoopKind::Standard { test_before: None },
            ),
        ] {
            let key = ElementId::parse(id).map_err(|_| DiagramRejection::UnknownNode)?;
            let mut node = FlowNode::placed(key, k, Some(id), k.initial_bounds(x, 0.)?)?;
            assert!(node.define_loop(ActivityLoop { id: None, kind }));
            nodes.push(node);
        }
        let key = nodes[0].id().clone();
        let p = Process::new(None, None, alloc::vec![])
            .with_nodes(nodes)
            .toggled(&key)?;
        let sheet = Sheet::new(p, false, false);
        let html = print_preview(&sheet, Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert_eq!(html.matches("class='loop'").count(), 3);
        assert!(html.contains("M-4 0H4M0 -4V4"));
        assert!(html.contains("M-4 -6L-4 6"));
        assert!(html.contains("M-6 -4L6 -4"));
        assert!(html.contains("M-5 3L-1 3"));
        assert!(html.contains("data-h='54'>repeat</text>"));
        Ok(())
    }

    #[test]
    fn event_subprocess_uses_only_one_direct_start() -> Result<(), DiagramRejection> {
        let id = |s| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let parent = id("sub")?;
        let sub = FlowNode::placed(
            parent.clone(),
            NodeKind::SubProcess,
            Some("通知"),
            NodeKind::SubProcess.initial_bounds(0., 0.)?,
        )?
        .with_collapsed(true);
        let event = sub
            .clone()
            .with_subprocess_trigger(flow_domain::SubprocessTrigger::Event);
        let start = |key, kind| -> Result<_, DiagramRejection> {
            Ok(FlowNode::new(id(key)?, kind, None).with_parent(Some(parent.clone())))
        };
        let child = start("mail", NodeKind::MessageStart)?.with_start_interrupting(Some(false));
        let basic = start("other", NodeKind::Start)?;
        for (owner, children, dotted, marker) in [
            (event.clone(), alloc::vec![child.clone()], true, true),
            (
                event.clone(),
                alloc::vec![child.clone(), basic.clone()],
                true,
                false,
            ),
            (event.clone(), alloc::vec![basic], true, false),
            (event, alloc::vec![], true, false),
            (sub, alloc::vec![child], false, false),
        ] {
            let mut nodes = alloc::vec![owner.clone()];
            nodes.extend(children);
            let p = Process::new(None, None, alloc::vec![]).with_nodes(nodes);
            let starts = crate::projection::EventStarts::new(&p);
            let symbol = crate::node_symbol::NodeSymbol::project(
                &owner,
                crate::projection::start_marker(&starts, &owner),
            );
            assert_eq!(symbol.event_subprocess, dotted);
            assert_eq!(
                symbol.start,
                marker.then_some((NodeKind::MessageStart, true))
            );
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(html.contains("stroke-dasharray='1.6 4'"), dotted);
            assert_eq!(html.contains("<ellipse "), marker);
            assert_eq!(html.contains("stroke-dasharray='5 3'"), marker);
            assert!(html.contains("M-4 0H4M0 -4V4"));
        }
        Ok(())
    }

    #[test]
    fn subprocess_preview_shows_only_visible_steps() -> Result<(), DiagramRejection> {
        let id = |s| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let parent = id("sub")?;
        let sub = FlowNode::placed(
            parent.clone(),
            NodeKind::SubProcess,
            Some("出荷"),
            NodeKind::SubProcess.initial_bounds(0., 0.)?,
        )?;
        let child = FlowNode::placed(
            id("child")?,
            NodeKind::Task,
            Some("検品"),
            NodeKind::Task.initial_bounds(80., 72.)?,
        )?
        .with_parent(Some(parent.clone()));
        let p = Process::new(None, None, alloc::vec![]).with_nodes(alloc::vec![sub, child]);
        let render = |doc| {
            print_preview(&Sheet::new(doc, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)
        };
        let folded = render(p.toggled(&parent)?)?;
        assert!(render(p)?.contains("検品"));
        assert!(
            folded.contains("出荷")
                && folded.contains("M-4 0H4M0 -4V4")
                && !folded.contains("検品")
        );
        Ok(())
    }

    #[test]
    fn sequence_marker_distinguishes_conditions_and_default() -> Result<(), DiagramRejection> {
        use crate::route_kind::RouteKind;
        let id = |s| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let expression = || Some(flow_domain::Expression::new("ok".into(), None));
        for kind in [NodeKind::Exclusive, NodeKind::Inclusive] {
            let task = id("Task")?;
            let gate = id("Gate")?;
            let a = id("A")?;
            let b = id("B")?;
            let mut nodes = alloc::vec::Vec::new();
            for (key, k, x, y) in [
                (&task, NodeKind::Task, 0., 0.),
                (&gate, kind, 300., 6.),
                (&a, NodeKind::Task, 540., 0.),
                (&b, NodeKind::Task, 540., 240.),
            ] {
                nodes.push(FlowNode::placed(
                    key.clone(),
                    k,
                    Some(key.as_str()),
                    k.initial_bounds(x, y)?,
                )?);
            }
            let p = Process::new(None, None, alloc::vec![])
                .with_nodes(nodes)
                .with_connection(id("F1")?, &task, &gate)?
                .with_connection(id("F2")?, &task, &b)?
                .with_connection(id("F3")?, &gate, &a)?
                .with_connection(id("F4")?, &gate, &b)?
                .with_condition(&id("F1")?, expression())?
                .with_condition(&id("F3")?, expression())?
                .with_default_flow(&gate, Some(&id("F4")?))?;
            assert!(p.flows().iter().map(RouteKind::from).eq([
                RouteKind::Conditional,
                RouteKind::Regular,
                RouteKind::Regular,
                RouteKind::Default
            ]));
            let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
                .map_err(|_| DiagramRejection::UnknownNode)?;
            assert_eq!(
                html.matches("Z' fill='white' stroke='#25415b' stroke-width='1.6'/>")
                    .count(),
                1
            );
            assert_eq!(
                html.matches("' fill='none' stroke='#25415b' stroke-width='2'/>")
                    .count(),
                1
            );
        }
        Ok(())
    }

    #[test]
    fn message_preview_has_open_ends() -> Result<(), DiagramRejection> {
        let id = |s| ElementId::parse(s).map_err(|_| DiagramRejection::UnknownNode);
        let pool = id("p")?;
        let task = id("t")?;
        let p = Process::new(None, None, alloc::vec![])
            .with_nodes(alloc::vec![
                FlowNode::placed(
                    task.clone(),
                    NodeKind::Task,
                    Some("受付"),
                    NodeKind::Task.initial_bounds(0., 0.)?
                )?,
                FlowNode::placed(
                    pool.clone(),
                    NodeKind::Pool,
                    Some("取引先"),
                    NodeKind::Pool.initial_bounds(0., 240.)?
                )?,
            ])
            .with_connection(id("m")?, &pool, &task)?;
        let html = print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja)
            .map_err(|_| DiagramRejection::UnknownNode)?;
        assert!(html.contains(
            "stroke-dasharray='9 6' marker-start='url(#circle)' marker-end='url(#open)'"
        ));
        assert!(html.contains("取引先"));
        Ok(())
    }

    #[test]
    fn no_empty_or_unpositioned_preview() -> Result<(), flow_domain::InvalidId> {
        let blank = Process::new(None, None, alloc::vec![]);
        let node = FlowNode::new(
            ElementId::parse("task")?,
            NodeKind::Task,
            Some("見積".into()),
        );
        let missing = blank.clone().with_nodes(alloc::vec![node]);
        for p in [blank, missing] {
            assert!(
                print_preview(&Sheet::new(p, false, false), Theme::NAVY, Language::Ja).is_err()
            );
        }
        Ok(())
    }
}
