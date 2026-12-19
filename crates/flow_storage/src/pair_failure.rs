use crate::XmlFailure;

#[derive(Debug, PartialEq, Eq)]
pub enum PairFailure {
    Old(XmlFailure),
    New(XmlFailure),
}
