use crate::{Completion, ReviewSession, ReviewSnapshot};

#[test]
fn late_success_and_failure_cannot_replace_a_new_pair() {
    let mut session = ReviewSession::<u32, u32>::empty();
    let first = session.begin();
    let second = session.begin();
    let current = session.begin();

    assert_eq!(session.complete(&first, Ok(1)), Completion::Discarded);
    assert!(matches!(session.snapshot(), ReviewSnapshot::Running(_)));
    assert_eq!(
        session.complete(&current.clone(), Ok(3)),
        Completion::Applied
    );
    assert_eq!(session.complete(&second, Err(2)), Completion::Discarded);
    assert_eq!(session.complete(&current, Err(4)), Completion::Discarded);
    session.cancel();
    assert!(matches!(
        session.snapshot(),
        ReviewSnapshot::Complete(Ok(3))
    ));
}

#[test]
fn cancel_and_close_notify_workers() {
    let mut session = ReviewSession::<(), ()>::empty();
    let request = session.begin();
    session.cancel();
    assert!(request.is_cancelled());
    assert_eq!(session.complete(&request, Ok(())), Completion::Discarded);
    assert!(matches!(session.snapshot(), ReviewSnapshot::Cancelled));
    let next = session.begin();
    drop(session);
    assert!(next.is_cancelled());
}

#[test]
fn foreign_generation_cannot_complete_a_session() {
    let mut left = ReviewSession::<(), usize>::empty();
    let mut right = ReviewSession::<(), usize>::empty();
    let first = left.begin();
    let other = right.begin();
    assert_eq!(left.complete(&other, Ok(())), Completion::Discarded);
    assert_eq!(left.complete(&first, Err(5)), Completion::Applied);
    for _ in 0..2 {
        assert!(matches!(left.snapshot(), ReviewSnapshot::Complete(Err(5))));
    }
    let fresh = left.begin();
    assert!(!fresh.is_cancelled());
    assert!(matches!(left.snapshot(), ReviewSnapshot::Running(_)));
}

#[test]
fn replacement_notifies_every_superseded_request() {
    let mut session = ReviewSession::<(), ()>::empty();
    let first = session.begin();
    let second = session.begin();
    let current = session.begin();
    assert!(first.is_cancelled());
    assert!(second.is_cancelled());
    assert!(!current.is_cancelled());
}
