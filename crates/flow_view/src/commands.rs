use crate::action::Action;
use accesskit::{ActionHandler, ActionRequest, TreeId};
use std::sync::mpsc::SyncSender;

pub(super) struct Commands(pub(super) SyncSender<(Action, ActionRequest)>);
impl ActionHandler for Commands {
    fn do_action(&mut self, request: ActionRequest) {
        if request.target_tree != TreeId::ROOT {
            return;
        }
        if request.action != accesskit::Action::Click
            && request.action != accesskit::Action::Focus
            && request.action != accesskit::Action::SetValue
        {
            return;
        }
        if let Some(action) = Action::all_actions().find(|a| a.node_id() == request.target_node) {
            let _sent = self.0.try_send((action, request));
        }
    }
}
