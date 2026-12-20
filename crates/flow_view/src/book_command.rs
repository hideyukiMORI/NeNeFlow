use flow_domain::{BusinessId, Edition};

pub enum BookCommand<'a> {
    Create(&'a str),
    Open(&'a str),
    Register(&'a str),
    Rename(BusinessId, &'a str),
    Select(Edition),
}
