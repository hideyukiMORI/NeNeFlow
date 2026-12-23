#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Intermediate(crate::IntermediateEvent),
    Boundary(crate::BoundaryEvent),
    ConditionalStart,
    TimerStart,
    SignalStart,
    SignalEnd,
    MessageStart,
    MessageEnd,
    ErrorEnd,
    EscalationEnd,
    TerminateEnd,
    Start,
    End,
    Task,
    UserTask,
    ServiceTask,
    ManualTask,
    BusinessRuleTask,
    ScriptTask,
    SendTask,
    ReceiveTask,
    Exclusive,
    Inclusive,
    Parallel,
    EventBased,
    Pool,
    SubProcess,
    CallActivity(crate::CallKind),
}

impl NodeKind {
    pub fn supports_task_io(self) -> bool {
        matches!(self, Self::Task | Self::UserTask | Self::ManualTask)
    }

    pub fn is_conditional_gateway(self) -> bool {
        matches!(self, Self::Exclusive | Self::Inclusive)
    }
    pub fn is_error_event(self) -> bool {
        matches!(
            self,
            Self::ErrorEnd | Self::Boundary(crate::BoundaryEvent::Error)
        )
    }
    pub fn is_signal(self) -> bool {
        matches!(
            self,
            Self::SignalStart
                | Self::SignalEnd
                | Self::Boundary(crate::BoundaryEvent::Signal)
                | Self::Intermediate(
                    crate::IntermediateEvent::SignalCatch | crate::IntermediateEvent::SignalThrow
                )
        )
    }
    pub fn is_escalation(self) -> bool {
        matches!(
            self,
            Self::EscalationEnd
                | Self::Intermediate(crate::IntermediateEvent::EscalationThrow)
                | Self::Boundary(crate::BoundaryEvent::Escalation)
        )
    }
    pub fn is_throwing(self) -> bool {
        self.is_end() || matches!(self,Self::Intermediate(event) if !event.catching())
    }
    pub fn is_link(self) -> bool {
        matches!(
            self,
            Self::Intermediate(
                crate::IntermediateEvent::LinkCatch | crate::IntermediateEvent::LinkThrow
            )
        )
    }
    pub fn is_conditional_event(self) -> bool {
        matches!(
            self,
            Self::ConditionalStart
                | Self::Boundary(crate::BoundaryEvent::Conditional)
                | Self::Intermediate(crate::IntermediateEvent::ConditionalCatch)
        )
    }
    pub fn is_timer(self) -> bool {
        matches!(
            self,
            Self::Boundary(crate::BoundaryEvent::Timer)
                | Self::TimerStart
                | Self::Intermediate(crate::IntermediateEvent::TimerCatch)
        )
    }
    pub fn is_end(self) -> bool {
        matches!(
            self,
            Self::End
                | Self::SignalEnd
                | Self::MessageEnd
                | Self::ErrorEnd
                | Self::EscalationEnd
                | Self::TerminateEnd
        )
    }
    pub fn is_message_event(self) -> bool {
        self.is_event() && self.message_direction().is_some() && !matches!(self, Self::Boundary(_))
    }
    pub fn message_direction(self) -> Option<crate::MessageDirection> {
        use crate::{IntermediateEvent as Event, MessageDirection};
        match self {
            Self::Boundary(crate::BoundaryEvent::Message)
            | Self::ReceiveTask
            | Self::MessageStart
            | Self::Intermediate(Event::MessageCatch) => Some(MessageDirection::Receive),
            Self::SendTask | Self::MessageEnd | Self::Intermediate(Event::MessageThrow) => {
                Some(MessageDirection::Send)
            }
            Self::SignalStart
            | Self::SignalEnd
            | Self::ErrorEnd
            | Self::EscalationEnd
            | Self::TerminateEnd
            | Self::ConditionalStart
            | Self::TimerStart
            | Self::Boundary(
                crate::BoundaryEvent::Error
                | crate::BoundaryEvent::Signal
                | crate::BoundaryEvent::Unknown
                | crate::BoundaryEvent::Conditional
                | crate::BoundaryEvent::Timer
                | crate::BoundaryEvent::Escalation,
            )
            | Self::Intermediate(
                Event::SignalCatch
                | Event::SignalThrow
                | Event::Throw
                | Event::EscalationThrow
                | Event::Catch
                | Event::LinkCatch
                | Event::LinkThrow
                | Event::ConditionalCatch
                | Event::TimerCatch,
            )
            | Self::Start
            | Self::End
            | Self::Pool
            | Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::BusinessRuleTask
            | Self::ScriptTask
            | Self::Exclusive
            | Self::Inclusive
            | Self::Parallel
            | Self::EventBased
            | Self::CallActivity(_)
            | Self::SubProcess => None,
        }
    }
    pub fn can_start_connection(self) -> bool {
        self.can_start_flow() || self.message_to(Self::Pool)
    }
    pub fn is_triggered_start(self) -> bool {
        matches!(
            self,
            Self::SignalStart | Self::MessageStart | Self::ConditionalStart | Self::TimerStart
        )
    }
    pub fn is_start(self) -> bool {
        self == Self::Start || self.is_triggered_start()
    }
    pub fn is_event(self) -> bool {
        self.is_start()
            || matches!(
                self,
                Self::End
                    | Self::SignalEnd
                    | Self::MessageEnd
                    | Self::ErrorEnd
                    | Self::EscalationEnd
                    | Self::TerminateEnd
                    | Self::Boundary(_)
                    | Self::Intermediate(_)
            )
    }
    pub fn external_label(self) -> bool {
        self.is_event()
            || matches!(
                self,
                Self::Exclusive | Self::Inclusive | Self::Parallel | Self::EventBased
            )
    }
    /// 外部参加者との接続は、送受信を担える工程または別の参加者に限る。
    pub fn message_to(self, other: Self) -> bool {
        use crate::MessageDirection;
        let accepts = |kind: Self, direction| {
            kind.message_direction()
                .map_or_else(|| kind.is_task(), |actual| actual == direction)
        };
        (self == Self::Pool && (other == Self::Pool || accepts(other, MessageDirection::Receive)))
            || (other == Self::Pool && accepts(self, MessageDirection::Send))
    }
    pub fn is_activity(self) -> bool {
        self.is_task() || matches!(self, Self::SubProcess | Self::CallActivity(_))
    }
    pub fn process_container(self) -> bool {
        matches!(
            self,
            Self::SubProcess | Self::CallActivity(crate::CallKind::Process)
        )
    }
    pub fn is_call(self) -> bool {
        matches!(self, Self::CallActivity(_))
    }
    /// BPMN Semantic.xsd で implementation を持つタスクと省略時の値。
    pub fn default_implementation(self) -> Option<&'static str> {
        match self {
            Self::UserTask | Self::BusinessRuleTask => Some("##unspecified"),
            Self::ServiceTask | Self::SendTask | Self::ReceiveTask => Some("##WebService"),
            Self::Task
            | Self::ManualTask
            | Self::ScriptTask
            | Self::Boundary(_)
            | Self::Intermediate(_)
            | Self::Start
            | Self::SignalStart
            | Self::MessageStart
            | Self::ConditionalStart
            | Self::TimerStart
            | Self::End
            | Self::SignalEnd
            | Self::MessageEnd
            | Self::ErrorEnd
            | Self::EscalationEnd
            | Self::TerminateEnd
            | Self::Exclusive
            | Self::Inclusive
            | Self::Parallel
            | Self::EventBased
            | Self::Pool
            | Self::CallActivity(_)
            | Self::SubProcess => None,
        }
    }

    pub fn is_task(self) -> bool {
        match self {
            Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::BusinessRuleTask
            | Self::ScriptTask
            | Self::SendTask
            | Self::ReceiveTask => true,
            Self::Boundary(_)
            | Self::Intermediate(_)
            | Self::Start
            | Self::SignalStart
            | Self::MessageStart
            | Self::ConditionalStart
            | Self::TimerStart
            | Self::End
            | Self::SignalEnd
            | Self::MessageEnd
            | Self::ErrorEnd
            | Self::EscalationEnd
            | Self::TerminateEnd
            | Self::Exclusive
            | Self::Inclusive
            | Self::Parallel
            | Self::EventBased
            | Self::Pool
            | Self::CallActivity(_)
            | Self::SubProcess => false,
        }
    }

    pub fn initial_bounds(self, x: f64, y: f64) -> Result<crate::Bounds, crate::LayoutRejection> {
        match self {
            Self::CallActivity(_) => crate::Bounds::new(x, y, 160., 96.),
            Self::SubProcess => crate::Bounds::new(x, y, 540., 220.),
            Self::Pool => crate::Bounds::new(x, y, 320., 72.),
            Self::Boundary(_)
            | Self::Intermediate(_)
            | Self::Start
            | Self::SignalStart
            | Self::MessageStart
            | Self::ConditionalStart
            | Self::TimerStart
            | Self::End
            | Self::SignalEnd
            | Self::MessageEnd
            | Self::ErrorEnd
            | Self::EscalationEnd
            | Self::TerminateEnd => crate::Bounds::new(x, y, 36., 36.),
            Self::Exclusive | Self::Inclusive | Self::Parallel | Self::EventBased => {
                crate::Bounds::new(x, y, 64., 64.)
            }
            Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::BusinessRuleTask
            | Self::ScriptTask
            | Self::SendTask
            | Self::ReceiveTask => crate::Bounds::new(x, y, 138., 76.),
        }
    }
    pub fn can_start_flow(self) -> bool {
        match self {
            Self::Intermediate(event) => event != crate::IntermediateEvent::LinkThrow,
            Self::Boundary(_)
            | Self::Start
            | Self::SignalStart
            | Self::MessageStart
            | Self::ConditionalStart
            | Self::TimerStart
            | Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::BusinessRuleTask
            | Self::ScriptTask
            | Self::SendTask
            | Self::ReceiveTask
            | Self::Exclusive
            | Self::Inclusive
            | Self::Pool
            | Self::CallActivity(_)
            | Self::SubProcess
            | Self::Parallel
            | Self::EventBased => true,
            Self::End
            | Self::SignalEnd
            | Self::MessageEnd
            | Self::ErrorEnd
            | Self::EscalationEnd
            | Self::TerminateEnd => false,
        }
    }

    pub fn can_end_flow(self) -> bool {
        match self {
            Self::Intermediate(event) => event != crate::IntermediateEvent::LinkCatch,
            Self::End
            | Self::SignalEnd
            | Self::MessageEnd
            | Self::ErrorEnd
            | Self::EscalationEnd
            | Self::TerminateEnd
            | Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::BusinessRuleTask
            | Self::ScriptTask
            | Self::SendTask
            | Self::ReceiveTask
            | Self::Exclusive
            | Self::Inclusive
            | Self::Pool
            | Self::CallActivity(_)
            | Self::SubProcess
            | Self::Parallel
            | Self::EventBased => true,
            Self::Boundary(_)
            | Self::Start
            | Self::SignalStart
            | Self::MessageStart
            | Self::ConditionalStart
            | Self::TimerStart => false,
        }
    }

    pub(crate) fn allows_condition(self) -> bool {
        match self {
            Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::BusinessRuleTask
            | Self::ScriptTask
            | Self::SendTask
            | Self::ReceiveTask
            | Self::Exclusive
            | Self::Inclusive
            | Self::CallActivity(_)
            | Self::SubProcess => true,
            Self::Boundary(_)
            | Self::Intermediate(_)
            | Self::Start
            | Self::SignalStart
            | Self::MessageStart
            | Self::ConditionalStart
            | Self::TimerStart
            | Self::End
            | Self::SignalEnd
            | Self::MessageEnd
            | Self::ErrorEnd
            | Self::EscalationEnd
            | Self::TerminateEnd
            | Self::Parallel
            | Self::EventBased
            | Self::Pool => false,
        }
    }
}
