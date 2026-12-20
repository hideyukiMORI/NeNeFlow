pub enum Drawing<'a> {
    New,
    Open(&'a str),
    Save(Option<&'a str>),
    Poll,
    Undo,
    Redo,
    Edit(flow_domain::Edit<'a>),
}
