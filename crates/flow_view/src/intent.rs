use alloc::string::String;

pub enum Intent {
    LoadTheme,
    SaveTheme(crate::Theme),
    Compare { old: String, new: String },
    Cancel,
    Clear,
    Poll(crate::LayoutVisibility),
    Redisplay(crate::LayoutVisibility),
}
