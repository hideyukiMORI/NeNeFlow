use crate::{
    Drawing, Sheet,
    gesture::Gesture,
    tool::{Tool, kind_label},
    viewport::Viewport,
};
use alloc::{boxed::Box, format, string::String};
use flow_domain::{Condition, Edit, ElementId, FlowNode, NodeKind, SequenceFlow};

mod annotation;
mod book;
mod calls;
mod connection;
mod guides;
mod maintenance;
use crate::guide_tool::GuideTool as G;
mod keyboard;
mod link;
mod link_pair;
mod pointer;
type Dispatch = dyn Fn(crate::Language, Drawing<'_>) -> Result<Sheet, &'static str>;

pub(crate) struct Editor {
    pub(crate) language: crate::language::Language,
    pub(crate) sheet: Sheet,
    pub(crate) root: Option<flow_domain::Process>,
    trail: alloc::vec::Vec<(ElementId, Option<ElementId>, Viewport)>,
    pub(crate) guides: crate::guides::Guides,
    pub(crate) library: crate::library::Library,
    pub(crate) active: bool,
    pub(crate) view: Viewport,
    pub(crate) free_move: bool,
    pub(crate) tool: Tool,
    bend: usize,
    pub(crate) note_target: Option<ElementId>,
    pub(crate) sharing: Option<ElementId>,
    pub(crate) selected: Option<ElementId>,
    pub(crate) source: Option<ElementId>,
    pub(crate) cursor: (i32, i32),
    pub(crate) drag: Option<Gesture>,
    pub(crate) notice: &'static str,
    pub(crate) dispatch: Box<Dispatch>,
}
impl Editor {
    pub(crate) fn new(sheet: Sheet, dispatch: Box<Dispatch>) -> Self {
        Self {
            sheet,
            root: None,
            trail: alloc::vec::Vec::new(),
            language: crate::language::Language::Ja,
            guides: crate::guides::Guides::new(),
            library: crate::library::Library::new(),
            dispatch,
            active: true,
            view: Viewport::initial(),
            free_move: false,
            tool: Tool::Select,
            bend: 0,
            note_target: None,
            sharing: None,
            selected: None,
            source: None,
            cursor: (218, 240),
            drag: None,
            notice: "",
        }
    }
    pub(crate) fn set_language(&mut self, language: crate::language::Language) {
        self.language = language;
        self.notice = "";
    }
    pub(crate) fn text(&self) -> &'static crate::canvas_text::CanvasText {
        self.language.text()
    }
    pub(crate) fn lane(&self) -> Option<&flow_domain::Lane> {
        self.sheet
            .process
            .lanes()
            .iter()
            .find(|l| Some(l.id()) == self.selected.as_ref())
    }
    pub(crate) fn owner(&self) -> Option<&str> {
        self.sheet
            .process
            .lane_of(self.node()?)
            .map(flow_domain::Lane::name)
    }
    pub(crate) fn node(&self) -> Option<&FlowNode> {
        self.sheet
            .process
            .visible_nodes()
            .find(|n| Some(n.id()) == self.selected.as_ref())
    }
    pub(crate) fn data_reference(&self) -> Option<&flow_domain::DataItem> {
        let id = self.selected.as_ref()?;
        self.sheet.process.data_shapes().find(|d| d.id() == id)
    }
    pub(crate) fn store_target(&self) -> Option<&str> {
        let flow_domain::DataItem::Reference {
            target: flow_domain::DataTarget::Store(key),
            ..
        } = self.data_reference()?
        else {
            return None;
        };
        Some(key.as_ref().map_or(self.text().unset, ElementId::as_str))
    }
    fn reference_name(&self) -> Option<&str> {
        let item = self.data_reference()?;
        let flow_domain::DataItem::Reference { name, .. } = item else {
            return None;
        };
        self.sheet
            .process
            .data_definition_name(item)
            .or(name.as_deref())
    }
    pub(crate) fn state_name(&self) -> &str {
        self.data_reference()
            .and_then(flow_domain::DataItem::state_name)
            .unwrap_or("")
    }
    pub(crate) fn definition(&self) -> Option<&flow_domain::DataItem> {
        let flow_domain::DataItem::Reference { target, .. } = self.data_reference()? else {
            return None;
        };
        self.sheet.process.referenced_object(target)
    }
    pub(crate) fn reference_count(&self) -> usize {
        self.definition()
            .map_or(0, |d| self.sheet.process.data_reference_count(d.id()))
    }
    fn collection(&self) -> bool {
        self.definition()
            .is_some_and(flow_domain::DataItem::is_collection)
    }
    pub(crate) fn collection_label(&self) -> &'static str {
        if self.collection() {
            self.text().collection
        } else {
            self.text().single
        }
    }
    pub(crate) fn flow(&self) -> Option<&SequenceFlow> {
        self.sheet
            .process
            .visible_flows()
            .find(|f| Some(f.id()) == self.selected.as_ref())
    }
    pub(crate) fn name(&self) -> &str {
        self.node()
            .and_then(FlowNode::name)
            .or_else(|| self.flow().and_then(SequenceFlow::name))
            .or_else(|| self.lane().map(flow_domain::Lane::name))
            .or_else(|| self.note_text())
            .or_else(|| self.reference_name())
            .unwrap_or("")
    }
    pub(crate) fn condition(&self) -> &str {
        match self.flow().map(SequenceFlow::condition) {
            Some(Condition::Expression(text)) => text,
            Some(Condition::Absent) | None => "",
        }
    }
    pub(crate) fn is_default(&self) -> bool {
        self.flow().is_some_and(SequenceFlow::is_default)
    }
    fn show_guide(&self, g: G) -> bool {
        if let G::Row(i) = g {
            return self.guides.row(i).is_some();
        }
        self.sheet.published() && (g != G::Open || self.node().is_some())
    }
    pub(crate) fn visible(&self, tool: Tool) -> bool {
        if let Tool::Guide(g) = tool {
            return self.show_guide(g);
        }
        if let Tool::Book(crate::book_tool::BookTool::Row(i)) = tool {
            return self.library.row(&self.sheet, i).is_some();
        }
        if self.sheet.published()
            && matches!(
                tool,
                Tool::AddLane
                    | Tool::LaneUp
                    | Tool::LaneDown
                    | Tool::Align
                    | Tool::Events
                    | Tool::Place(_)
                    | Tool::DataObject
                    | Tool::DataStore
                    | Tool::Annotation
                    | Tool::Associate
                    | Tool::Connect
                    | Tool::Select
            )
        {
            return false;
        }
        if self.sheet.read_only() && matches!(tool, Tool::Grid | Tool::Spacing) {
            return false;
        }
        if tool == Tool::Condition && !self.available(Tool::Condition) {
            return self.flow().is_some() && !self.condition().is_empty();
        }
        if tool == Tool::Name {
            return self.selected.is_some()
                && self.data_link().is_none()
                && self.note_line().is_none();
        }
        self.field_visible(tool)
    }
    fn field_visible(&self, tool: Tool) -> bool {
        if tool == Tool::Associate {
            return self.note().is_some() && self.available(tool);
        }
        if tool == Tool::Parameters {
            if self.data_link().is_some() {
                return self.editable_link();
            }
            return !self.sheet.published()
                && self
                    .node()
                    .is_some_and(|n| n.parent().is_none() && n.kind().supports_task_io());
        }
        if tool == Tool::Definition {
            return !self.sheet.published() && self.definition().is_some();
        }
        if tool == Tool::Collection {
            return self.definition().is_some();
        }
        if tool == Tool::Items {
            return self.available(tool);
        }
        if tool == Tool::ManageStores {
            return !self.sheet.read_only() && self.sheet.process.store_ids().next().is_some();
        }
        if matches!(tool, Tool::StoreTarget | Tool::NewStore) {
            return !self.sheet.read_only() && self.store_target().is_some();
        }
        if tool == Tool::DataState {
            return self.data_reference().is_some();
        }
        if matches!(
            tool,
            Tool::Message
                | Tool::CallTarget
                | Tool::CallPage
                | Tool::LinkFlow
                | Tool::VisitLink
                | Tool::JoinLink
                | Tool::LinkName
                | Tool::Condition
                | Tool::DefaultFlow
                | Tool::Straighten
                | Tool::ToggleSub
        ) {
            return self.available(tool);
        }
        true
    }
    fn can_delete(&self) -> bool {
        self.selected.is_some()
            && ((self.note().is_none() && self.note_line().is_none())
                || self.available(Tool::Annotation))
            && (self.lane().is_none() || self.sheet.process.lane_parent().is_none())
    }
    fn store_label(&self) -> String {
        format!(
            "{}　{}",
            self.text().store_target,
            self.store_target().unwrap_or("")
        )
    }
    fn begin_tool(&mut self, tool: Tool) {
        self.cancel();
        if tool == Tool::Associate {
            self.note_target = self.selected.clone();
        }
        self.tool = tool;
    }
    fn scope_allows(&self, tool: Tool) -> bool {
        if matches!(tool, Tool::Place(NodeKind::Pool) | Tool::Connect)
            && self.sheet.process.collaboration_scope().is_some()
        {
            return !self.sheet.process.names_only() && self.sheet.process.pool_communication();
        }
        if tool == Tool::Place(NodeKind::Pool) && self.root.is_some() {
            return false;
        }
        if self.sheet.process.names_only()
            && !(tool == Tool::Straighten && self.editable_link())
            && matches!(
                tool,
                Tool::Straighten | Tool::Condition | Tool::DefaultFlow | Tool::ToggleSub
            )
        {
            return false;
        }
        if (self.sheet.process.collaboration_scope().is_some() || self.sheet.process.names_only())
            && matches!(
                tool,
                Tool::Events
                    | Tool::Place(_)
                    | Tool::DataObject
                    | Tool::DataStore
                    | Tool::Annotation
                    | Tool::Associate
                    | Tool::Connect
                    | Tool::AddLane
                    | Tool::Delete
            )
        {
            return false;
        }

        true
    }
    fn note_initial(&self, tool: Tool) -> String {
        if tool == Tool::Name {
            self.name().into()
        } else {
            String::new()
        }
    }
    fn note_removal(&self) -> Option<String> {
        if self.note_line().is_some() {
            return Some(self.text().io_confirm_unlink.into());
        }
        if let Some(note) = self.note() {
            let count=self.sheet.process.artifacts().iter().filter(|a|matches!(a,flow_domain::Artifact::Association{target,..} if target==note.id())).count();
            return Some(format!(
                "{}  {}\n{}  {}",
                self.text().annotation,
                note.id().as_str(),
                self.text().association,
                count
            ));
        }

        None
    }
    pub(crate) fn available(&self, tool: Tool) -> bool {
        if !self.scope_allows(tool) {
            return false;
        }
        if self.sheet.status == crate::FileStatus::Opening {
            return false;
        }
        if let Tool::Guide(g) = tool {
            return self.guide_allowed(g);
        }
        if self.guides.open {
            return false;
        }
        if let Tool::Book(b) = tool {
            return self.library.open && self.can_activate(Tool::Book(b));
        }
        if self.library.open {
            return false;
        }
        if self.sheet.read_only()
            && !(tool == Tool::Print && self.sheet.published())
            && !matches!(
                tool,
                Tool::New
                    | Tool::Parameters
                    | Tool::CallPage
                    | Tool::Language
                    | Tool::Choose(_)
                    | Tool::Library
                    | Tool::Open
                    | Tool::Review
                    | Tool::Select
                    | Tool::Previous
                    | Tool::Next
                    | Tool::Canvas
                    | Tool::Fit
                    | Tool::ZoomIn
                    | Tool::ZoomOut
            )
        {
            return false;
        }
        self.can_activate(tool)
    }
    fn can_rename(&self) -> bool {
        if self.note().is_some() || self.note_line().is_some() {
            return self.note().is_some() && self.available(Tool::Annotation);
        }
        self.selected.is_some()
            && self.data_link().is_none()
            && self
                .data_reference()
                .is_none_or(|d| self.sheet.process.can_rename_data(d.id()))
    }
    fn can_toggle_subprocess(&self) -> bool {
        !self.sheet.published()
            && self.node().is_some_and(|n| {
                n.kind() == NodeKind::SubProcess && self.sheet.process.subplane() != Some(n.id())
            })
    }
    fn can_edit_field(&self, tool: Tool) -> bool {
        if tool == Tool::Definition {
            return !self.sheet.published()
                && self.sheet.status == crate::FileStatus::Idle
                && self
                    .definition()
                    .is_some_and(|d| self.sheet.process.can_change_object(d.id()));
        }
        if tool == Tool::DataState {
            return self.sheet.status == crate::FileStatus::Idle
                && self
                    .data_reference()
                    .is_some_and(|d| self.sheet.process.can_set_data_state(d.id()));
        }
        if !self
            .data_reference()
            .is_some_and(|d| self.sheet.process.can_edit_data(d.id()))
        {
            return false;
        }
        if tool == Tool::Collection {
            return self.reference_count() == 1;
        }
        self.store_target().is_some()
            && (tool == Tool::NewStore || self.sheet.process.store_ids().next().is_some())
    }
    fn can_straighten(&self) -> bool {
        self.flow()
            .and_then(|f| f.layout())
            .or_else(|| self.data_link().map(|l| &l.layout))
            .is_some_and(|l| l.points().len() > 2)
    }
    fn items_available(&self) -> bool {
        self.sheet.status == crate::FileStatus::Idle && self.sheet.process.can_assign_items()
    }
    fn can_place_note(&self) -> bool {
        self.sheet.status == crate::FileStatus::Idle && self.sheet.process.can_annotate()
    }
    fn printable(&self) -> bool {
        self.sheet.status == crate::FileStatus::Idle && self.document().has_drawing()
    }
    fn can_activate(&self, tool: Tool) -> bool {
        match tool {
            Tool::Guide(g) => self.guide_allowed(g),
            Tool::Book(b) => self.library.available(&self.sheet, b),
            Tool::New | Tool::Library | Tool::Open | Tool::Save | Tool::SaveAs | Tool::Review => {
                self.sheet.status == crate::FileStatus::Idle
            }
            Tool::Print => self.printable(),
            Tool::Items => self.items_available(),
            Tool::Message => self.can_assign_message(),
            Tool::CallPage => self.page_available(),
            Tool::CallTarget => self.can_assign_call(),
            Tool::Undo => self.sheet.undo,
            Tool::Redo => self.sheet.redo,
            Tool::Name => self.can_rename(),
            Tool::Annotation => self.can_place_note(),
            Tool::Associate => self.can_associate(),
            Tool::ManageStores => self.sheet.process.can_manage_stores(),
            Tool::Parameters => self.field_visible(tool),
            Tool::LinkFlow | Tool::VisitLink | Tool::LinkName | Tool::JoinLink => {
                self.pair_enabled(tool)
            }
            Tool::Definition
            | Tool::DataState
            | Tool::Collection
            | Tool::StoreTarget
            | Tool::NewStore => self.can_edit_field(tool),
            Tool::Delete => self.can_delete(),
            Tool::Condition => self
                .flow()
                .is_some_and(|flow| self.sheet.process.check_flow_condition(flow).is_ok()),
            Tool::ToggleSub => self.can_toggle_subprocess(),
            Tool::DefaultFlow => self
                .flow()
                .is_some_and(|f| self.sheet.process.can_set_default(f)),
            Tool::Next | Tool::Previous => self.can_cycle(),
            Tool::AddLane => self.sheet.process.can_add_lane(),
            Tool::LaneUp => {
                self.lane().is_some() && self.lane() != self.sheet.process.lanes().first()
            }
            Tool::LaneDown => {
                self.lane().is_some() && self.lane() != self.sheet.process.lanes().last()
            }
            Tool::Align => self.lane().is_some(),
            Tool::Straighten => self.can_straighten(),
            Tool::ZoomIn => self.view.zoom < 300,
            Tool::ZoomOut => self.view.zoom > 10,
            Tool::Language
            | Tool::Choose(_)
            | Tool::Grid
            | Tool::Spacing
            | Tool::Canvas
            | Tool::Fit
            | Tool::Place(_)
            | Tool::Events
            | Tool::DataObject
            | Tool::DataStore
            | Tool::Select
            | Tool::Connect => true,
        }
    }
    fn can_cycle(&self) -> bool {
        !self.sheet.process.nodes().is_empty()
            || (self.tool != Tool::Connect
                && (!self.sheet.process.lanes().is_empty()
                    || self.sheet.process.data_shapes().next().is_some()
                    || self
                        .sheet
                        .process
                        .visible_artifacts()
                        .any(|a| matches!(a, flow_domain::Artifact::Annotation { .. }))))
    }
    pub(crate) fn shortcut_guide(&self) -> String {
        let t = self.text();
        if self.sheet.read_only() {
            return t.read_tools.into();
        }
        if self.sheet.process.names_only() {
            return if self.editable_link() {
                self.label(Tool::Parameters)
            } else {
                format!("F2  {}", t.rename)
            };
        }
        if self.sheet.process.collaboration_scope().is_some() {
            return format!(
                "8  {}    C  {}    F2  {}",
                t.internal_pool,
                self.label(Tool::Connect),
                t.rename
            );
        }
        t.shortcuts.into()
    }

    fn canvas_label(&self) -> String {
        if self.sheet.read_only() {
            return format!("{}　{}%", self.text().read_canvas, self.view.zoom);
        }
        format!(
            "{}　{}　{}%",
            self.text().canvas,
            self.tool_caption(self.tool),
            self.view.zoom
        )
    }
    fn tool_caption(&self, tool: Tool) -> &'static str {
        if tool == Tool::Place(NodeKind::Pool) && self.sheet.process.collaboration_scope().is_some()
        {
            self.text().internal_pool
        } else {
            tool.label(self.text())
        }
    }
    pub(crate) fn parameter_title(&self) -> &'static str {
        if self.data_link().is_some() {
            self.text().io_reconnect
        } else {
            self.text().io
        }
    }
    fn name_label(&self) -> String {
        let label = if self.available(Tool::Name) {
            self.text().rename
        } else {
            self.text().name_label
        };
        format!("{}　{}", label, self.name())
    }
    pub(crate) fn label(&self, tool: Tool) -> String {
        match tool {
            Tool::Guide(G::Row(i)) => self.guides.label(&self.sheet, i),
            Tool::Guide(g) => g.label().into(),
            Tool::Language => format!("Language · {} (Preview)", self.text().name),
            Tool::Choose(lang) => lang.text().name.into(),
            Tool::Library => self.text().library.into(),
            Tool::Book(b) => self.library.label(&self.sheet, b),
            Tool::Select if self.sheet.read_only() || self.sheet.process.names_only() => {
                self.text().select_only.into()
            }

            Tool::DefaultFlow if self.is_default() => self.text().unset_default.into(),
            Tool::Grid => self.grid_label().into(),
            Tool::Spacing => format!("{}　{}", self.text().grid_title, self.view.grid.spacing()),
            Tool::ZoomIn => self.text().zoom_in.into(),
            Tool::ZoomOut => self.text().zoom_out.into(),
            Tool::Canvas => self.canvas_label(),
            Tool::Name => self.name_label(),
            Tool::DataState => format!("{}　{}", self.text().data_state, self.state_name()),
            Tool::Collection => format!("{}　{}", self.definition_label(), self.collection_label()),
            Tool::StoreTarget => self.store_label(),
            Tool::LinkFlow | Tool::VisitLink | Tool::JoinLink | Tool::LinkName => {
                self.pair_label(tool)
            }
            Tool::CallPage => self.page_label().into(),
            Tool::Events if self.tool.message_event() => self.tool.label(self.text()).into(),
            Tool::Items | Tool::Events => tool.label(self.text()).into(),
            Tool::Message => self.message_label(),
            Tool::CallTarget => self.call_label(),
            Tool::Definition => format!("{}  F5", self.text().object_title),
            Tool::NewStore => self.text().new_store.into(),
            Tool::ManageStores => format!("{}  F6", self.text().stores),
            Tool::Parameters => format!("{}  F7", self.parameter_title()),
            Tool::Condition => format!("{}　{}", self.text().condition, self.condition()),
            Tool::New
            | Tool::Save
            | Tool::SaveAs
            | Tool::Print
            | Tool::Open
            | Tool::Undo
            | Tool::Redo
            | Tool::Delete
            | Tool::Review
            | Tool::Next
            | Tool::Previous
            | Tool::DefaultFlow
            | Tool::ToggleSub
            | Tool::Fit
            | Tool::Place(_)
            | Tool::DataObject
            | Tool::DataStore
            | Tool::Select
            | Tool::AddLane
            | Tool::LaneUp
            | Tool::LaneDown
            | Tool::Align
            | Tool::Straighten
            | Tool::Annotation
            | Tool::Associate
            | Tool::Connect => self.tool_caption(tool).into(),
        }
    }
    pub(crate) fn definition_label(&self) -> String {
        let count = self.reference_count();
        if count > 1 {
            format!("{} × {}", self.text().shared_definition, count)
        } else {
            self.text().data_definition.into()
        }
    }
    pub(crate) fn grid_label(&self) -> &'static str {
        if self.view.grid.enabled() {
            self.text().snap_on
        } else {
            self.text().snap_off
        }
    }
    pub(crate) fn selected_kind(&self) -> &'static str {
        let text = self.text();
        if self.note().is_some() {
            return text.annotation;
        }
        if self.note_line().is_some() {
            return text.association;
        }
        if let Some(node) = self.node() {
            return crate::tool::node_kind_label(node, text);
        }
        if let Some(flow) = self.flow() {
            return if flow.is_message() {
                text.message_flow
            } else {
                text.sequence
            };
        }
        if let Some(link) = self.data_link() {
            return if link.input {
                text.io_input
            } else {
                text.io_output
            };
        }
        if self.lane().is_some() {
            return text.lanes;
        }
        if self.store_target().is_some() {
            return text.data_store;
        }
        if self.data_reference().is_some() {
            return text.data_object;
        }
        ""
    }

    pub(crate) fn shape_count(&self) -> usize {
        self.sheet.process.nodes().len() + self.sheet.process.data_shapes().count()
    }
    pub(crate) fn description(&self) -> String {
        if self.guides.open {
            return format!(
                "担当・資料　{}　{}　{}　{}",
                self.sheet.title(),
                self.status(),
                self.guides.label(&self.sheet, self.guides.index()),
                self.notice
            );
        }
        if self.library.open {
            return self.book_description();
        }
        let p = &self.sheet.process;
        let mut call = self.call_label();
        if !call.is_empty() {
            call.insert(0, '　');
        }
        let guide = self.active_guide().map_or_else(String::new, |g| {
            format!("　担当 {}　手順書 {}", g.owner(), g.filename())
        });
        let t = self.text();
        let selection = if self.language == crate::language::Language::Ja {
            "選択"
        } else {
            t.selection
        };
        format!(
            "{} {}　{} {}　{selection} {} {}　{}　{}　{}　{}　{}　{}{guide}{call}",
            t.elements,
            self.shape_count(),
            t.flows,
            p.flows().len(),
            self.selected.as_ref().map_or("", ElementId::as_str),
            self.name(),
            self.selected_kind(),
            self.owner().unwrap_or(""),
            self.condition(),
            self.hint(),
            self.sheet.title_for(self.text()),
            self.status()
        )
    }
    fn status(&self) -> String {
        if let Some(b) = self.sheet.business() {
            return format!(
                "{}　業務 {:04}　第{}版",
                self.sheet.status_label(),
                b.id().number(),
                self.sheet.shown_revision(b)
            );
        }
        self.sheet.status_for(self.text()).into()
    }
    pub(crate) fn hint(&self) -> &'static str {
        if !self.notice.is_empty() {
            return self.notice;
        }
        if self.drag.as_ref().is_some_and(|d| d.connect && d.moved()) {
            return self.drag_hint();
        }
        if let Some(d) = &self.drag
            && d.preview.is_some()
        {
            return if self.free_move {
                self.text().free
            } else {
                self.text().drag
            };
        }
        if let Some(notice) = self.sheet.external_notice
            && self.tool == Tool::Select
        {
            return notice.message(self.text());
        }
        if self.tool == Tool::Associate {
            return self.text().note_pick;
        }
        if self.source.is_some() {
            return self.text().choose;
        }
        if self.tool == Tool::Connect {
            return self.text().link;
        }
        if self.tool.placing() {
            return self.placement_hint();
        }
        self.selection_hint()
    }
    fn placement_hint(&self) -> &'static str {
        if self.sharing.is_some() {
            return self.text().object_place;
        }
        if !self.view.grid.enabled() {
            return self.text().place;
        }
        if self.free_move {
            self.text().free
        } else {
            self.text().grid_place
        }
    }
    fn selection_hint(&self) -> &'static str {
        if self.sheet.read_only() {
            return self.text().read_hint;
        }
        if self.editable_link() {
            return self.text().link_bend;
        }
        if self.sheet.process.names_only() {
            return self.text().idle;
        }
        if self.note_line().is_some() {
            return self.text().io_unlink;
        }
        if self.note().is_some() {
            return self.text().note_hint;
        }
        if self.flow().is_some() {
            return self.text().bend;
        }
        if self.lane().is_some() {
            return self.text().lane_reorder;
        }
        if self
            .node()
            .is_some_and(|n| n.attachment().is_some() && n.kind().is_message_event())
        {
            return "H で割込を変更　F3 でメッセージを設定　移動は取付先と一緒";
        }
        if self.connection_handles().is_some() && !self.sheet.process.lanes().is_empty() {
            return self.text().lane_connect;
        }
        if self.node().is_some() && !self.sheet.process.lanes().is_empty() {
            return self.text().lane_move;
        }
        if self.connection_handles().is_some() {
            return self.text().movement;
        }
        self.text().idle
    }
    pub(crate) fn cancel(&mut self) {
        self.note_target = None;
        self.sharing = None;
        self.tool = Tool::Select;
        self.source = None;
        self.drag = None;
        self.notice = "";
    }
    pub(crate) fn apply(&mut self, request: Drawing<'_>) -> bool {
        let reset = matches!(request, Drawing::New | Drawing::Book(_));
        let page = self
            .root
            .as_ref()
            .and_then(|_| self.sheet.process.id())
            .cloned();
        let request = self.routed(request, page.as_ref());
        match (self.dispatch)(self.language, request) {
            Err(reason) => {
                self.notice = reason;
                false
            }
            Ok(sheet) => {
                self.present_sheet(sheet, reset);
                self.cancel();
                if self.node().is_none()
                    && self.flow().is_none()
                    && self.lane().is_none()
                    && self.data_reference().is_none()
                    && self.data_link().is_none()
                    && self.note().is_none()
                    && self.note_line().is_none()
                {
                    self.selected = None;
                }
                true
            }
        }
    }
    fn new_sheet(&mut self) {
        if self.apply(Drawing::New) {
            self.view.reset();
            self.cursor = (218, 240);
        }
    }
    pub(crate) fn activate(
        &mut self,
        tool: Tool,
        size: (i32, i32),
        value: Option<&str>,
    ) -> Option<crate::Intent> {
        self.notice = "";
        match tool {
            Tool::Language
            | Tool::Choose(_)
            | Tool::Open
            | Tool::Save
            | Tool::SaveAs
            | Tool::ManageStores
            | Tool::Definition
            | Tool::Parameters
            | Tool::Print => {}
            Tool::CallPage => self.visit(size),
            Tool::Events | Tool::Items | Tool::Message | Tool::CallTarget => {}
            Tool::Guide(g) => self.guide_action(g, value, size),
            Tool::Library => self.show_book(),
            Tool::Book(b) => self.book_action(b, size, value),
            Tool::Associate
            | Tool::Select
            | Tool::Place(_)
            | Tool::DataObject
            | Tool::DataStore
            | Tool::Annotation
            | Tool::Connect => self.begin_tool(tool),
            Tool::Review => {
                self.cancel();
                self.active = false;
            }
            Tool::New => self.new_sheet(),
            Tool::Undo => {
                self.apply(Drawing::Undo);
            }
            Tool::Redo => {
                self.apply(Drawing::Redo);
            }
            Tool::ZoomIn | Tool::ZoomOut => self
                .view
                .zoom_at(if tool == Tool::ZoomIn { 10 } else { -10 }, self.cursor),
            Tool::Grid => return Some(crate::Intent::SaveGrid(self.view.grid.toggled())),
            Tool::Spacing => return self.grid_intent(value?),
            Tool::Fit => self.view.fit(&self.sheet.process, size),
            Tool::LinkFlow | Tool::VisitLink | Tool::LinkName | Tool::JoinLink => {
                self.pair_action(tool, size, value)
            }
            Tool::Next | Tool::Previous => self.cycle(tool, size),
            Tool::NewStore | Tool::StoreTarget => self.change_store(tool, value?),
            Tool::Name
            | Tool::DataState
            | Tool::Collection
            | Tool::Condition
            | Tool::DefaultFlow
            | Tool::Delete
            | Tool::ToggleSub => self.property(tool, value),
            Tool::AddLane => self.add_lane(value, size),
            Tool::LaneUp | Tool::LaneDown | Tool::Align | Tool::Straighten => self.layout(tool),
            Tool::Canvas => self.click(value),
        }
        if self.drag.is_some() && matches!(tool, Tool::ZoomIn | Tool::ZoomOut | Tool::Fit) {
            self.motion(self.cursor);
        }
        None
    }
    fn grid_intent(&mut self, value: &str) -> Option<crate::Intent> {
        let Some(grid) = self.view.grid.with_input(value) else {
            self.notice = self.text().invalid;
            return None;
        };
        Some(crate::Intent::SaveGrid(grid))
    }
    pub(crate) fn edit_store(&mut self, id: &ElementId, value: Option<&str>) {
        if self.available(Tool::ManageStores) {
            self.notice = "";
            let edit = if let Some(name) = value {
                Edit::RenameStore {
                    id,
                    name: Some(name),
                }
            } else {
                Edit::RemoveStore(id)
            };
            self.apply(Drawing::Edit(edit));
        }
    }
    fn change_store(&mut self, tool: Tool, value: &str) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        if tool == Tool::NewStore {
            if value.trim().is_empty() {
                self.notice = self.text().invalid;
                return;
            }
            self.apply(Drawing::Edit(Edit::CreateStore {
                id: &id,
                name: value,
            }));
            return;
        }
        let Ok(store) = (!value.is_empty())
            .then(|| ElementId::parse(value))
            .transpose()
        else {
            self.notice = self.text().invalid;
            return;
        };
        self.apply(Drawing::Edit(Edit::AssignStore {
            id: &id,
            store: store.as_ref(),
        }));
    }
    fn add_lane(&mut self, value: Option<&str>, size: (i32, i32)) {
        if let Some(name) = value
            && self.apply(Drawing::Edit(Edit::AddLane(name)))
        {
            self.selected = self.sheet.process.lanes().last().map(|l| l.id().clone());
            self.view.fit(&self.sheet.process, size);
        }
    }
    pub(crate) fn present_grid(&mut self, result: Result<crate::Grid, &'static str>) {
        match result {
            Ok(grid) => {
                self.view.grid = grid;
                if self.drag.is_some() {
                    self.motion(self.cursor);
                }
            }
            Err(reason) => self.notice = reason,
        }
    }
    fn layout(&mut self, tool: Tool) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        let edit = if tool == Tool::Straighten {
            Edit::SetBends {
                id: &id,
                bends: &[],
            }
        } else if tool == Tool::Align {
            Edit::AlignLane(&id)
        } else {
            Edit::ShiftLane {
                id: &id,
                up: tool == Tool::LaneUp,
            }
        };
        self.apply(Drawing::Edit(edit));
    }
    fn property(&mut self, tool: Tool, value: Option<&str>) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        if tool == Tool::ToggleSub {
            self.apply(Drawing::Edit(Edit::ToggleSubProcess(&id)));
            return;
        }
        if tool == Tool::Collection {
            self.apply(Drawing::Edit(Edit::SetCollection {
                id: &id,
                collection: !self.collection(),
            }));
            return;
        }
        if tool == Tool::Delete {
            self.apply(Drawing::Edit(Edit::Remove(&id)));
            return;
        }
        if tool == Tool::DefaultFlow {
            let Some(source) = self.flow().map(|f| f.source().clone()) else {
                return;
            };
            let flow = (!self.is_default()).then_some(&id);
            self.apply(Drawing::Edit(Edit::SetDefault {
                gateway: &source,
                flow,
            }));
            return;
        }
        let Some(text) = value else {
            return;
        };
        let name = (!text.is_empty()).then_some(text);
        let edit = if tool == Tool::Name && self.note().is_some() {
            Edit::Annotation(flow_domain::AnnotationEdit::SetText { id: &id, text })
        } else if tool == Tool::Name {
            Edit::Rename { id: &id, name }
        } else if tool == Tool::DataState {
            Edit::SetDataState { id: &id, name }
        } else {
            let language = self.flow().and_then(|f| f.language()).map(Into::into);
            Edit::SetCondition {
                id: &id,
                expression: name.map(|t| flow_domain::Expression::new(t.into(), language)),
            }
        };
        self.apply(Drawing::Edit(edit));
    }

    fn placement_prompt(&self) -> Option<(&'static str, String)> {
        if self.sharing.is_some() {
            return Some((self.text().object_alias, String::new()));
        }
        if matches!(self.tool, Tool::DataObject | Tool::DataStore) {
            return Some((self.text().name_label, self.tool.label(self.text()).into()));
        }
        if self.tool.message_event() {
            return Some((self.text().name_label, String::new()));
        }
        if self.tool == Tool::Place(NodeKind::SubProcess) {
            return Some((self.text().name_label, self.text().subprocess.into()));
        }
        if self.tool == Tool::Place(NodeKind::Pool) {
            return Some((self.text().name_label, self.tool_caption(self.tool).into()));
        }

        None
    }
    pub(crate) fn prompt(&self, tool: Tool) -> Option<(&'static str, String)> {
        if self.note_input(tool) {
            return Some((self.text().annotation, self.note_initial(tool)));
        }
        if matches!(tool, Tool::LinkFlow | Tool::LinkName) {
            return Some((self.text().pair_name, self.pair_name().unwrap_or("").into()));
        }
        if tool == Tool::Canvas
            && let Some(prompt) = self.placement_prompt()
        {
            return Some(prompt);
        }
        if tool == Tool::Spacing {
            return Some((
                self.text().grid_prompt,
                format!("{}", self.view.grid.spacing()),
            ));
        }
        if tool == Tool::Guide(G::Owner) {
            return Some((
                "担当者・担当部署（空欄で解除）",
                self.chosen_guide()
                    .map_or("", flow_domain::Guide::owner)
                    .into(),
            ));
        }
        if let Tool::Book(b) = tool {
            return self.book_prompt(b);
        }
        if tool == Tool::Name {
            return Some((self.text().rename, self.name().into()));
        }
        if tool == Tool::DataState {
            return Some((self.text().data_state, self.state_name().into()));
        }
        if tool == Tool::NewStore {
            return Some((self.text().new_store, self.name().into()));
        }
        if tool == Tool::Condition {
            return Some((self.text().condition, self.condition().into()));
        }
        if tool == Tool::AddLane {
            return Some((self.text().lane_name, String::new()));
        }
        if tool == Tool::Canvas
            && let Tool::Place(kind) = self.tool
            && kind.is_task()
        {
            return Some((self.text().task_name, kind_label(kind, self.text()).into()));
        }
        None
    }
    pub(crate) fn confirm(&self, tool: Tool) -> Option<String> {
        if matches!(tool, Tool::New | Tool::Open) && self.sheet.dirty {
            return Some(self.text().save_switch.into());
        }
        if let Tool::Guide(g) = tool {
            return self.guide_confirm(g);
        }
        use crate::book_tool::BookTool as B;
        if tool == Tool::Book(B::Backup) {
            return Some(format!(
                "全{}件の業務、下書き、履歴、担当、資料の参照先、確認記録を保存します。\n未保存の変更と外部の手順書本体は含みません。",
                self.sheet.entries.len()
            ));
        }
        if tool == Tool::Book(B::Recover) {
            return Some("新しい台帳に復元して開きます。既存の台帳は上書きしません。\n外部の手順書は参照先のみ復元します。".into());
        }
        if tool == Tool::Book(B::Restore) {
            let v = self.library.selected_version(&self.sheet)?;
            return Some(format!(
                "業務 {:04} の第{}版を新しい下書きに復元しますか？　現行版は変わりません。",
                v.id().business().number(),
                v.id().number()
            ));
        }
        if tool == Tool::JoinLink {
            return Some(format!(
                "{}\n{} → {}",
                self.text().pair_confirm,
                self.pair_name()?,
                self.peer()?.id().as_str()
            ));
        }
        if tool != Tool::Delete {
            return None;
        }
        if let Some(text) = self.note_removal() {
            return Some(text);
        }
        if let Some(lane) = self.lane() {
            return Some(format!("{}\n{}", self.text().delete_lane, lane.name()));
        }
        let node = self.node()?;
        let count = self
            .sheet
            .process
            .flows()
            .iter()
            .filter(|f| f.source() == node.id() || f.target() == node.id())
            .count();
        (count > 0).then(|| {
            format!(
                "{}　{} {}\n{}",
                self.text().delete_node,
                self.text().connected_flows,
                count,
                node.name()
                    .unwrap_or(crate::tool::node_kind_label(node, self.text())),
            )
        })
    }
}
