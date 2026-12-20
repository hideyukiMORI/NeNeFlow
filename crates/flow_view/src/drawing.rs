pub enum Drawing<'a> {
    Maintenance(Option<(flow_domain::RevisionId, crate::MaintenanceChange<'a>)>),
    Book(crate::BookCommand<'a>),
    Guides(Option<crate::GuideChange<'a>>),
    New,
    Open(&'a str),
    Save(Option<&'a str>),
    Print { path: &'a str, theme: crate::Theme },
    Poll,
    Undo,
    Redo,
    Edit(flow_domain::Edit<'a>),
}
