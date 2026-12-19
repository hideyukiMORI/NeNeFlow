use crate::ReviewRequest;

pub enum ReviewSnapshot<T, E> {
    Empty,
    Running(ReviewRequest),
    Complete(Result<T, E>),
    Cancelled,
}
