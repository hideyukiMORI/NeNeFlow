/// 編集用の一文書を読み書きできない理由。
#[derive(Debug, PartialEq, Eq)]
pub enum BpmnFailure {
    TooLarge,
    InvalidText,
    InvalidId,
    MissingDiagram,
    UnsupportedFormat,
    ReviewOnly,
    Edit(flow_domain::DiagramRejection),
    Xml(crate::XmlFailure),
    RoundTripMismatch,
}
