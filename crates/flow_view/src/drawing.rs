pub enum Drawing<'a> {
    New,
    Undo,
    Redo,
    Edit(flow_domain::Edit<'a>),
}
