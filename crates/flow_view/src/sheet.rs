use flow_domain::Process;

pub struct Sheet {
    pub(crate) process: Process,
    pub(crate) undo: bool,
    pub(crate) redo: bool,
}

impl Sheet {
    pub fn new(process: Process, undo: bool, redo: bool) -> Self {
        Self {
            process,
            undo,
            redo,
        }
    }
}
