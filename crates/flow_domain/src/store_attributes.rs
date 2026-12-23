use crate::DataState;
use alloc::string::String;

/// 省略した isUnlimited の解釈を決めず、容量も独立に保持する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreAttributes {
    capacity: Option<String>,
    pub unlimited: Option<bool>,
    pub subject: Option<crate::ElementId>,
    pub state: Option<DataState>,
}

impl StoreAttributes {
    pub const EMPTY: Self = Self {
        capacity: None,
        unlimited: None,
        subject: None,
        state: None,
    };

    pub fn capacity(&self) -> Option<&str> {
        self.capacity.as_deref()
    }

    /// xsd:integer。整数型のビット数に依存せず、同じ値を同じ表記にする。
    pub fn with_capacity(mut self, value: Option<&str>) -> Option<Self> {
        self.capacity = if let Some(text) = value {
            Some(Self::integer(text)?)
        } else {
            None
        };
        Some(self)
    }

    pub fn integer(value: &str) -> Option<String> {
        let text = value.trim_matches([' ', '\t', '\r', '\n']);
        let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let digits = digits.trim_start_matches('0');
        Some(if digits.is_empty() {
            "0".into()
        } else if text.starts_with('-') {
            alloc::format!("-{digits}")
        } else {
            digits.into()
        })
    }
}

#[test]
fn store_integer_is_exact() {
    for (input, output) in [
        (" +0021\t", "21"),
        ("-000", "0"),
        ("-001", "-1"),
        (
            "901234567890123456789012345678901234567890",
            "901234567890123456789012345678901234567890",
        ),
    ] {
        assert_eq!(StoreAttributes::integer(input).as_deref(), Some(output));
    }
    for input in ["", " ", "４", "+", "--1", "1e2", "1.0", "1 2", "\u{a0}7"] {
        assert!(StoreAttributes::integer(input).is_none());
    }
}
