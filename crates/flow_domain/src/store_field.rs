/// 一回の編集で変更する宣言属性。各項目の None は指定解除。
#[derive(Debug, Clone, Copy)]
pub enum StoreField<'a> {
    Capacity(Option<&'a str>),
    Unlimited(Option<bool>),
    StateName(Option<&'a str>),
}
