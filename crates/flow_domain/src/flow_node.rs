use crate::{ElementId, NodeKind};
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowNode {
    id: ElementId,
    parent: Option<ElementId>,
    called_element: Option<ElementId>,
    process_scope: Option<alloc::sync::Arc<ElementId>>,
    link_name: Option<alloc::boxed::Box<str>>,
    event_id: Option<ElementId>,
    attachment: Option<alloc::boxed::Box<crate::Attachment>>,
    activity_loop: Option<alloc::boxed::Box<crate::ActivityLoop>>,
    event_expression: Option<alloc::boxed::Box<crate::EventExpression>>,
    trigger_ref: Option<ElementId>,
    label: Option<crate::Label>,
    collapsed: bool,
    omitted_expansion: bool,
    marker: Option<bool>,
    pool_horizontal: Option<bool>,
    direction: Option<crate::GatewayDirection>,
    explicit_non_start: bool,
    trigger: crate::SubprocessTrigger,
    start_interrupting: Option<bool>,
    activity_defaults: [bool; 3],
    kind: NodeKind,
    name: Option<String>,
    omitted_task_name: bool,
    implementation: Option<alloc::boxed::Box<str>>,
    script: Option<alloc::boxed::Box<crate::script::Script>>,
    bounds: Option<crate::Bounds>,
}

impl FlowNode {
    pub fn new(id: ElementId, kind: NodeKind, name: Option<String>) -> Self {
        Self {
            id,
            parent: None,
            called_element: None,
            process_scope: None,
            label: None,
            link_name: None,
            event_id: None,
            attachment: None,
            activity_loop: None,
            event_expression: None,
            trigger_ref: None,
            collapsed: false,
            omitted_expansion: false,
            marker: None,
            pool_horizontal: None,
            direction: None,
            explicit_non_start: false,
            trigger: crate::SubprocessTrigger::Implicit,
            start_interrupting: None,
            activity_defaults: [false; 3],
            kind,
            name,
            omitted_task_name: false,
            implementation: None,
            script: None,
            bounds: None,
        }
    }
    pub fn called_element(&self) -> Option<&ElementId> {
        self.called_element.as_ref()
    }
    pub fn set_call(&mut self, kind: crate::CallKind, reference: ElementId) {
        if self.kind.is_call() {
            self.kind = NodeKind::CallActivity(kind);
            self.called_element = Some(reference);
        }
    }
    pub fn process_scope(&self) -> Option<&ElementId> {
        self.process_scope.as_deref()
    }
    pub fn set_process_scope(&mut self, owner: Option<alloc::sync::Arc<ElementId>>) {
        self.process_scope = owner;
    }
    pub fn internal_pool(&self) -> bool {
        self.kind == NodeKind::Pool && self.process_scope.is_some()
    }
    /// 既存文書で名前属性を省略したタスクのみ、未命名のまま保存できる。
    pub fn from_bpmn(id: ElementId, kind: NodeKind, name: Option<String>) -> Self {
        let mut node = Self::new(id, kind, name);
        node.omitted_task_name = kind.is_task() && node.name.is_none();
        node
    }
    pub fn with_attachment(mut self, attachment: Option<crate::Attachment>) -> Self {
        if matches!(self.kind, NodeKind::Boundary(_)) {
            self.attachment = attachment.map(alloc::boxed::Box::new);
        }
        self
    }
    pub fn attachment(&self) -> Option<&crate::Attachment> {
        self.attachment.as_deref()
    }
    pub(crate) fn attached_to(&self, id: &ElementId) -> bool {
        self.attachment().is_some_and(|a| &a.activity == id)
    }
    pub fn with_start_interrupting(mut self, value: Option<bool>) -> Self {
        if self.kind.is_start() {
            self.start_interrupting = value;
        }
        self
    }
    pub fn start_interrupting(&self) -> Option<bool> {
        self.start_interrupting
    }
    pub fn non_interrupting(&self) -> bool {
        self.start_interrupting == Some(false) || self.attachment().is_some_and(|a| !a.interrupts())
    }

