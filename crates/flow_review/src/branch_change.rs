use flow_domain::FlowSource;

#[derive(Debug, PartialEq, Eq)]
pub struct BranchChange {
    role: bool,
    document: bool,
    outgoing: bool,
}

impl BranchChange {
    pub(crate) fn compare(old: &FlowSource, new: &FlowSource) -> Option<Self> {
        if let FlowSource::Branch {
            id,
            role,
            document,
            outgoing,
        } = old
            && let FlowSource::Branch {
                id: other,
                role: new_role,
                document: new_document,
                outgoing: new_outgoing,
            } = new
            && id == other
        {
            return Some(Self {
                role: role != new_role,
                document: document != new_document,
                outgoing: outgoing != new_outgoing,
            });
        }
        if old.id() == new.id()
            && matches!(
                (old, new),
                (FlowSource::ActivityDefault(_), FlowSource::Node(_))
                    | (FlowSource::Node(_), FlowSource::ActivityDefault(_))
            )
        {
            return Some(Self {
                role: true,
                document: false,
                outgoing: false,
            });
        }
        None
    }

    pub fn default_changed(&self) -> bool {
        self.role
    }
    pub fn document_order_changed(&self) -> bool {
        self.document
    }
    pub fn outgoing_order_changed(&self) -> bool {
        self.outgoing
    }
}
