/// プロセス直下に置く一つの定義と参照。座標は参照図形の左上。
#[derive(Debug)]
pub struct DataPlacement<'a> {
    pub name: Option<&'a str>,
    pub state: Option<&'a str>,
    pub collection: bool,
    pub x: f64,
    pub y: f64,
}

impl DataPlacement<'_> {
    pub const SIZE: (f64, f64) = (36., 50.);
    pub const STORE_SIZE: (f64, f64) = (50., 50.);
}
