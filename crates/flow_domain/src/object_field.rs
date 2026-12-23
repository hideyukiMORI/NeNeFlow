/// データオブジェクトの定義そのものに対する一つの変更。
#[derive(Debug, Clone, Copy)]
pub enum ObjectField<'a> {
    Name(Option<&'a str>),
    StateName(Option<&'a str>),
    Collection(Option<bool>),
}
