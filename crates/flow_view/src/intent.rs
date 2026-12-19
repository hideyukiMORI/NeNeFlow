use alloc::string::String;

pub enum Intent {
    Compare { old: String, new: String },
    Cancel,
    Clear,
    Poll(crate::LayoutVisibility),
    Redisplay(crate::LayoutVisibility),
}
