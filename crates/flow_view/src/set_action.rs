use crate::{action::Action, canvas_text::CanvasText, list_cursor::ListCursor, modal::Modal};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetAction {
    Sets,
    Add,
    Rename,
    Delete,
    Parameter,
    Optional,
    During,
}
impl SetAction {
    pub(crate) const ALL: [Self; 7] = [
        Self::Sets,
        Self::Add,
        Self::Rename,
        Self::Delete,
        Self::Parameter,
        Self::Optional,
        Self::During,
    ];
    pub(crate) fn label(self, t: &CanvasText) -> &'static str {
        match self {
            Self::Sets => t.io_group,
            Self::Add => t.io_add,
            Self::Rename => t.store_rename,
            Self::Delete => t.delete,
            Self::Parameter => t.io_add,
            Self::Optional => t.io_optional,
            Self::During => t.io_during,
        }
    }
    pub(crate) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let [x, y, width, height] = Modal::frame(w, h);
        let top = ListCursor::frame(w, h)[1] + 20;
        match self {
            Self::Sets | Self::Add | Self::Optional => [x + width - 200, top, 88, 26],
            Self::Rename | Self::During => [x + width - 104, top, 88, 26],
            Self::Delete | Self::Parameter => [x + width - 296, y + height - 44, 88, 28],
        }
    }
    pub(crate) const fn actions(group: bool) -> [Action; 12] {
        [
            Action::IoTab(true),
            Action::IoTab(false),
            Action::ListRow(0),
            Action::ListRow(1),
            Action::ListRow(2),
            Action::ListPage(false),
            Action::ListPage(true),
            Action::Accept,
            Action::Dismiss,
            Action::Set(if group { Self::Add } else { Self::Optional }),
            Action::Set(if group { Self::Rename } else { Self::During }),
            Action::Set(if group { Self::Delete } else { Self::Parameter }),
        ]
    }
}
