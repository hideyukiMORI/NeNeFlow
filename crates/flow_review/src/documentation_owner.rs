use flow_domain::ElementId;

/// 説明文は所有先と記載順で比較する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentationOwner<'a> {
    Process(&'a ElementId),
    Node(&'a ElementId),
    Flow(&'a ElementId),
}
impl<'a> DocumentationOwner<'a> {
    pub fn id(self) -> &'a ElementId {
        match self {
            Self::Process(id) | Self::Node(id) | Self::Flow(id) => id,
        }
    }
}
