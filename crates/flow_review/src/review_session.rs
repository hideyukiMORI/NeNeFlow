use crate::{Completion, ReviewRequest, ReviewSnapshot};

pub struct ReviewSession<T, E> {
    snapshot: ReviewSnapshot<T, E>,
}

impl<T, E> ReviewSession<T, E> {
    pub fn empty() -> Self {
        Self {
            snapshot: ReviewSnapshot::Empty,
        }
    }

    pub fn snapshot(&self) -> &ReviewSnapshot<T, E> {
        &self.snapshot
    }

    pub fn begin(&mut self) -> ReviewRequest {
        self.cancel();
        let request = ReviewRequest::begin();
        self.snapshot = ReviewSnapshot::Running(request.clone());
        request
    }

    pub fn clear(&mut self) {
        self.cancel();
        self.snapshot = ReviewSnapshot::Empty;
    }

    pub fn cancel(&mut self) {
        if let ReviewSnapshot::Running(request) = &self.snapshot {
            request.cancel();
            self.snapshot = ReviewSnapshot::Cancelled;
        }
    }

    pub fn complete(&mut self, request: &ReviewRequest, result: Result<T, E>) -> Completion {
        match &self.snapshot {
            ReviewSnapshot::Running(active) if active.same_generation(request) => {
                self.snapshot = ReviewSnapshot::Complete(result);
                Completion::Applied
            }
            ReviewSnapshot::Running(_)
            | ReviewSnapshot::Empty
            | ReviewSnapshot::Complete(_)
            | ReviewSnapshot::Cancelled => Completion::Discarded,
        }
    }
}

impl<T, E> Drop for ReviewSession<T, E> {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[cfg(test)]
mod tests;
