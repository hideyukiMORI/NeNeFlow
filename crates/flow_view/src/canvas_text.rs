use crate::language::Language;
mod de;
mod en;
mod es;
mod fr;
mod id;
mod it;
mod ja;
mod ko;
mod nl;
mod pt;
mod vi;
mod zh;

pub(crate) struct CanvasText {
    pub(crate) window: &'static str,
    pub(crate) language_failed: &'static str,
    pub(crate) tag: &'static str,
    pub(crate) name: &'static str,
    pub(crate) tools: &'static str,
    pub(crate) selection: &'static str,
    pub(crate) lanes: &'static str,
    pub(crate) properties: &'static str,
    pub(crate) create: &'static str,
    pub(crate) open: &'static str,
    pub(crate) save: &'static str,
    pub(crate) save_as: &'static str,
    pub(crate) print: &'static str,
    pub(crate) library: &'static str,
    pub(crate) compare: &'static str,
    pub(crate) undo: &'static str,
    pub(crate) redo: &'static str,
    pub(crate) delete: &'static str,
    pub(crate) fit: &'static str,
    pub(crate) select: &'static str,
    pub(crate) start: &'static str,
    pub(crate) task: &'static str,
    pub(crate) exclusive: &'static str,
    pub(crate) end: &'static str,
    pub(crate) connect: &'static str,
    pub(crate) previous: &'static str,
    pub(crate) next: &'static str,
    pub(crate) add_lane: &'static str,
    pub(crate) up: &'static str,
    pub(crate) down: &'static str,
    pub(crate) align: &'static str,
    pub(crate) straighten: &'static str,
    pub(crate) default_flow: &'static str,
    pub(crate) unset_default: &'static str,
    pub(crate) canvas: &'static str,
    pub(crate) spacing: &'static str,
    pub(crate) snap_on: &'static str,
    pub(crate) snap_off: &'static str,
    pub(crate) zoom_in: &'static str,
    pub(crate) zoom_out: &'static str,
    pub(crate) title: &'static str,
    pub(crate) intro: &'static str,
    pub(crate) pick: &'static str,
    pub(crate) name_label: &'static str,
    pub(crate) kind: &'static str,
    pub(crate) sequence: &'static str,
    pub(crate) target: &'static str,
    pub(crate) order: &'static str,
    pub(crate) condition: &'static str,
    pub(crate) edit: &'static str,
    pub(crate) position: &'static str,
    pub(crate) size: &'static str,
    pub(crate) unset: &'static str,
    pub(crate) task_name: &'static str,
    pub(crate) rename: &'static str,
    pub(crate) lane_name: &'static str,
    pub(crate) grid_prompt: &'static str,
    pub(crate) invalid: &'static str,
    pub(crate) accept: &'static str,
    pub(crate) cancel: &'static str,
    pub(crate) blank: &'static str,
    pub(crate) fresh: &'static str,
    pub(crate) dirty: &'static str,
    pub(crate) saved: &'static str,
    pub(crate) themes: &'static str,
    pub(crate) idle: &'static str,
    pub(crate) place: &'static str,
    pub(crate) drag: &'static str,
    pub(crate) free: &'static str,
    pub(crate) movement: &'static str,
    pub(crate) bend: &'static str,
    pub(crate) link: &'static str,
    pub(crate) choose: &'static str,
    pub(crate) default_label: &'static str,
    pub(crate) elements: &'static str,
    pub(crate) flows: &'static str,
    pub(crate) shortcuts: &'static str,
    pub(crate) grid_title: &'static str,
    pub(crate) lane: &'static str,
    pub(crate) unassigned: &'static str,
}
impl Language {
    pub(crate) fn text(self) -> &'static CanvasText {
        match self {
            Self::Ja => &ja::TEXT,
            Self::En => &en::TEXT,
            Self::Zh => &zh::TEXT,
            Self::Ko => &ko::TEXT,
            Self::De => &de::TEXT,
            Self::Es => &es::TEXT,
            Self::Fr => &fr::TEXT,
            Self::Pt => &pt::TEXT,
            Self::It => &it::TEXT,
            Self::Nl => &nl::TEXT,
            Self::Id => &id::TEXT,
            Self::Vi => &vi::TEXT,
        }
    }
}

#[test]
fn every_language_has_unique_metadata_and_nonempty_drawing_text() {
    let mut tags = alloc::collections::BTreeSet::new();
    let mut names = alloc::collections::BTreeSet::new();
    for language in Language::ALL {
        let t = language.text();
        assert!(tags.insert(t.tag) && names.insert(t.name));
        check_tools(t);
        for label in [
            t.title,
            t.intro,
            t.pick,
            t.name_label,
            t.kind,
            t.sequence,
            t.target,
            t.order,
            t.condition,
            t.edit,
            t.position,
            t.size,
            t.unset,
            t.task_name,
            t.rename,
            t.lane_name,
            t.grid_prompt,
            t.invalid,
            t.accept,
            t.cancel,
            t.blank,
            t.fresh,
            t.dirty,
            t.saved,
            t.themes,
            t.idle,
            t.place,
            t.drag,
            t.free,
            t.movement,
            t.bend,
            t.link,
            t.choose,
            t.default_label,
            t.elements,
            t.flows,
            t.shortcuts,
            t.grid_title,
            t.lane,
            t.unassigned,
        ] {
            assert!(!label.trim().is_empty() && !label.contains('\0'));
        }
    }
    assert_eq!(tags.len(), 12);
}

#[cfg(test)]
fn check_tools(t: &CanvasText) {
    for label in [
        t.window,
        t.language_failed,
        t.tag,
        t.name,
        t.tools,
        t.selection,
        t.lanes,
        t.properties,
        t.create,
        t.open,
        t.save,
        t.save_as,
        t.print,
        t.library,
        t.compare,
        t.undo,
        t.redo,
        t.delete,
        t.fit,
        t.select,
        t.start,
        t.task,
        t.exclusive,
        t.end,
        t.connect,
        t.previous,
        t.next,
        t.add_lane,
        t.up,
        t.down,
        t.align,
        t.straighten,
        t.default_flow,
        t.unset_default,
        t.canvas,
        t.spacing,
        t.snap_on,
        t.snap_off,
        t.zoom_in,
        t.zoom_out,
    ] {
        assert!(!label.trim().is_empty() && !label.contains('\0'));
    }
}
