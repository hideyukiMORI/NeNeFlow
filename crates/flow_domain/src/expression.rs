use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    text: String,
    language: Option<String>,
}

impl Expression {
    pub fn new(text: String, language: Option<String>) -> Self {
        Self { text, language }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }
}
