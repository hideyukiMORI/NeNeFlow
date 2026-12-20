//! 編集状態を保持しない、印刷用の読取投影。
mod page;
mod svg;

use crate::{Sheet, Theme};
use alloc::{format, string::String};

type Output<T> = Result<T, &'static str>;
const LIMIT: usize = 8 * 1024 * 1024;
const LARGE: &str = "図が大きすぎます。印刷する範囲を小さくしてください";

pub fn print_preview(sheet: &Sheet, theme: Theme) -> Output<String> {
    let p = &sheet.process;
    if p.is_review_only() || (p.nodes().is_empty() && p.lanes().is_empty()) {
        return Err("編集できる業務図を開いてください");
    }
    if p.nodes().len() + p.lanes().len() + p.flows().len() > 10000 {
        return Err(LARGE);
    }
    let mut html = String::from(page::HEAD);
    html.push_str(&format!("<style>:root{{--paper:#{:06x};--panel:#{:06x};--ink:#{:06x};--muted:#{:06x};--accent:#{:06x};--rule:#{:06x}}}</style>",theme.paper(),theme.panel(),theme.ink(),theme.muted(),theme.control(),theme.focus()));
    html.push_str(page::CONTROLS);
    html.push_str(&escape(sheet.title()));
    html.push_str("</span></header><main></main><svg id='source' width='0' height='0' aria-hidden='true'><defs><marker id='tip' viewBox='0 0 10 10' refX='9' refY='5' markerWidth='7' markerHeight='7' orient='auto'><path d='M0 0L10 5L0 10Z' fill='#25415b'/></marker><g id='drawing'>");
    svg::draw(&mut html, p)?;
    html.push_str("</g></defs></svg>");
    html.push_str(page::SCRIPT);
    if html.len() > LIMIT {
        return Err(LARGE);
    }
    Ok(html)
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
        let html = print_preview(&sheet, Theme::NAVY);
        assert!(html.is_ok_and(|doc| doc.matches("<script>").count() == 1
            && !doc.contains(text)
            && doc.contains("申請者 &lt; 責任者")
            && doc.contains("長い日本語名称&lt;/text&gt;")
            && doc.contains("x='-30' y='-50'")
            && doc.contains("default-src 'none'")));
        assert!(sheet.undo && sheet.redo && sheet.dirty && sheet.process == p);
        assert!(
            print_preview(&Sheet::new(p.into_review_only(), false, false), Theme::NAVY).is_err()
        );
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
            assert!(print_preview(&Sheet::new(p, false, false), Theme::NAVY).is_err());
        }
        Ok(())
    }
}
