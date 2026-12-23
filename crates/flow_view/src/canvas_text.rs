use crate::language::Language;
mod de;
mod diagnostics;
mod drawing_message;
mod xml_message;
pub use drawing_message::DrawingMessage;
pub use xml_message::XmlMessage;
mod en;
mod es;
mod fr;
mod id;
mod it;
mod ja;
mod ko;
mod nl;
mod print_text;
use print_text::PrintText;
mod pt;
mod vi;
mod zh;

pub(crate) struct CanvasText {
    diagnostics: diagnostics::DiagnosticText,
    pub(crate) printing: PrintText,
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
    pub(crate) timer_start: &'static str,
    pub(crate) timer_catch: &'static str,
    pub(crate) message_start: &'static str,
    pub(crate) error_event: [&'static str; 2],
    pub(crate) conditional: [&'static str; 3],
    pub(crate) link_event: [&'static str; 2],
    pub(crate) signal: [&'static str; 5],
    pub(crate) escalation_end: &'static str,
    pub(crate) escalation_throw: &'static str,
    pub(crate) terminate_end: &'static str,
    pub(crate) message_end: &'static str,
    pub(crate) start: &'static str,
    pub(crate) intermediate: [&'static str; 4],
    pub(crate) task: &'static str,
    pub(crate) call_activity: &'static str,
    pub(crate) subprocess: &'static str,
    pub(crate) data_object: &'static str,
    pub(crate) data_store: &'static str,
    pub(crate) store_target: &'static str,
    pub(crate) stores: &'static str,
    pub(crate) io: &'static str,
    pub(crate) io_input: &'static str,
    pub(crate) io_output: &'static str,
    pub(crate) io_add: &'static str,
    pub(crate) io_unnamed: &'static str,
    pub(crate) io_links: &'static str,
    pub(crate) io_sets: &'static str,
    pub(crate) io_multiple: &'static str,
    pub(crate) io_locked: &'static str,
    pub(crate) io_empty: &'static str,
    pub(crate) io_close: &'static str,
    pub(crate) store_usage: &'static str,
    pub(crate) store_rename: &'static str,
    pub(crate) remove_store: &'static str,
    pub(crate) capacity: &'static str,
    pub(crate) kept_capacity: &'static str,
    pub(crate) unlimited: &'static str,
    pub(crate) store_state: &'static str,
    pub(crate) yes: &'static str,
    pub(crate) no: &'static str,
    pub(crate) integer_hint: &'static str,
    pub(crate) new_store: &'static str,
    pub(crate) data_state: &'static str,
    pub(crate) data_definition: &'static str,
    pub(crate) shared_definition: &'static str,
    pub(crate) single: &'static str,
    pub(crate) collection: &'static str,
    pub(crate) toggle_sub: &'static str,
    pub(crate) internal_pool: &'static str,
    pub(crate) pool: &'static str,
    pub(crate) message_flow: &'static str,
    pub(crate) user_task: &'static str,
    pub(crate) service_task: &'static str,
    pub(crate) manual_task: &'static str,
    pub(crate) business_rule_task: &'static str,
    pub(crate) script_task: &'static str,
    pub(crate) exclusive: &'static str,
    pub(crate) event_based: &'static str,
    pub(crate) boundary: [&'static str; 4],
    pub(crate) inclusive: &'static str,
    pub(crate) send_task: &'static str,
    pub(crate) receive_task: &'static str,
    pub(crate) parallel: &'static str,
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
    pub(crate) branch: &'static str,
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
    pub(crate) grid_place: &'static str,
    pub(crate) lane_reorder: &'static str,
    pub(crate) lane_connect: &'static str,
    pub(crate) lane_move: &'static str,
    pub(crate) drag_source: &'static str,
    pub(crate) invalid_link: &'static str,
    pub(crate) drop_target: &'static str,
    pub(crate) link_canceled: &'static str,
    pub(crate) self_loop: &'static str,
    pub(crate) pick_node: &'static str,
    pub(crate) end_source: &'static str,
    pub(crate) select_only: &'static str,
    pub(crate) read_only: &'static str,
    pub(crate) read_canvas: &'static str,
    pub(crate) read_tools: &'static str,
    pub(crate) read_hint: &'static str,
    pub(crate) opening: &'static str,
    pub(crate) saving: &'static str,
    pub(crate) external: &'static str,
    pub(crate) import_copy: &'static str,
    pub(crate) read_attribute: &'static str,
    pub(crate) read_structure: &'static str,
    pub(crate) read_extension: &'static str,
    pub(crate) read_diagram: &'static str,
    pub(crate) read_annotation: &'static str,
    pub(crate) read_version: &'static str,
    pub(crate) read_rules: &'static str,
    pub(crate) opened: &'static str,
    pub(crate) file_canceled: &'static str,
    pub(crate) file_unavailable: &'static str,
    pub(crate) save_again: &'static str,
    pub(crate) unsaved: &'static str,
    pub(crate) save_switch: &'static str,
    pub(crate) save_close: &'static str,
    pub(crate) discard: &'static str,
    pub(crate) delete_title: &'static str,
    pub(crate) delete_lane: &'static str,
    pub(crate) delete_node: &'static str,
    pub(crate) connected_flows: &'static str,
    pub(crate) input_limit: &'static str,
    pub(crate) all_files: &'static str,
    pub(crate) save_new: &'static str,
    pub(crate) save_new_title: &'static str,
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
        check_data_fields(t);
        check_event_labels(t);
        for label in [
            t.title,
            t.intro,
            t.pick,
            t.name_label,
            t.kind,
            t.sequence,
            t.target,
            t.order,
            t.branch,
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
        check_feedback(t);
        t.printing.check();
    }
    assert_eq!(tags.len(), 12);
}

#[cfg(test)]
fn check_event_labels(t: &CanvasText) {
    for label in t
        .signal
        .into_iter()
        .chain(t.error_event)
        .chain(t.conditional)
        .chain(t.link_event)
    {
        assert!(!label.trim().is_empty());
    }
}

#[cfg(test)]
fn check_feedback(t: &CanvasText) {
    for label in [
        t.escalation_end,
        t.escalation_throw,
        t.grid_place,
        t.lane_reorder,
        t.lane_connect,
        t.lane_move,
        t.drag_source,
        t.invalid_link,
        t.drop_target,
        t.link_canceled,
        t.self_loop,
        t.pick_node,
        t.end_source,
        t.select_only,
        t.read_only,
        t.read_canvas,
        t.read_tools,
        t.read_hint,
        t.opening,
        t.saving,
        t.external,
        t.import_copy,
        t.read_attribute,
        t.read_structure,
        t.read_extension,
        t.read_diagram,
        t.read_annotation,
        t.read_version,
        t.read_rules,
        t.opened,
        t.file_canceled,
        t.file_unavailable,
        t.save_again,
        t.unsaved,
        t.save_switch,
        t.save_close,
        t.discard,
        t.delete_title,
        t.delete_lane,
        t.delete_node,
        t.connected_flows,
        t.input_limit,
        t.all_files,
        t.save_new,
        t.save_new_title,
    ] {
        assert!(!label.trim().is_empty() && !label.contains('\0'));
    }
}

#[cfg(test)]
fn check_data_fields(t: &CanvasText) {
    assert_ne!(t.single, t.collection);
    for label in [
        t.data_object,
        t.data_store,
        t.store_target,
        t.stores,
        t.store_usage,
        t.store_rename,
        t.remove_store,
        t.capacity,
        t.kept_capacity,
        t.unlimited,
        t.store_state,
        t.yes,
        t.no,
        t.integer_hint,
        t.new_store,
        t.data_state,
        t.data_definition,
        t.shared_definition,
        t.single,
        t.collection,
    ] {
        assert!(!label.trim().is_empty() && !label.contains('\0'));
    }
}

#[cfg(test)]
fn check_tools(t: &CanvasText) {
    assert_ne!(t.internal_pool, t.pool);
    assert!(t.shortcuts.contains("/D/B"));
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
        t.call_activity,
        t.subprocess,
        t.toggle_sub,
        t.pool,
        t.internal_pool,
        t.message_flow,
        t.user_task,
        t.service_task,
        t.manual_task,
        t.business_rule_task,
        t.script_task,
        t.exclusive,
        t.parallel,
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
