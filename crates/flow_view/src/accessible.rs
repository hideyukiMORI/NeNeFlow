use crate::{action::Action, controls::Controls};
use accesskit::{
    ActivationHandler, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use alloc::{format, rc::Rc, vec::Vec};
use core::cell::RefCell;

pub(super) struct Accessible(pub(super) Rc<RefCell<Controls>>);
impl ActivationHandler for Accessible {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.try_borrow().ok().map(|state| tree(&state))
    }
}

impl Action {
    pub(super) fn node_id(self) -> NodeId {
        NodeId(self as u64 + 1)
    }

    fn node(self, state: &Controls) -> Node {
        let toggle = match self {
            Self::Origin => Some(state.confirmed),
            Self::Filter => Some(state.hidden),
            Self::Old
            | Self::New
            | Self::Swap
            | Self::Compare
            | Self::Cancel
            | Self::Up
            | Self::Previous
            | Self::Next
            | Self::Down => None,
        };
        let mut node = Node::new(if toggle.is_some() {
            Role::CheckBox
        } else {
            Role::Button
        });
        if let Some(on) = toggle {
            node.set_toggled(Toggled::from(on));
        }
        let label = match self {
            Self::Old => format!("旧版を選択　{}", state.old),
            Self::New => format!("新版を選択　{}", state.new),
            Self::Swap => "旧版と新版を入れ替える".into(),
            Self::Origin => "同じ由来の版です".into(),
            Self::Compare => "比較する".into(),
            Self::Cancel => "中止".into(),
            Self::Filter => "配置を隠す".into(),
            Self::Previous => "前の変更　Shift+F8".into(),
            Self::Next => "次の変更　F8".into(),
            Self::Up => "変更表を上へ".into(),
            Self::Down => "変更表を下へ".into(),
        };
        node.set_label(label);
        if state.enabled(self) {
            node.add_action(accesskit::Action::Click);
            node.add_action(accesskit::Action::Focus);
        } else {
            node.set_disabled();
        }
        node.set_bounds(scale(self.bounds(state.width, state.height)));
        node
    }
}

fn scale([x, y, w, h]: [i32; 4]) -> Rect {
    let unit = f64::from(winsafe::gui::dpi_x(100)) / 100.;
    Rect {
        x0: f64::from(x) * unit,
        y0: f64::from(y) * unit,
        x1: f64::from(x + w) * unit,
        y1: f64::from(y + h) * unit,
    }
}

pub(super) fn tree(state: &Controls) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_label("NeNe Flow　BPMN 変更レビュー");
    let mut nodes = Vec::new();
    for &a in state.actions() {
        nodes.push((a.node_id(), a.node(state)));
    }
    let mut report = Node::new(Role::Label);
    if state.selection.count() > 0 {
        report.set_description(format!(
            "変更 {} / {}",
            state.selection.number(),
            state.selection.count()
        ));
    }
    report.set_value(state.lines.join("\n"));
    let y = state.diagram_height() + 194;
    report.set_bounds(scale([
        210,
        y,
        (state.width - 278).max(1),
        (state.height - y - 38).max(1),
    ]));
    nodes.push((NodeId(100), report));
    root.set_children(nodes.iter().map(|(id, _)| *id).collect::<Vec<_>>());
    nodes.insert(0, (NodeId(0), root));
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(NodeId(0))),
        tree_id: TreeId::ROOT,
        focus: state.focus.node_id(),
    }
}
