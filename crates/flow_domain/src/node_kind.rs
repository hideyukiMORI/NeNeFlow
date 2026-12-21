#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Start,
    End,
    Task,
    UserTask,
    ServiceTask,
    Exclusive,
    Parallel,
}

impl NodeKind {
    pub fn is_task(self) -> bool {
        match self {
            Self::Task | Self::UserTask | Self::ServiceTask => true,
            Self::Start | Self::End | Self::Exclusive | Self::Parallel => false,
        }
    }

    pub fn initial_bounds(self, x: f64, y: f64) -> Result<crate::Bounds, crate::LayoutRejection> {
        match self {
            Self::Start | Self::End => crate::Bounds::new(x, y, 36., 36.),
            Self::Exclusive | Self::Parallel => crate::Bounds::new(x, y, 64., 64.),
            Self::Task | Self::UserTask | Self::ServiceTask => crate::Bounds::new(x, y, 138., 76.),
        }
    }
    pub fn can_start_flow(self) -> bool {
        match self {
            Self::Start
            | Self::Task
            | Self::UserTask
            | Self::ServiceTask
            | Self::Exclusive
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
            | Self::Exclusive
            | Self::Parallel => true,
            Self::Start => false,
        }
    }

    pub(crate) fn allows_condition(self) -> bool {
        match self {
            Self::Task | Self::UserTask | Self::ServiceTask | Self::Exclusive => true,
            Self::Start | Self::End | Self::Parallel => false,
        }
    }
}
