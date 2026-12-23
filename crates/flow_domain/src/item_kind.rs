/// BPMN ItemDefinition の情報 / 物理の区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Information,
    Physical,
}
