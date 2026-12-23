use crate::{action::Action, controls::Controls};
use accesskit::{
    ActivationHandler, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use alloc::{format, rc::Rc, vec::Vec};
use core::cell::RefCell;

pub(super) struct Accessible(pub(super) Rc<RefCell<Controls>>);

#[test]
fn unsaved_actions_use_the_drawing_language() {
    use crate::{Language, Sheet, editor::Editor, modal::Modal, tool::Tool};
    let sheet = Sheet::new(
        flow_domain::Process::new(None, None, alloc::vec![]),
        false,
        false,
    );
    let mut editor = Editor::new(sheet, alloc::boxed::Box::new(|_, _| Err("unexpected edit")));
    editor.sheet.dirty = true;
    editor.set_language(Language::En);
    let mut state = Controls::initial();
    let message = editor.confirm(Tool::Open).unwrap_or_default();
    state.editor = Some(editor);
    state.modal = Some(Modal::confirm(
        Some(Tool::Open),
        message,
        Action::Draw(Tool::Canvas),
        state.text(),
    ));
    assert_eq!(Action::Keep.accessible_label(&state), "Save");
    assert_eq!(Action::Accept.accessible_label(&state), "Discard");
    assert_eq!(Action::Dismiss.accessible_label(&state), "Cancel");
    assert!(
        state
            .modal
            .is_some_and(|m| m.message.contains("Save changes"))
    );
}
impl ActivationHandler for Accessible {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.try_borrow().ok().map(|state| tree(&state))
    }
}

impl Action {
    pub(super) fn node_id(self) -> NodeId {
        NodeId(
            Action::all_actions()
                .position(|a| a == self)
                .map_or(0, |i| i as u64 + 1),
        )
    }

    fn toggle(self, state: &Controls) -> Option<bool> {
        match self {
            Self::ListRow(i) => state.cursor().map(|p| p.selected(i)),
            Self::Set(b) => state.panel()?.sets.as_ref()?.toggle(b),
            Self::IoTab(input) => state.panel().map(|p| p.left() == input),
            Self::BooleanChoice(value) => state.modal.as_ref().map(|m| m.choice == value),
            Self::ListPage(_)
            | Self::StoreDelete
            | Self::AddReference
            | Self::IoLocate
            | Self::IoLinks
            | Self::Properties
            | Self::IoDetails
            | Self::IoDelete
            | Self::StoreSetting(_) => None,
            Self::Keep
            | Self::Field
            | Self::Accept
            | Self::Dismiss
            | Self::Draw(_)
            | Self::Resume => None,
            Self::Origin => Some(state.confirmed),
            Self::Filter => Some(state.hidden),
            Self::Base(i) => state
                .preview
                .map(|t| Some(t.index()) == state.picker.base(i)),
            Self::Accent(i) => state.preview.map(|t| t == t.with_accent(i)),
            Self::Themes
            | Self::Search
            | Self::ClearSearch
            | Self::PageBack
            | Self::PageNext
            | Self::Apply
            | Self::Back
            | Self::Reset
            | Self::Old
            | Self::New
            | Self::Swap
            | Self::Compare
            | Self::Cancel
            | Self::Up
            | Self::Previous
            | Self::Next
            | Self::Down => None,
        }
    }
    fn node(self, state: &Controls, unit: f64) -> Node {
        let toggle = self.toggle(state);
        let mut node = Node::new(if matches!(self, Self::Field | Self::Search) {
            Role::TextInput
        } else if matches!(
            self,
            Self::Base(_)
                | Self::Accent(_)
                | Self::ListRow(_)
                | Self::IoTab(_)
                | Self::BooleanChoice(_)
        ) {
            Role::RadioButton
        } else if toggle.is_some() {
            Role::CheckBox
        } else {
            Role::Button
        });
        if let Some(on) = toggle {
            node.set_toggled(Toggled::from(on));
        }
        node.set_label(self.accessible_label(state));
        self.configure_node(state, node, unit)
    }

