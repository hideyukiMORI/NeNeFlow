/// 外部作成ツールによる既定値の明示を区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Declaration {
    XmlSchemaTypes,
    BpsimNamespace,
    StandardSchema,
    RelativeSchema,
    ProcessTypeNone,
    OpenProcess,
    EmptyExtensions,
    EmptyLaneSet,
}
