/// 一つの入出力項目またはタスク内プロパティへの編集。プロパティには Collection を指定できない。属性の None は指定解除。
#[derive(Debug, Clone, Copy)]
pub enum ParameterChange<'a> {
    Name(Option<&'a str>),
    StateName(Option<&'a str>),
    Collection(Option<bool>),
    Remove,
}
