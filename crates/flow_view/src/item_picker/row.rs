use super::{ElementId, Kind, String, format};
use flow_domain::{DataItem, DataTarget, ItemSlot as Slot};

pub(super) enum Row {
    Manage,
    Slot {
        id: ElementId,
        title: String,
        current: Option<ElementId>,
        collection: Option<bool>,
    },
    Create(Kind, bool),
    Existing(ElementId, Kind, bool, usize),
    Clear,
    Remove(ElementId, Kind, bool),
}

pub(super) fn label(kind: Kind, collection: bool) -> String {
    let class = match kind {
        Kind::Information => "情報",
        Kind::Physical => "物理",
    };
    let count = if collection { "集合" } else { "単体" };
    format!("{class} · {count}")
}

impl Row {
    pub(super) fn slot(slot: Slot<'_>) -> Self {
        let (kind, name) = match slot {
            Slot::Object(item) => ("オブジェクト定義", data_name(item)),
            Slot::Reference(item, target) => {
                let class = match target {
                    DataTarget::Object(_) => "オブジェクト参照",
                    DataTarget::Store(_) => "ストア参照",
                };
                (class, data_name(item))
            }
            Slot::Store(_, name, _) => ("ストア定義", name),
            Slot::Input(_, p) => ("入力", p.name.as_deref()),
            Slot::Output(_, p) => ("出力", p.name.as_deref()),
            Slot::Property(_, p) => ("プロパティ", p.name.as_deref()),
        };
        Self::Slot {
            id: slot.id().clone(),
            title: format!("{kind}　{}", name.unwrap_or("")),
            current: slot.subject().cloned(),
            collection: slot.collection(),
        }
    }

    pub(super) fn caption(&self, current: Option<&ElementId>) -> (String, String) {
        match self {
            Self::Manage => (
                "型の管理".into(),
                "文書全体で共有 · 新規作成と未使用の型の削除".into(),
            ),
            Self::Slot {
                id, title, current, ..
            } => {
                let value = current.as_ref().map_or("未設定", ElementId::as_str);
                (title.clone(), format!("{}　型  {value}", id.as_str()))
            }
            Self::Create(k, c) => (
                format!("＋  新規　{}", label(*k, *c)),
                "文書内で一意の ID を発行".into(),
            ),
            Self::Existing(id, k, c, n) => {
                let mark = if Some(id) == current { "✓  " } else { "" };
                (
                    format!("{mark}{}　{}", id.as_str(), label(*k, *c)),
                    format!("使用中  {n} 件"),
                )
            }
            Self::Clear => ("割当を解除".into(), "この項目だけを未設定にする".into()),
            Self::Remove(id, k, c) => (
                format!("削除　{}", id.as_str()),
                format!("{}　未使用", label(*k, *c)),
            ),
        }
    }
}

fn data_name(item: &DataItem) -> Option<&str> {
    match item {
        DataItem::Object { name, .. } | DataItem::Reference { name, .. } => name.as_deref(),
    }
}
