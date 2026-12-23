pub(crate) enum ObjectStep {
    Browse,
    Edit,
    Confirm(alloc::string::String),
}
