use crate::{
    canvas_text::CanvasText, editor::Editor, link_entry::LinkEntry, list_cursor::ListCursor,
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec::Vec,
};
use flow_domain::{DataConnection, Edit, ElementId};

pub(crate) struct AssociationPanel {
    task: ElementId,
    subject: ElementId,
    original: Option<flow_domain::DataLink>,
    input: bool,
    pub(crate) heading: String,
    pub(crate) direction: String,
    pub(crate) candidates: bool,
    pub(crate) confirming: bool,
    pub(crate) reason: Option<&'static str>,
    rows: [Vec<LinkEntry>; 2],
    cursors: [ListCursor; 2],
}

impl AssociationPanel {
    pub(crate) fn new(e: &Editor, p: &crate::parameter_panel::ParameterPanel) -> Option<Self> {
        let slot = p.item(e)?;
        let rows = Self::entries(e, &p.task, &slot.id, p.input);
        let t = e.text();
        let label = slot
            .name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(t.io_unnamed);
        let direction = if p.input { t.io_input } else { t.io_output };
        let title = if p.properties {
            format!("{} · {direction}", t.io_properties)
        } else {
            direction.into()
        };
        let mut list = Self {
            task: p.task.clone(),
            subject: slot.id.clone(),
            original: None,
            input: p.input,
            heading: format!("{title}   ·   {}   ·   {label}", slot.id.as_str()),
            direction: p.heading.clone(),
            candidates: rows[1].is_empty(),
            confirming: false,
            reason: None,
            cursors: [
                ListCursor::new(rows[0].len()),
                ListCursor::new(rows[1].len()),
            ],
            rows,
        };
        list.check(e);
        Some(list)
    }

    pub(crate) fn reconnect(e: &Editor, link: &flow_domain::DataLink) -> Self {
        let p = &e.sheet.process;
        let t = e.text();
        let data = p
            .data_shapes()
            .filter(|d| d.id() != &link.data)
            .filter_map(|d| LinkEntry::new(p, d, None, t))
            .collect::<Vec<_>>();
        let slots = p
            .task_io(&link.task)
            .into_iter()
            .flat_map(|s| if link.input { s.inputs() } else { s.outputs() })
            .filter(|item| Some(&item.id) != link.slot.as_ref())
            .map(|item| LinkEntry::slot(&item.id, item.name.as_deref(), t.io_items, t))
            .chain(
                p.task_properties(&link.task)
                    .iter()
                    .filter(|item| Some(&item.id) != link.slot.as_ref())
                    .map(|item| {
                        LinkEntry::slot(&item.id, item.name.as_deref(), t.io_properties, t)
                    }),
            )
            .collect::<Vec<_>>();
        let title = if link.input { t.io_input } else { t.io_output };
        let mut panel = Self {
            task: link.task.clone(),
            subject: link.id.clone(),
            original: Some(link.clone()),
            input: link.input,
            heading: format!("{title}   ·   {}", link.id.as_str()),
            direction: String::new(),
            candidates: !data.is_empty() || slots.is_empty(),
            confirming: false,
            reason: None,
            cursors: [ListCursor::new(data.len()), ListCursor::new(slots.len())],
            rows: [data, slots],
        };
        panel.check(e);
        panel
    }
    pub(crate) fn replacing(&self) -> bool {
        self.original.is_some()
    }
    pub(crate) fn located(&self) -> Option<&ElementId> {
        self.current()?.association.as_ref()
    }

    fn entries(e: &Editor, task: &ElementId, slot: &ElementId, input: bool) -> [Vec<LinkEntry>; 2] {
        let p = &e.sheet.process;
        let mut seen = BTreeSet::new();
        let data: BTreeMap<_, _> = p.data_shapes().map(|item| (item.id(), item)).collect();
        let connected = p
            .task_links(task)
            .filter(|link| link.input == input && link.slot.as_ref() == Some(slot))
            .filter_map(|link| {
                seen.insert(&link.data);
                LinkEntry::new(p, data.get(&link.data)?, Some(link.id.clone()), e.text())
            })
            .collect();
        let candidates = p
            .data_shapes()
            .filter(|item| !seen.contains(item.id()))
            .filter_map(|item| LinkEntry::new(p, item, None, e.text()))
            .collect();
        [candidates, connected]
    }

