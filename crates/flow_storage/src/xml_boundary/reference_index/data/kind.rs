/// DI 解決前に区別するデータの定義と参照。
pub(super) enum Kind {
    Object(Option<bool>),
    Reference(flow_domain::DataTarget),
}
