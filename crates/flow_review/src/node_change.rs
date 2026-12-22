use flow_domain::FlowNode;

/// 同一 ID・同種のノードで、人の確認を要する変更を列挙する。
pub(crate) enum NodeChange {
    Parent,
    Trigger,
    Interrupting,
    Loop,
    Call,
    Attachment,
    Link,
    Expression,
    Error,
    Signal,
    Escalation,
    Message,
    Implementation,
    ScriptFormat,
    ScriptBody,
}

impl NodeChange {
    pub(crate) fn between(old: &FlowNode, new: &FlowNode) -> impl Iterator<Item = Self> {
        [
            (old.parent() != new.parent()).then_some(Self::Parent),
            (old.trigger().event_triggered() != new.trigger().event_triggered())
                .then_some(Self::Trigger),
            (old.kind().is_start() && old.non_interrupting() != new.non_interrupting())
                .then_some(Self::Interrupting),
            (old.activity_loop() != new.activity_loop()).then_some(Self::Loop),
            (old.called_element() != new.called_element()).then_some(Self::Call),
            (!old.same_attachment(new)).then_some(Self::Attachment),
            (old.link_name() != new.link_name()).then_some(Self::Link),
            (old.event_expression() != new.event_expression()).then_some(Self::Expression),
            (old.error_ref() != new.error_ref()).then_some(Self::Error),
            (old.signal_ref() != new.signal_ref()).then_some(Self::Signal),
            (old.escalation_ref() != new.escalation_ref()).then_some(Self::Escalation),
            (old.message_ref() != new.message_ref()).then_some(Self::Message),
            (old.script_format() != new.script_format()).then_some(Self::ScriptFormat),
            (old.script_body() != new.script_body()).then_some(Self::ScriptBody),
            (old.effective_implementation() != new.effective_implementation())
                .then_some(Self::Implementation),
        ]
        .into_iter()
        .flatten()
    }
}