    fn setting_label(
        state: &Controls,
        field: crate::store_setting::StoreSetting,
    ) -> alloc::string::String {
        state
            .stores()
            .and_then(|p| p.chosen_store())
            .map(|item| {
                let (label, value) = field.display(&item.attributes, state.text());
                format!("{} {label} {value}", item.id.as_str())
            })
            .unwrap_or_default()
    }
    fn row_label(state: &Controls, i: usize) -> alloc::string::String {
        state
            .list_row(i)
            .map(|(name, id)| format!("{name} {id}"))
            .unwrap_or_default()
    }
    fn accessible_label(self, state: &Controls) -> alloc::string::String {
        let modal = state.modal.as_ref();
        let t = state.text();
        match self {
            Self::IoTab(input) => state.panel().map(|p| p.tab(input, t)).unwrap_or_default(),
            Self::ListRow(i) => Self::row_label(state, i),
            Self::ListPage(next) => if next { t.next } else { t.previous }.into(),
            Self::Field => modal.map_or("", |m| m.title).into(),
            Self::Accept => modal.map_or("", |m| m.accept_label(t)).into(),
            Self::Keep => t.save.into(),
            Self::StoreDelete | Self::IoDelete => t.delete.into(),
            Self::Set(b) => b.label(t).into(),
            Self::Properties => state.properties_label().into(),
            Self::IoDetails => t.edit.into(),
            Self::AddReference => t.object_add.into(),
            Self::IoLocate => t.io_locate.into(),
            Self::IoLinks => t.io_links.into(),
            Self::BooleanChoice(value) => modal.map_or("", |m| m.choice_label(value, t)).into(),
            Self::StoreSetting(field) => Self::setting_label(state, field),
            Self::Dismiss => modal.map_or(t.cancel, |m| m.dismiss_label(t)).into(),
            Self::Draw(tool) => state
                .editor
                .as_ref()
                .map(|e| e.label(tool))
                .unwrap_or_default(),
            Self::Resume if state.prior_files.is_some() => "一覧に戻る".into(),
            Self::Resume => "作図に戻る".into(),
            Self::Themes => format!("{}　{}", t.themes, state.theme.title()),
            Self::Base(i) => format!("配色　{}", state.picker.label(i)),
            Self::Search => "テーマ名で検索".into(),
            Self::ClearSearch => "検索をクリア".into(),
            Self::PageBack => "前のページ".into(),
            Self::PageNext => "次のページ".into(),
            Self::Accent(i) => format!("アクセント　{}", state.theme.with_accent(i).accent_name()),
            Self::Reset => "既定に戻す".into(),
            Self::Back => "キャンセル".into(),
            Self::Apply => format!("適用　{}", state.preview.unwrap_or(state.theme).title()),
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
        }
    }
    fn configure_node(self, state: &Controls, mut node: Node, unit: f64) -> Node {
        if self == Self::Search {
            node.set_value(state.picker.query.as_str());
            node.add_action(accesskit::Action::SetValue);
        }
        if self == Self::Field
            && let Some(input) = state.modal.as_ref().and_then(|m| m.input.as_ref())
        {
            node.set_value(input.text.clone());
            node.add_action(accesskit::Action::SetValue);
        }
        if state.enabled(self) {
            node.add_action(accesskit::Action::Click);
            node.add_action(accesskit::Action::Focus);
        } else {
            node.set_disabled();
        }
        let bounds = if self == Self::Field {
            state.field_bounds()
        } else {
            self.bounds(state.width, state.height)
        };
        node.set_bounds(scale(bounds, unit));
        node
    }
}

fn scale([x, y, w, h]: [i32; 4], unit: f64) -> Rect {
    Rect {
        x0: f64::from(x) * unit,
        y0: f64::from(y) * unit,
        x1: f64::from(x + w) * unit,
        y1: f64::from(y + h) * unit,
    }
}

pub(super) fn tree(state: &Controls) -> TreeUpdate {
    tree_at_scale(state, f64::from(winsafe::gui::dpi_x(100)) / 100.)
}

pub(super) fn tree_at_scale(state: &Controls, unit: f64) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_label("NeNe Flow　BPMN 変更レビュー");
    let mut nodes = Vec::new();
    for &a in state.actions() {
        if matches!(a, Action::Base(_) | Action::ListRow(_)) && !state.enabled(a) {
            continue;
        }
        if let Action::Draw(tool) = a
            && state.editor.as_ref().is_some_and(|e| !e.visible(tool))
        {
            continue;
        }
        nodes.push((a.node_id(), a.node(state, unit)));
    }
    if let Some(modal) = &state.modal {
        if let Some(panel) = modal.panel() {
            root.set_description(panel.hint(state.text()));
        }
        root.set_label(format!(
            "NeNe Flow　{}　{}",
            modal.title,
            modal.feedback(state.text())
        ));
    } else if let Some(theme) = state.preview {
        root.set_label(format!(
            "テーマ選択　{}　{}　{}",
            theme.title(),
            state.picker.position(),
            state.theme_error.unwrap_or("")
        ));
    } else if let Some(editor) = state.editor.as_ref().filter(|e| e.active) {
        root.set_label(editor.surface_name());
        let mut info = Node::new(Role::Label);
        info.set_value(editor.description());
        nodes.push((NodeId(1000), info));
    } else {
        let mut report = Node::new(Role::Label);
        if state.selection.count() > 0 {
            report.set_description(format!(
                "変更 {} / {}",
                state.selection.number(),
                state.selection.count()
            ));
        }
        report.set_value(state.lines.join("\n"));
        report.set_bounds(scale(state.report_bounds(), unit));
        nodes.push((NodeId(1000), report));
    }
    root.set_children(nodes.iter().map(|(id, _)| *id).collect::<Vec<_>>());
    nodes.insert(0, (NodeId(0), root));
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(NodeId(0))),
        tree_id: TreeId::ROOT,
        focus: state.focus.node_id(),
    }
}
