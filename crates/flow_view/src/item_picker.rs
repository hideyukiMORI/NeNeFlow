use crate::{
    Drawing, action::Action, editor::Editor, list_cursor::ListCursor, modal::Modal, tool::Tool,
};
use alloc::{format, string::String, vec, vec::Vec};
use flow_domain::{Edit, ElementId, ItemChange as Change, ItemKind as Kind, ItemSlot, Process};
mod row;
#[cfg(test)]
mod tests;
use row::Row;

pub(crate) struct ItemPicker {
    pub(crate) cursor: ListCursor,
    pub(crate) confirming: bool,
    slots: Vec<Row>,
    choices: Vec<Row>,
    index: usize,
}

impl ItemPicker {
    pub(crate) fn modal(e: &Editor, previous: Action) -> Modal {
        let mut slots = vec![Row::Manage];
        let mut index = 0;
        for slot in e
            .sheet
            .process
            .page_slots()
            .chain(e.document().store_slots())
        {
            let owner = match slot {
                ItemSlot::Input(task, _)
                | ItemSlot::Output(task, _)
                | ItemSlot::Property(task, _) => task,
                ItemSlot::Object(_) | ItemSlot::Reference(..) | ItemSlot::Store(..) => slot.id(),
            };
            if index == 0 && e.selected.as_ref() == Some(owner) {
                index = slots.len();
            }
            slots.push(Row::slot(slot));
        }
        let mut cursor = ListCursor::new(slots.len());
        cursor.chosen = index;
        let mut m = Modal::edit(Tool::Items, "データ型", String::new(), previous);
        m.input = None;
        m.message = "割当先を選択".into();
        m.targets = Some(crate::target_picker::TargetPicker::Item(Self {
            cursor,
            confirming: false,
            slots,
            choices: Vec::new(),
            index,
        }));
        m
    }

    fn assignment(&self) -> (Option<&ElementId>, Option<&ElementId>) {
        if let Row::Slot { id, current, .. } = &self.slots[self.index] {
            (Some(id), current.as_ref())
        } else {
            (None, None)
        }
    }

    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        let list = if self.choices.is_empty() {
            &self.slots
        } else {
            &self.choices
        };
        Some(
            list.get(self.cursor.start() + row)?
                .caption(self.assignment().1),
        )
    }

    fn select(&mut self, m: &mut Modal, doc: &Process) {
        self.index = self.cursor.chosen;
        let (expected, current) = if let Row::Slot {
            id,
            current,
            collection,
            ..
        } = &self.slots[self.index]
        {
            m.title = "割り当てる型";
            m.message = id.as_str().into();
            (*collection, current.as_ref())
        } else {
            m.title = "型の管理";
            m.message = "文書全体".into();
            (None, None)
        };
        let counts = doc.item_usage();
        let mut chosen = 0;
        for (key, kind, c) in doc.item_types() {
            let n = counts.get(key).copied().unwrap_or(0);
            if self.index == 0 {
                if n == 0 {
                    self.choices.push(Row::Remove(key.clone(), kind, c));
                }
            } else if expected.is_none_or(|v| v == c) {
                if current == Some(key) {
                    chosen = self.choices.len();
                }
                self.choices.push(Row::Existing(key.clone(), kind, c, n));
            }
        }
        if current.is_some() {
            self.choices.push(Row::Clear);
        }
        self.new_choices(expected);
        self.cursor = ListCursor::new(self.choices.len());
        self.cursor.chosen = chosen;
    }

    fn new_choices(&mut self, expected: Option<bool>) {
        for c in [false, true] {
            if expected.is_none_or(|v| v == c) {
                for kind in [Kind::Information, Kind::Physical] {
                    self.choices.push(Row::Create(kind, c));
                }
            }
        }
    }

    pub(crate) fn back(&mut self, m: &mut Modal) -> Option<Action> {
        if self.choices.is_empty() {
            return None;
        }
        if self.confirming {
            self.confirming = false;
            if let Some(key) = self.assignment().0 {
                m.title = "割り当てる型";
                m.message = key.as_str().into();
            } else {
                m.title = "型の管理";
                m.message = "文書全体".into();
            }
            return Some(self.cursor.focus());
        }
        self.choices.clear();
        self.cursor = ListCursor::new(self.slots.len());
        self.cursor.chosen = self.index;
        m.title = "データ型";
        m.message = "割当先を選択".into();
        Some(self.cursor.focus())
    }

    pub(crate) fn accept(&mut self, m: &mut Modal, e: &mut Editor) -> Option<Action> {
        if self.choices.is_empty() {
            self.select(m, e.document());
            return Some(self.cursor.focus());
        }
        let row = self.choices.get(self.cursor.chosen)?;
        let (target, current) = self.assignment();
        let change = match row {
            Row::Create(kind, c) => Change::Create {
                target,
                kind: *kind,
                collection: *c,
            },
            Row::Remove(id, ..) => Change::Remove(id),
            Row::Existing(id, ..) if Some(id) == current => return None,
            Row::Existing(id, ..) => Change::Assign {
                target: target?,
                subject: Some(id),
            },
            Row::Clear => Change::Assign {
                target: target?,
                subject: None,
            },
            Row::Manage | Row::Slot { .. } => return None,
        };
        if !self.confirming {
            let title = row.caption(current).0;
            m.title = "データ型の確認";
            m.message = if let Some(key) = target {
                let old = current.map_or("未設定", ElementId::as_str);
                format!("{} のみ　{old} → {title}", key.as_str())
            } else {
                format!("文書全体　{title}")
            };
            self.confirming = true;
            return Some(Action::Dismiss);
        }
        e.apply(Drawing::Edit(Edit::Item(change)));
        None
    }
}
