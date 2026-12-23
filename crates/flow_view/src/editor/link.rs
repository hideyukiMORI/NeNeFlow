use super::{Drawing, Edit, Editor, ElementId, Tool};
use flow_domain::{DataLink, Waypoint};
use winsafe::co::VK;

impl Editor {
    pub(crate) fn data_link(&self) -> Option<&DataLink> {
        self.sheet.process.data_link(self.selected.as_ref()?)
    }

    pub(crate) fn editable_link(&self) -> bool {
        self.tool == Tool::Select
            && !self.sheet.read_only()
            && self.sheet.status == crate::FileStatus::Idle
            && self
                .selected
                .as_ref()
                .is_some_and(|id| self.sheet.process.editable_link(id).is_ok())
    }

    pub(crate) fn locate_link(&mut self, id: ElementId, size: (i32, i32)) {
        self.cancel();
        self.selected = Some(id);
        self.bend = 0;
        let Some(link) = self.data_link() else { return };
        let pts = link.layout.points();
        let (a, b) = (&pts[0], &pts[1]);
        let (x, y) = self
            .view
            .screen((a.x() + b.x()) * 0.5, (a.y() + b.y()) * 0.5);
        let [l, t, w, h] = Tool::Canvas.bounds(size.0, size.1);
        self.cursor = (l + w / 2, t + h / 2);
        self.view.pan((
            self.cursor.0.saturating_sub(x as i32),
            self.cursor.1.saturating_sub(y as i32),
        ));
    }

    pub(crate) fn bend_index(&self) -> usize {
        let count = self.data_link().map_or(0, |l| l.layout.points().len());
        self.bend.min(count.saturating_sub(3))
    }

    pub(super) fn pick_bend(&mut self) {
        let Some(link) = self.data_link() else { return };
        let pts = link.layout.points();
        self.bend = pts[1..pts.len() - 1]
            .iter()
            .position(|p| {
                let (x, y) = self.view.screen(p.x(), p.y());
                (x - self.cursor.0 as f32).abs() <= 5. && (y - self.cursor.1 as f32).abs() <= 5.
            })
            .unwrap_or(0);
    }

    fn insert_bend(&self, link: &DataLink, i: usize) -> Option<alloc::vec::Vec<Waypoint>> {
        let pts = link.layout.points();
        let (a, b) = (&pts[i], &pts[i + 1]);
        let horizontal = (a.x() - b.x()).abs() >= (a.y() - b.y()).abs();
        for offset in [24., -24., 0.] {
            let (dx, dy) = if horizontal {
                (0., offset)
            } else {
                (offset, 0.)
            };
            let w = Waypoint::new((a.x() + b.x()) * 0.5 + dx, (a.y() + b.y()) * 0.5 + dy).ok()?;
            let mut bends = pts[1..pts.len() - 1].to_vec();
            bends.insert(i, w);
            if self.sheet.process.bend_layout(&link.id, &bends).is_ok() {
                return Some(bends);
            }
        }
        None
    }

    pub(super) fn bend_key(&mut self, key: Option<VK>, delta: (i32, i32)) {
        let Some(link) = self.data_link() else { return };
        let id = link.id.clone();
        let pts = link.layout.points();
        let mut bends = pts[1..pts.len() - 1].to_vec();
        let mut i = self.bend_index();
        if key == Some(VK::INSERT) {
            i += usize::from(!bends.is_empty());
            let Some(next) = self.insert_bend(link, i) else {
                return;
            };
            bends = next;
        } else if bends.is_empty() {
            return;
        } else if key == Some(VK::END) {
            self.bend = (i + 1) % bends.len();
            return;
        } else if key == Some(VK::DELETE) {
            bends.remove(i);
        } else {
            let p = &bends[i];
            let scale = self.view.scale();
            let Ok(w) = Waypoint::new(
                p.x() + f64::from(delta.0) / scale,
                p.y() + f64::from(delta.1) / scale,
            ) else {
                return;
            };
            bends[i] = w;
        }
        if self.apply(Drawing::Edit(Edit::SetBends {
            id: &id,
            bends: &bends,
        })) {
            self.bend = i;
        }
    }
}
