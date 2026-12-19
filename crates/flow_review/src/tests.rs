use super::includes_condition_change;
use flow_domain::{ChangeSet, Condition::Absent, Condition::Expression};

#[test]
fn threshold_and_route_do_not_cancel_each_other() {
    let change = ChangeSet::compare(
        Expression("amount >= 1000000"),
        Expression("amount >= 500000"),
        &[(0, 0), (1, 1)],
        &[(0, 0), (2, 1)],
    );
    assert_eq!(change, ChangeSet::ConditionAndLayout);
    assert!(includes_condition_change(&change));
}

#[test]
fn rerouting_preserves_the_condition() {
    let change = ChangeSet::compare(Expression("承認"), Expression("承認"), &(1, 2), &(2, 2));
    assert_eq!(change, ChangeSet::LayoutOnly);
    assert!(!includes_condition_change(&change));
}

#[test]
fn missing_and_empty_are_distinct() {
    let change = ChangeSet::compare(Absent, Expression(""), &(), &());
    assert_eq!(change, ChangeSet::ConditionOnly);
    assert!(includes_condition_change(&change));
}

#[test]
fn identical_pair() {
    let change = ChangeSet::compare(Absent, Absent, &(), &());
    assert_eq!(change, ChangeSet::Unchanged);
    assert!(!includes_condition_change(&change));
}
