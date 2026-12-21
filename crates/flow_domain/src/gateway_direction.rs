#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatewayDirection {
    Unspecified,
    Converging,
    Diverging,
    Mixed,
}
impl GatewayDirection {
    pub(crate) fn from_counts(incoming: usize, outgoing: usize) -> Self {
        match (incoming > 1, outgoing > 1) {
            (true, true) => Self::Mixed,
            (true, false) => Self::Converging,
            (false, true) => Self::Diverging,
            (false, false) => Self::Unspecified,
        }
    }
}
