use alloc::string::String;

pub enum Intent {
    LoadLanguage,
    SaveLanguage(crate::Language),
    LoadTheme,
    LoadGrid,
    SaveGrid(crate::Grid),
    SaveTheme(crate::Theme),
    Compare { old: String, new: String },
    Versions(alloc::boxed::Box<(flow_domain::Process, flow_domain::Process)>),
    Cancel,
    Clear,
    Poll(crate::LayoutVisibility),
    Redisplay(crate::LayoutVisibility),
}
