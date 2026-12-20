use flow_domain::{BusinessId, Edition, RevisionId};

pub enum BookCommand<'a> {
    Create(&'a str),
    Open(&'a str),
    Register(&'a str),
    Rename(BusinessId, &'a str),
    Publish(RevisionId, &'a str),
    Restore(RevisionId),
    Select(Edition),
}
