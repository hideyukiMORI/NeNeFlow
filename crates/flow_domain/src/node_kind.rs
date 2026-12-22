#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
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
    /// 外部参加者との接続は、送受信を担える工程または別の参加者に限る。
    pub fn message_to(self, other: Self) -> bool {
        (self == Self::Pool && (other.is_task() || other == Self::Pool))
            || (other == Self::Pool && self.is_task())
    }
    pub fn is_task(self) -> bool {
        match self {
            Self::Task | Self::UserTask | Self::ServiceTask | Self::ManualTask => true,
            Self::Start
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
            Self::Start | Self::End => crate::Bounds::new(x, y, 36., 36.),
            Self::Exclusive | Self::Parallel => crate::Bounds::new(x, y, 64., 64.),
            Self::Task | Self::UserTask | Self::ServiceTask | Self::ManualTask => {
                crate::Bounds::new(x, y, 138., 76.)
            }
        }
    }
    pub fn can_start_flow(self) -> bool {
        match self {
            Self::Start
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
            Self::End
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
            Self::Start | Self::End | Self::Parallel | Self::Pool => false,
        }
    }
}