    pub(crate) fn cursor(&self) -> &ListCursor {
        &self.cursors[usize::from(!self.candidates)]
    }
    pub(crate) fn cursor_mut(&mut self) -> &mut ListCursor {
        &mut self.cursors[usize::from(!self.candidates)]
    }
    fn current(&self) -> Option<&LinkEntry> {
        self.rows[usize::from(!self.candidates)].get(self.cursor().chosen)
    }
    pub(crate) fn row(&self, row: usize) -> Option<(String, String)> {
        self.rows[usize::from(!self.candidates)]
            .get(self.cursor().start() + row)
            .map(LinkEntry::row)
    }
    pub(crate) fn tab(&self, candidates: bool, t: &CanvasText) -> String {
        let label = if self.replacing() {
            if candidates {
                t.io_reference
            } else {
                t.io_items
            }
        } else if candidates {
            t.io_candidates
        } else {
            t.io_connected
        };
        format!(
            "{}   {}",
            label,
            self.cursors[usize::from(!candidates)].len()
        )
    }
    fn connection<'a>(&'a self, entry: &'a LinkEntry) -> DataConnection<'a> {
        DataConnection {
            task: &self.task,
            slot: &self.subject,
            data: &entry.reference,
            input: self.input,
        }
    }
    pub(crate) fn edit(&self) -> Option<Edit<'_>> {
        let entry = self.current()?;
        Some(if self.replacing() {
            Edit::ReconnectData {
                id: &self.subject,
                target: &entry.reference,
            }
        } else if let Some(id) = &entry.association {
            Edit::RemoveDataLink(id)
        } else {
            Edit::ConnectData(self.connection(entry))
        })
    }
    fn replacement(&mut self, e: &Editor) {
        let Some(old) = &self.original else { return };
        let Some(entry) = self.current() else {
            self.reason = Some(e.text().io_empty);
            self.direction = old.id.as_str().into();
            return;
        };
        let before = if self.candidates {
            old.data.as_str()
        } else {
            old.slot.as_ref().map_or("—", ElementId::as_str)
        };
        let after = entry.reference.as_str();
        let permitted = e.editable_link()
            && e.data_link() == Some(old)
            && e.sheet
                .process
                .can_reconnect_data(&old.id, &entry.reference);
        self.direction = format!("{}   ·   {before}  →  {after}", old.task.as_str());
        self.reason = (!permitted).then_some(e.text().io_unavailable);
    }
    pub(crate) fn check(&mut self, e: &Editor) {
        if self.replacing() {
            return self.replacement(e);
        }
        let t = e.text();
        let Some(entry) = self.current() else {
            self.reason = Some(t.io_empty);
            self.direction = self.task.as_str().into();
            return;
        };
        let p = &e.sheet.process;
        let data = entry.reference.as_str();
        let task = self.task.as_str();
        let slot = self.subject.as_str();
        let direction = if self.input {
            format!("{data}  →  {task} / {slot}")
        } else {
            format!("{task} / {slot}  →  {data}")
        };
        let permitted = if let Some(id) = &entry.association {
            p.can_remove_data_link(id)
        } else {
            p.can_connect_data(self.connection(entry))
        };
        self.direction = direction;
        self.reason = if !permitted
            || e.sheet.read_only()
            || e.sheet.status != crate::FileStatus::Idle
            || e.selected.as_ref() != Some(&self.task)
        {
            Some(t.io_unavailable)
        } else {
            None
        };
    }
    pub(crate) fn confirmation(&self) -> Option<String> {
        if self.replacing() {
            return Some(format!("{}\n{}", self.heading, self.direction));
        }
        let id = self.located()?;
        Some(format!("{}\n{}", id.as_str(), self.direction))
    }
}
