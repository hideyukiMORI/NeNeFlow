use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ElementId(String);

impl ElementId {
    pub fn parse(value: &str) -> Result<Self, crate::InvalidId> {
        if value.is_empty() || value.contains(char::is_whitespace) {
            return Err(crate::InvalidId);
        }
        Ok(Self(value.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