    /// 保存のための属性の有無とは分け、取付先と BPMN の実効値を比較する。
    pub fn same_attachment(&self, other: &Self) -> bool {
        match (self.attachment(), other.attachment()) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                a.activity == b.activity
                    && a.interrupts() == b.interrupts()
                    && a.parallel_multiple() == b.parallel_multiple()
            }
            (None, Some(_)) | (Some(_), None) => false,
        }
    }
    pub fn error_ref(&self) -> Option<&ElementId> {
        self.trigger_ref
            .as_ref()
            .filter(|_| self.kind.is_error_event())
    }
    pub fn define_error(&mut self, id: Option<ElementId>, reference: Option<ElementId>) -> bool {
        if self.kind == NodeKind::Boundary(crate::BoundaryEvent::Unknown) {
            self.kind = NodeKind::Boundary(crate::BoundaryEvent::Error);
        } else if self.kind == NodeKind::End {
            self.kind = NodeKind::ErrorEnd;
        } else {
            return false;
        }
        self.event_id = id;
        self.trigger_ref = reference;
        true
    }
    pub fn signal_ref(&self) -> Option<&ElementId> {
        self.trigger_ref.as_ref().filter(|_| self.kind.is_signal())
    }
    pub fn define_signal(&mut self, id: Option<ElementId>, reference: Option<ElementId>) -> bool {
        use crate::IntermediateEvent as Event;
        if self.kind == NodeKind::Boundary(crate::BoundaryEvent::Unknown) {
            self.kind = NodeKind::Boundary(crate::BoundaryEvent::Signal);
        } else if self.kind == NodeKind::Intermediate(Event::Catch) {
            self.kind = NodeKind::Intermediate(Event::SignalCatch);
        } else if self.kind == NodeKind::Intermediate(Event::Throw) {
            self.kind = NodeKind::Intermediate(Event::SignalThrow);
        } else if self.kind == NodeKind::Start {
            self.kind = NodeKind::SignalStart;
        } else if self.kind == NodeKind::End {
            self.kind = NodeKind::SignalEnd;
        } else {
            return false;
        }
        self.trigger_ref = reference;
        self.event_id = id;
        true
    }
    pub fn define_escalation(
        &mut self,
        id: Option<ElementId>,
        reference: Option<ElementId>,
    ) -> bool {
        use crate::IntermediateEvent as Event;
        if self.kind == NodeKind::Boundary(crate::BoundaryEvent::Unknown) {
            self.kind = NodeKind::Boundary(crate::BoundaryEvent::Escalation);
        } else if self.kind == NodeKind::Intermediate(Event::Throw) {
            self.kind = NodeKind::Intermediate(Event::EscalationThrow);
        } else if self.kind == NodeKind::End {
            self.kind = NodeKind::EscalationEnd;
        } else {
            return false;
        }
        self.event_id = id;
        self.trigger_ref = reference;
        true
    }
    pub fn escalation_ref(&self) -> Option<&ElementId> {
        self.trigger_ref
            .as_ref()
            .filter(|_| self.kind.is_escalation())
    }
    pub fn event_id(&self) -> Option<&ElementId> {
        self.event_id.as_ref()
    }
    pub(crate) fn set_catch_message(
        &mut self,
        target: Option<ElementId>,
    ) -> Result<(), crate::DiagramRejection> {
        if self.kind != NodeKind::Intermediate(crate::IntermediateEvent::MessageCatch) {
            return Err(crate::DiagramRejection::InvalidTarget);
        }
        self.trigger_ref = target;
        Ok(())
    }
    pub fn message_ref(&self) -> Option<&ElementId> {
        self.trigger_ref
            .as_ref()
            .filter(|_| self.kind.message_direction().is_some())
    }
    pub fn link_name(&self) -> Option<&str> {
        self.link_name.as_deref()
    }
    pub(crate) fn set_link_name(&mut self, name: &str) {
        self.link_name = Some(name.into());
    }
    pub fn define_link(&mut self, id: Option<ElementId>, name: &str) -> bool {
        use crate::IntermediateEvent as E;
        if name.trim().is_empty() {
            return false;
        }
        if self.kind == NodeKind::Intermediate(E::Catch) {
            self.kind = NodeKind::Intermediate(E::LinkCatch);
        } else if self.kind == NodeKind::Intermediate(E::Throw) {
            self.kind = NodeKind::Intermediate(E::LinkThrow);
        } else {
            return false;
        }
        self.set_link_name(name);
        self.event_id = id;
        true
    }
    pub fn define_conditional(&mut self, id: Option<ElementId>) -> bool {
        use crate::IntermediateEvent as Event;
        if self.kind == NodeKind::Boundary(crate::BoundaryEvent::Unknown) {
            self.kind = NodeKind::Boundary(crate::BoundaryEvent::Conditional);
        } else if self.kind == NodeKind::Start {
            self.kind = NodeKind::ConditionalStart;
        } else if self.kind == NodeKind::Intermediate(Event::Catch) {
            self.kind = NodeKind::Intermediate(Event::ConditionalCatch);
        } else {
            return false;
        }
        self.event_id = id;
        true
    }
    pub fn define_timer(&mut self, id: Option<ElementId>) -> bool {
        use crate::IntermediateEvent as Event;
        if self.kind == NodeKind::Boundary(crate::BoundaryEvent::Unknown) {
            self.kind = NodeKind::Boundary(crate::BoundaryEvent::Timer);
        } else if self.kind == NodeKind::Start {
            self.kind = NodeKind::TimerStart;
        } else if self.kind == NodeKind::Intermediate(Event::Catch) {
            self.kind = NodeKind::Intermediate(Event::TimerCatch);
        } else {
            return false;
        }
        self.event_id = id;
        true
    }
    pub fn event_expression(&self) -> Option<&crate::EventExpression> {
        self.event_expression.as_deref()
    }
    pub fn set_event_expression(&mut self, value: crate::EventExpression) -> bool {
        use crate::EventExpressionKind as K;
        let supported = match value.kind {
            K::Condition => self.kind.is_conditional_event(),
            K::Cycle | K::Duration | K::Date => self.kind.is_timer(),
        };
        if !supported
            || self.event_expression.is_some()
            || (!value.formal && value.language.is_some())
        {
            return false;
        }
        self.event_expression = Some(alloc::boxed::Box::new(value));
        true
    }
    pub fn define_terminate(&mut self, id: Option<ElementId>) -> bool {
        if self.kind != NodeKind::End {
            return false;
        }
        self.kind = NodeKind::TerminateEnd;
        self.event_id = id;
        true
    }
    pub fn define_message(&mut self, id: Option<ElementId>, reference: Option<ElementId>) -> bool {
        use crate::IntermediateEvent as Event;
        self.kind = match self.kind {
            NodeKind::Boundary(crate::BoundaryEvent::Unknown) => {
                NodeKind::Boundary(crate::BoundaryEvent::Message)
            }
            NodeKind::Start => NodeKind::MessageStart,
            NodeKind::End => NodeKind::MessageEnd,
            NodeKind::Intermediate(Event::Catch) => NodeKind::Intermediate(Event::MessageCatch),
            NodeKind::Intermediate(Event::Throw) => NodeKind::Intermediate(Event::MessageThrow),
            NodeKind::Intermediate(
                Event::SignalCatch
                | Event::SignalThrow
                | Event::MessageCatch
                | Event::MessageThrow
                | Event::EscalationThrow
                | Event::LinkCatch
                | Event::LinkThrow
                | Event::ConditionalCatch
                | Event::TimerCatch,
            )
            | NodeKind::Boundary(
                crate::BoundaryEvent::Conditional
                | crate::BoundaryEvent::Timer
                | crate::BoundaryEvent::Error
                | crate::BoundaryEvent::Signal
                | crate::BoundaryEvent::Escalation
                | crate::BoundaryEvent::Message,
            )
            | NodeKind::SignalStart
            | NodeKind::MessageStart
            | NodeKind::ConditionalStart
            | NodeKind::TimerStart
            | NodeKind::SignalEnd
            | NodeKind::MessageEnd
            | NodeKind::ErrorEnd
            | NodeKind::EscalationEnd
            | NodeKind::TerminateEnd
            | NodeKind::Pool
            | NodeKind::Task
            | NodeKind::UserTask
            | NodeKind::ServiceTask
            | NodeKind::ManualTask
            | NodeKind::BusinessRuleTask
            | NodeKind::ScriptTask
            | NodeKind::SendTask
            | NodeKind::ReceiveTask
            | NodeKind::Exclusive
            | NodeKind::Parallel
            | NodeKind::EventBased
            | NodeKind::Inclusive
            | NodeKind::CallActivity(_)
            | NodeKind::SubProcess => return false,
        };
        self.event_id = id;
        self.trigger_ref = reference;
        true
    }
    pub fn direction(&self) -> Option<crate::GatewayDirection> {
        self.direction
    }
    pub fn with_direction(mut self, value: Option<crate::GatewayDirection>) -> Self {
        self.set_direction(value);
        self
    }
    pub(crate) fn set_direction(&mut self, value: Option<crate::GatewayDirection>) {
        if matches!(
            self.kind,
            NodeKind::Exclusive | NodeKind::Parallel | NodeKind::EventBased | NodeKind::Inclusive
        ) {
            self.direction = value;
        }
    }
    /// 開始数量1、完了数量1、補償対象外の順に明示の有無を記録。
    pub fn explicit_non_start(&self) -> bool {
        self.explicit_non_start
    }
    pub fn script_format(&self) -> Option<&str> {
        self.script.as_ref()?.format.as_deref()
    }

    pub fn script_body(&self) -> Option<&str> {
        self.script.as_ref()?.body.as_deref()
    }

    fn script_mut(&mut self) -> &mut crate::script::Script {
        self.script.get_or_insert_with(|| {
            alloc::boxed::Box::new(crate::script::Script {
                format: None,
                body: None,
            })
        })
    }

    pub fn with_script_format(mut self, value: Option<&str>) -> Self {
        if self.kind == NodeKind::ScriptTask
            && let Some(text) = value
        {
            self.script_mut().format = Some(String::from(text));
        }
        self
    }

    pub fn define_script(&mut self, body: String) -> bool {
        if self.kind != NodeKind::ScriptTask || self.script_body().is_some() {
            return false;
        }
        self.script_mut().body = Some(body);
        true
    }

    pub fn implementation(&self) -> Option<&str> {
        self.implementation.as_deref()
    }

    pub fn effective_implementation(&self) -> Option<&str> {
        self.implementation()
            .or_else(|| self.kind.default_implementation())
    }

    /// 実装方式を示す識別子。外部リソースを参照しない。
    pub fn with_implementation(mut self, value: Option<&str>) -> Self {
        if self.kind.default_implementation().is_some() {
            self.implementation = value
                .filter(|s| {
                    matches!(*s, "##unspecified" | "##WebService")
                        || (s.split_once(':').is_some_and(|(scheme, rest)| {
                            scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                                && scheme.bytes().all(|c| {
                                    c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.')
                                })
                                && !rest.is_empty()
                        }) && !s.contains(char::is_whitespace))
                })
                .map(Into::into);
        }
        self
    }

    pub fn with_task_message(
        mut self,
        reference: Option<ElementId>,
        explicit_non_start: bool,
    ) -> Self {
        if matches!(self.kind, NodeKind::SendTask | NodeKind::ReceiveTask) {
            self.trigger_ref = reference;
            self.explicit_non_start = self.kind == NodeKind::ReceiveTask && explicit_non_start;
        }
        self
    }
    pub fn event_subprocess(&self) -> bool {
        self.trigger == crate::SubprocessTrigger::Event
    }
    pub fn trigger(&self) -> crate::SubprocessTrigger {
        self.trigger
    }
    pub fn with_subprocess_trigger(mut self, trigger: crate::SubprocessTrigger) -> Self {
        if self.kind == NodeKind::SubProcess {
            self.trigger = trigger;
        }
        self
    }
    pub fn activity_loop(&self) -> Option<&crate::ActivityLoop> {
        self.activity_loop.as_deref()
    }
    pub fn define_loop(&mut self, value: crate::ActivityLoop) -> bool {
        if !self.kind.is_activity() || self.activity_loop.is_some() {
            return false;
        }
        self.activity_loop = Some(alloc::boxed::Box::new(value));
        true
    }
    pub fn activity_defaults(&self) -> [bool; 3] {
        self.activity_defaults
    }
    pub fn with_activity_defaults(mut self, values: [bool; 3]) -> Self {
        if self.kind.is_activity() {
            self.activity_defaults = values;
        }
        self
    }
    pub fn with_pool_horizontal(mut self, horizontal: Option<bool>) -> Self {
        if self.internal_pool() {
            self.pool_horizontal = horizontal;
        }
        self
    }
    pub fn pool_horizontal(&self) -> Option<bool> {
        self.pool_horizontal
    }
    pub fn with_explicit_marker(mut self, marker: Option<bool>) -> Self {
        if self.kind == NodeKind::Exclusive {
            self.marker = marker;
        }
        self
    }
    pub fn explicit_marker(&self) -> Option<bool> {
        self.marker
    }
    pub fn marker_visible(&self) -> bool {
        self.marker.unwrap_or(true)
    }
    pub fn with_bounds(mut self, bounds: crate::Bounds) -> Self {
        self.set_bounds(bounds);
        self
    }
    pub fn placed(
        id: ElementId,
        kind: NodeKind,
        name: Option<&str>,
        bounds: crate::Bounds,
    ) -> Result<Self, crate::DiagramRejection> {
        let mut node = Self::new(id, kind, None).with_bounds(bounds);
        node.set_name(name)?;
        Ok(node)
    }

    pub(crate) fn set_name(&mut self, name: Option<&str>) -> Result<(), crate::DiagramRejection> {
        self.check_name(name)?;
        self.name = name.map(Into::into);
        self.omitted_task_name = false;
        Ok(())
    }

    pub(crate) fn check_stored_name(&self) -> Result<(), crate::DiagramRejection> {
        if self.omitted_task_name && self.name.is_none() {
            return Ok(());
        }
        self.check_name(self.name())
    }

    fn check_name(&self, name: Option<&str>) -> Result<(), crate::DiagramRejection> {
        if self.kind.is_task() && name.is_none_or(|text| text.trim().is_empty()) {
            return Err(crate::DiagramRejection::TaskNameRequired);
        }
        Ok(())
    }

    pub(crate) fn set_bounds(&mut self, bounds: crate::Bounds) {
        self.bounds = Some(bounds);
    }

    pub fn bounds(&self) -> Option<&crate::Bounds> {
        self.bounds.as_ref()
    }
    pub fn label(&self) -> Option<&crate::Label> {
        self.label.as_ref()
    }
    pub fn with_label(mut self, label: Option<crate::Label>) -> Self {
        self.label = label;
        self
    }
    pub fn label_style(&self) -> Option<&ElementId> {
        self.label()?.style.as_ref()
    }
    pub fn label_bounds(&self) -> Option<&crate::Bounds> {
        self.label()?.bounds()
    }
    pub fn with_label_bounds(mut self, bounds: Option<crate::Bounds>) -> Self {
        if let Some(label) = &mut self.label {
            label.position = bounds.map(crate::LabelPosition::Area);
        } else {
            self.label = bounds.map(crate::Label::positioned);
        }
        self
    }
    pub(crate) fn move_to(&mut self, b: crate::Bounds) -> Result<(), crate::LayoutRejection> {
        if let (Some(old), Some(label)) = (&self.bounds, &self.label) {
            self.label = Some(label.shifted(
                b.origin().x() - old.origin().x(),
                b.origin().y() - old.origin().y(),
            )?);
        }
        self.set_bounds(b);
        Ok(())
    }
    pub fn parent(&self) -> Option<&ElementId> {
        self.parent.as_ref()
    }
    pub fn with_parent(mut self, parent: Option<ElementId>) -> Self {
        self.parent = parent;
        self
    }
    pub fn collapsed(&self) -> bool {
        self.collapsed
    }
    pub fn omitted_expansion(&self) -> bool {
        self.omitted_expansion
    }
    pub fn with_expansion(mut self, expanded: Option<bool>) -> Self {
        self = self.with_collapsed(!expanded.unwrap_or(false));
        self.omitted_expansion = self.kind.process_container() && expanded.is_none();
        self
    }
    pub fn with_collapsed(mut self, collapsed: bool) -> Self {
        self.omitted_expansion = false;
        self.collapsed = self.kind.process_container() && collapsed;
        self
    }
    pub(crate) fn contains_child(&self, b: &crate::Bounds) -> bool {
        self.bounds().is_some_and(|a| {
            b.origin().x() >= a.origin().x()
                && b.origin().y() >= a.origin().y()
                && b.origin().x() + b.width() <= a.origin().x() + a.width()
                && b.origin().y() + b.height() <= a.origin().y() + a.height()
        })
    }
    pub fn id(&self) -> &ElementId {
        &self.id
    }
    pub fn kind(&self) -> NodeKind {
        self.kind
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}
