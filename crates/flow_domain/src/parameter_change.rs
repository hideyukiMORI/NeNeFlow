/// 一つの入出力項目への編集。属性の None は指定解除。
#[derive(Debug, Clone, Copy)]
pub enum ParameterChange<'a> {
    Name(Option<&'a str>),
    StateName(Option<&'a str>),
    Collection(Option<bool>),
    Remove,
}
