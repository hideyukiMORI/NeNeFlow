#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Intermediate(crate::IntermediateEvent),
    Start,
    End,
    Task,
    UserTask,
    ServiceTask,
    ManualTask,
    Exclusive,
    Parallel,
    Pool,
    SubProcess,
}

impl NodeKind {
    pub fn is_event(self) -> bool {
        matches!(self, Self::Start | Self::End | Self::Intermediate(_))
    }
    pub fn external_label(self) -> bool {
        self.is_event() || matches!(self, Self::Exclusive | Self::Parallel)
    }
    /// 外部参加者との接続は、送受信を担える工程または別の参加者に限る。
    pub fn message_to(self, other: Self) -> bool {
        (self == Self::Pool && (other.is_task() || other == Self::Pool))
            || (other == Self::Pool && self.is_task())
    }
    pub fn is_task(self) -> bool {
        match self {
            Self::Task | Self::UserTask | Self::ServiceTask | Self::ManualTask => true,
            Self::Intermediate(_)
            | Self::Start
            | Self::End
            | Self::Exclusive
            | Self::Parallel
            | Self::Pool
            | Self::SubProcess => false,
        }
    }

    pub fn initial_bounds(self, x: f64, y: f64) -> Result<crate::Bounds, crate::LayoutRejection> {
        match self {
            Self::SubProcess => crate::Bounds::new(x, y, 540., 220.),
            Self::Pool => crate::Bounds::new(x, y, 320., 72.),
            Self::Intermediate(_) | Self::Start | Self::End => crate::Bounds::new(x, y, 36., 36.),
            Self::Exclusive | Self::Parallel => crate::Bounds::new(x, y, 64., 64.),
            Self::Task | Self::UserTask | Self::ServiceTask | Self::ManualTask => {
                crate::Bounds::new(x, y, 138., 76.)
            }
        }
    }
    pub fn can_start_flow(self) -> bool {
        match self {
            Self::Intermediate(_)
            | Self::Start
            | Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::Exclusive
            | Self::Pool
            | Self::SubProcess
            | Self::Parallel => true,
            Self::End => false,
        }
    }

    pub fn can_end_flow(self) -> bool {
        match self {
            Self::Intermediate(_)
            | Self::End
            | Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::Exclusive
            | Self::Pool
            | Self::SubProcess
            | Self::Parallel => true,
            Self::Start => false,
        }
    }

    pub(crate) fn allows_condition(self) -> bool {
        match self {
            Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::ManualTask
            | Self::Exclusive
            | Self::SubProcess => true,
            Self::Intermediate(_) | Self::Start | Self::End | Self::Parallel | Self::Pool => false,
        }
    }
}
