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
    slot: ElementId,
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
        let spec = e.sheet.process.task_io(&p.task)?;
        let items = if p.input {
            spec.inputs()
        } else {
            spec.outputs()
        };
        let slot = items.get(p.cursor().chosen)?;
        let rows = Self::entries(e, &p.task, &slot.id);
        let t = e.text();
        let label = slot
            .name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(t.io_unnamed);
        let title = if p.input { t.io_input } else { t.io_output };
        let mut list = Self {
            task: p.task.clone(),
            slot: slot.id.clone(),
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

    fn entries(e: &Editor, task: &ElementId, slot: &ElementId) -> [Vec<LinkEntry>; 2] {
        let p = &e.sheet.process;
        let mut seen = BTreeSet::new();
        let data: BTreeMap<_, _> = p.data_shapes().map(|item| (item.id(), item)).collect();
        let connected = p
            .task_links(task)
            .filter(|link| link.slot.as_ref() == Some(slot))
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
        let label = if candidates {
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
            slot: &self.slot,
            data: &entry.reference,
            input: self.input,
        }
    }
    pub(crate) fn edit(&self) -> Option<Edit<'_>> {
        let entry = self.current()?;
        Some(if let Some(id) = &entry.association {
            Edit::RemoveDataLink(id)
        } else {
            Edit::ConnectData(self.connection(entry))
        })
    }
    pub(crate) fn check(&mut self, e: &Editor) {
        let t = e.text();
        let Some(entry) = self.current() else {
            self.reason = Some(t.io_empty);
            self.direction = self.task.as_str().into();
            return;
        };
        let p = &e.sheet.process;
        let data = entry.reference.as_str();
        let task = self.task.as_str();
        let slot = self.slot.as_str();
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
        let id = self.current()?.association.as_ref()?;
        Some(format!("{}\n{}", id.as_str(), self.direction))
    }
}
