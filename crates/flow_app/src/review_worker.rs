use crate::{ReportText, ReviewFailure, review_job::ReviewJob};

use crate::review_source::ReviewSource;
use flow_review::{Origin, ReviewRequest, ReviewSession, ReviewSnapshot};
use std::path::PathBuf;
use std::thread::{Builder, JoinHandle};

mod running;
use running::Running;

pub struct ReviewWorker {
    session: ReviewSession<ReportText, ReviewFailure>,
    active: Option<Running>,
    waiting: Option<ReviewJob>,
}

impl ReviewWorker {
    pub fn idle() -> Self {
        Self {
            session: ReviewSession::empty(),
            active: None,
            waiting: None,
        }
    }

    pub fn submit(&mut self, old: PathBuf, new: PathBuf, origin: Origin) {
        self.start(ReviewSource::Files(old, new), origin);
    }
    pub fn submit_versions(&mut self, pair: flow_storage::ParsedPair) {
        self.start(
            ReviewSource::Versions(alloc::boxed::Box::new(pair)),
            Origin::ConfirmedSame,
        );
    }
    fn start(&mut self, source: ReviewSource, origin: Origin) {
        let request = self.session.begin();
        self.waiting = Some(ReviewJob::new(request, source, origin));
        self.launch();
    }

    pub fn clear(&mut self) {
        self.waiting = None;
        self.session.clear();
    }

    pub fn cancel(&mut self) {
        self.waiting = None;
        self.session.cancel();
    }

    pub fn snapshot(&self) -> &ReviewSnapshot<ReportText, ReviewFailure> {
        self.session.snapshot()
    }

    pub fn poll(&mut self) -> &ReviewSnapshot<ReportText, ReviewFailure> {
        if self.active.as_ref().is_some_and(Running::finished) {
            self.collect();
        }
        self.snapshot()
    }

    fn collect(&mut self) {
        if let Some(active) = self.active.take() {
            active.finish(&mut self.session);
        }
        self.launch();
    }

    fn launch(&mut self) {
        if self.active.is_some() {
            return;
        }
        if let Some(job) = self.waiting.take() {
            let request = job.request().clone();
            match Builder::new().spawn(move || job.run()) {
                Ok(handle) => self.active = Some(Running::new(request, handle)),
                Err(_) => {
                    let _outcome = self
                        .session
                        .complete(&request, Err(ReviewFailure::StartFailed));
                }
            }
        }
    }
}

impl Drop for ReviewWorker {
    fn drop(&mut self) {
        self.cancel();
        self.collect();
    }
}

#[cfg(test)]
mod tests;
