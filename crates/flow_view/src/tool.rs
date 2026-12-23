use crate::action::Action;
use flow_domain::NodeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tool {
    New,
    Open,
    Save,
    SaveAs,
    Print,
    Library,
    Guide(crate::guide_tool::GuideTool),
    Book(crate::book_tool::BookTool),
    Review,
    Undo,
    Redo,
    Delete,
    ZoomIn,
    ZoomOut,
    Fit,
    Grid,
    Language,
    Choose(crate::language::Language),
    Spacing,
    Select,
    Place(NodeKind),
    DataObject,
    DataStore,
    Annotation,
    Associate,
    Connect,
    Previous,
    Next,
    Name,
    DataState,
    Collection,
    StoreTarget,
    NewStore,
    Definition,
    ManageStores,
    Parameters,
    Condition,
    DefaultFlow,
    ToggleSub,
    AddLane,
    LaneUp,
    LaneDown,
    Align,
    Straighten,
    CallPage,
    Message,
    Events,
    Items,
    CallTarget,
    LinkFlow,
    LinkName,
    VisitLink,
    JoinLink,
    Canvas,
}

impl Tool {
    pub(crate) const CATCH: Self = Self::Place(NodeKind::Intermediate(
        flow_domain::IntermediateEvent::MessageCatch,
    ));
    pub(crate) const CALL: Self =
        Self::Place(NodeKind::CallActivity(flow_domain::CallKind::Unspecified));
    pub(crate) const ACTIONS: [Action; 65] = [
        Action::Draw(Self::New),
        Action::Draw(Self::Open),
        Action::Draw(Self::Save),
        Action::Draw(Self::SaveAs),
        Action::Draw(Self::Print),
        Action::Draw(Self::Library),
        Action::Draw(Self::Undo),
        Action::Draw(Self::Redo),
        Action::Draw(Self::Delete),
        Action::Draw(Self::ZoomOut),
        Action::Draw(Self::ZoomIn),
        Action::Draw(Self::Fit),
        Action::Draw(Self::Grid),
        Action::Draw(Self::Language),
        Action::Draw(Self::Spacing),
        Action::Draw(Self::Select),
        Action::Draw(Self::Place(NodeKind::Start)),
        Action::Draw(Self::Place(NodeKind::Task)),
        Action::Draw(Self::Place(NodeKind::UserTask)),
        Action::Draw(Self::Place(NodeKind::ServiceTask)),
        Action::Draw(Self::Place(NodeKind::ManualTask)),
        Action::Draw(Self::Place(NodeKind::SendTask)),
        Action::Draw(Self::Place(NodeKind::ReceiveTask)),
        Action::Draw(Self::Place(NodeKind::Exclusive)),
        Action::Draw(Self::Place(NodeKind::Parallel)),
        Action::Draw(Self::Place(NodeKind::Inclusive)),
        Action::Draw(Self::Place(NodeKind::End)),
        Action::Draw(Self::Place(NodeKind::Pool)),
        Action::Draw(Self::Place(NodeKind::SubProcess)),
        Action::Draw(Self::DataObject),
        Action::Draw(Self::DataStore),
        Action::Draw(Self::Annotation),
        Action::Draw(Self::CALL),
        Action::Draw(Self::Events),
        Action::Draw(Self::Connect),
        Action::Draw(Self::Canvas),
        Action::Draw(Self::Previous),
        Action::Draw(Self::Next),
        Action::Draw(Self::AddLane),
        Action::Draw(Self::LaneUp),
        Action::Draw(Self::LaneDown),
        Action::Draw(Self::Align),
        Action::Draw(Self::Straighten),
        Action::Draw(Self::Name),
        Action::Draw(Self::Condition),
        Action::Draw(Self::DefaultFlow),
        Action::Draw(Self::ToggleSub),
        Action::Draw(Self::DataState),
        Action::Draw(Self::Collection),
        Action::Draw(Self::StoreTarget),
        Action::Draw(Self::NewStore),
        Action::Draw(Self::Definition),
        Action::Draw(Self::ManageStores),
        Action::Draw(Self::Parameters),
        Action::Draw(Self::LinkFlow),
        Action::Draw(Self::LinkName),
        Action::Draw(Self::VisitLink),
        Action::Draw(Self::JoinLink),
        Action::Draw(Self::Items),
        Action::Draw(Self::Message),
        Action::Draw(Self::CallTarget),
        Action::Draw(Self::CallPage),
        Action::Draw(Self::Associate),
        Action::Draw(Self::Review),
        Action::Themes,
    ];

    pub(crate) const PUBLISHED: [Action; 21] = [
        Action::Draw(Self::Save),
        Action::Draw(Self::Undo),
        Action::Draw(Self::Redo),
        Action::Draw(Self::Delete),
        Action::Draw(Self::New),
        Action::Draw(Self::Open),
        Action::Draw(Self::Library),
        Action::Draw(Self::Print),
        Action::Draw(Self::ZoomOut),
        Action::Draw(Self::ZoomIn),
        Action::Draw(Self::Fit),
        Action::Draw(Self::Canvas),
        Action::Draw(Self::Previous),
        Action::Draw(Self::Next),
        Action::Draw(Self::Name),
        Action::Draw(Self::Condition),
        Action::Draw(Self::Guide(crate::guide_tool::GuideTool::Show)),
        Action::Draw(Self::Guide(crate::guide_tool::GuideTool::Open)),
        Action::Draw(Self::Review),
        Action::Themes,
        Action::Draw(Self::SaveAs),
    ];
    pub(crate) const PUBLISHED_CALL: [Action; Self::PUBLISHED.len()] = {
        let mut actions = Self::PUBLISHED;
        let mut i = 0;
        while i < actions.len() {
            if matches!(actions[i], Action::Draw(Self::Condition)) {
                actions[i] = Action::Draw(Self::CallPage);
            }
            i += 1;
        }
        actions
    };
    pub(crate) const PUBLISHED_DATA: [Action; Self::PUBLISHED.len() + 1] = {
        let mut list = [Action::Draw(Self::Collection); Self::PUBLISHED.len() + 1];
        let mut i = 0;
        while i < Self::PUBLISHED.len() {
            let action = Self::PUBLISHED[i];
            list[i] = if matches!(action, Action::Draw(Self::Condition)) {
                Action::Draw(Self::DataState)
            } else {
                action
            };
            i += 1;
        }
        list
    };
    pub(crate) const CONDITION_HEADER: i32 = 23;
    pub(crate) const fn compact_status(w: i32) -> bool {
        w < 840
    }
    pub(crate) const ROWS: i32 = 20;
    pub(crate) fn message_event(self) -> bool {
        matches!(self, Self::Place(kind) if kind.is_message_event())
    }

    pub(crate) fn placing(self) -> bool {
        matches!(
            self,
            Self::Place(_) | Self::DataObject | Self::DataStore | Self::Annotation
        )
    }
    /// 作図ツールの行高、選択とレーン操作の上端、下部の行高。
    pub(crate) fn palette(h: i32) -> (i32, i32, i32, i32) {
        let available = h - 96 - 28;
        let pitch = ((available - 88) / Self::ROWS).clamp(11, 24);
        let bottom = 96 + pitch * Self::ROWS;
        if h - 28 - bottom >= 148 {
            (pitch, bottom + 24, bottom + 76, 24)
        } else if available >= Self::ROWS * 20 + 148 {
            let pitch = (available - 148) / Self::ROWS;
            (
                pitch,
                120 + pitch * Self::ROWS,
                172 + pitch * Self::ROWS,
                24,
            )
        } else {
            // 作図の下に区切り2本と選択・レーンの4行を確保する。
            let button = ((h - 28 - bottom - 8) / 4).clamp(17, 24);
            (pitch, bottom + 4, bottom + 8 + button, button)
        }
    }
    fn panel_widths(w: i32) -> (i32, i32) {
        if w < 960 {
            (124, 200)
        } else if w < 1280 {
            (144, 216)
        } else {
            (166, 236)
        }
    }
    fn placement(kind: NodeKind, row: impl Fn(i32) -> [i32; 4]) -> [i32; 4] {
        match kind {
            NodeKind::Start => row(1),
            NodeKind::Intermediate(flow_domain::IntermediateEvent::MessageCatch) => row(18),
            NodeKind::CallActivity(_) => row(17),
            NodeKind::BusinessRuleTask
            | NodeKind::ScriptTask
            | NodeKind::EventBased
            | NodeKind::Boundary(_)
            | NodeKind::Intermediate(_)
            | NodeKind::SignalStart
            | NodeKind::MessageStart
            | NodeKind::ConditionalStart
            | NodeKind::TimerStart
            | NodeKind::SignalEnd
            | NodeKind::MessageEnd
            | NodeKind::ErrorEnd
            | NodeKind::EscalationEnd
            | NodeKind::TerminateEnd => [0; 4],
            NodeKind::Task => row(2),
            NodeKind::UserTask => row(3),
            NodeKind::ServiceTask => row(4),
            NodeKind::ManualTask => row(5),
            NodeKind::SendTask => row(6),
            NodeKind::ReceiveTask => row(7),
            NodeKind::Exclusive => row(8),
            NodeKind::Parallel => row(9),
            NodeKind::Inclusive => row(10),
            NodeKind::End => row(11),
            NodeKind::Pool => row(12),
            NodeKind::SubProcess => row(13),
        }
    }
    fn condition_area(right: i32, side: i32, extra: i32) -> [i32; 4] {
        [
            right,
            289 - Self::CONDITION_HEADER,
            side - 24,
            26 + extra + Self::CONDITION_HEADER,
        ]
    }
    pub(crate) fn bounds(self, w: i32, h: i32) -> [i32; 4] {
        let (left, side) = Self::panel_widths(w);
        let (pitch, select, lanes, button) = Self::palette(h);
        let row = |i| [4, 96 + pitch * i, left - 8, pitch];
        let right = w - side + 12;
        let grid = w - if Self::compact_status(w) { 142 } else { 306 };
        let extra = (h - 452).clamp(0, 36);
        match self {
            Self::Open => [324, 4, 44, 26],
            Self::Save => [370, 4, 52, 26],
            Self::SaveAs => [424, 4, 88, 26],
            Self::Library => [334, 40, 70, 24],
            Self::Guide(tool) => tool.bounds(w, h),
            Self::Book(tool) => tool.bounds(w, h),
            Self::Print => [406, 40, 72, 24],
            Self::New => [10, 40, 88, 24],
            Self::Undo => [110, 40, 64, 24],
            Self::Redo => [178, 40, 80, 24],
            Self::Delete => [266, 40, 64, 24],
            Self::Review => [w - 166, 4, 74, 24],
            Self::ZoomOut => [w - 202, 40, 30, 24],
            Self::ZoomIn => [w - 108, 40, 30, 24],
            Self::Spacing => [grid - 84, h - 25, 80, 22],
            Self::Language => [left - 45, 70, 40, 22],
            Self::Choose(lang) => lang.bounds(w, h),
            Self::Grid => [grid, h - 25, 134, 22],
            Self::Fit => [w - 74, 40, 62, 24],
            Self::Select => row(0),
            Self::Place(kind) => Self::placement(kind, row),
            Self::DataObject => row(14),
            Self::DataStore => row(15),
            Self::Annotation => row(16),
            Self::Events => row(18),
            Self::Connect => row(19),
            Self::Previous => [8, select, left / 2 - 10, button],
            Self::Next => [left / 2 + 2, select, left / 2 - 10, button],
            Self::AddLane => [8, lanes, left - 16, button],
            Self::LaneUp => [8, lanes + button, left / 2 - 10, button],
            Self::LaneDown => [left / 2 + 2, lanes + button, left / 2 - 10, button],
            Self::Align => [8, lanes + 2 * button, left - 16, button],
            Self::DefaultFlow if h < 452 => [right, 319, side - 24, 22],
            Self::Straighten if h < 452 => [right, 343, side - 24, 22],
            Self::Straighten => [right, 363 + extra, side - 24, 26],
            Self::LinkFlow if h < 452 => [right, 367, side - 24, 22],
            Self::LinkFlow => [right, 395 + extra, side - 24, 26],
            Self::Message | Self::CallTarget | Self::Associate | Self::LinkName => {
                [right, 292, side - 24, 28]
            }
            Self::CallPage | Self::VisitLink => [right, 327, side - 24, 28],
            Self::JoinLink => [right, 362, side - 24, 28],
            Self::Name => [right, 125, side - 24, 26],
            Self::DataState => [right, 289, side - 24, 26],
            Self::Collection | Self::StoreTarget => [right, 335, side - 24, 26],
            Self::NewStore | Self::Definition => [right, 364, side - 24, 26],
            Self::Items => [w - 92, 69, 82, 24],
            Self::ManageStores => [w - 194, 69, 96, 24],
            Self::Parameters => [right, 298, side - 24, 28],
            Self::Condition => Self::condition_area(right, side, extra),
            Self::DefaultFlow | Self::ToggleSub => [right, 326 + extra, side - 24, 26],
            Self::Canvas => [left, 68, w - left - side, h - 96],
        }
    }
    pub(crate) fn label(self, t: &'static crate::canvas_text::CanvasText) -> &'static str {
        match self {
            Self::Language => &t.tag[..2],
            Self::Choose(lang) => lang.text().name,
            Self::New => t.create,
            Self::Open => t.open,
            Self::Save => t.save,
            Self::SaveAs => t.save_as,
            Self::Print => t.print,
            Self::Library => t.library,
            Self::Guide(tool) => tool.label(),
            Self::Book(tool) => tool.label(),
            Self::Review => t.compare,
            Self::Undo => t.undo,
            Self::Redo => t.redo,
            Self::Delete => t.delete,
            Self::ZoomIn => "＋",
            Self::ZoomOut => "−",
            Self::Fit => t.fit,
            Self::Grid => t.grid_title,
            Self::Spacing => t.spacing,
            Self::Select => t.select,
            Self::Place(kind) => kind_label(kind, t),
            Self::DataObject => t.data_object,
            Self::DataStore => t.data_store,
            Self::Connect => t.connect,
            Self::Annotation => t.annotation,
            Self::Associate => t.associate,
            Self::Previous => t.previous,
            Self::Next => t.next,
            Self::AddLane => t.add_lane,
            Self::LaneUp => t.up,
            Self::LaneDown => t.down,
            Self::Align => t.align,
            Self::Items => "データ型 Y",
            Self::Events => "メッセージ ▸ H",
            Self::Message => "メッセージの割当",
            Self::CallTarget => "呼出先",
            Self::CallPage => "図を開く",
            Self::LinkFlow => t.pair_split,
            Self::VisitLink => t.pair_visit,
            Self::LinkName => t.pair_name,
            Self::JoinLink => t.pair_join,
            Self::Straighten => t.straighten,
            Self::Name => t.rename,
            Self::DataState => t.data_state,
            Self::Collection => t.data_definition,
            Self::StoreTarget => t.store_target,
            Self::NewStore => t.new_store,
            Self::Definition => t.object_title,
            Self::ManageStores => t.stores,
            Self::Parameters => t.io,
            Self::Condition => t.condition,
            Self::DefaultFlow => t.default_flow,
            Self::ToggleSub => t.toggle_sub,
            Self::Canvas => t.canvas,
        }
    }
}
pub(crate) fn node_kind_label(
    node: &flow_domain::FlowNode,
    t: &'static crate::canvas_text::CanvasText,
) -> &'static str {
    if node.internal_pool() {
        t.internal_pool
    } else {
        kind_label(node.kind(), t)
    }
}

pub(crate) fn kind_label(
    kind: NodeKind,
    t: &'static crate::canvas_text::CanvasText,
) -> &'static str {
    match kind {
        NodeKind::Start => t.start,
        NodeKind::ConditionalStart => t.conditional[0],
        NodeKind::TimerStart => t.timer_start,
        NodeKind::SignalStart => t.signal[0],
        NodeKind::ErrorEnd => t.error_event[0],
        NodeKind::SignalEnd => t.signal[1],
        NodeKind::MessageStart => t.message_start,
        NodeKind::MessageEnd => t.message_end,
        NodeKind::EscalationEnd => t.escalation_end,
        NodeKind::TerminateEnd => t.terminate_end,
        NodeKind::Boundary(event) => {
            use flow_domain::BoundaryEvent as B;
            match event {
                B::Unknown => t.boundary[0],
                B::Message => t.boundary[1],
                B::Conditional => t.conditional[1],
                B::Timer => t.boundary[2],
                B::Error => t.error_event[1],
                B::Signal => t.signal[2],
                B::Escalation => t.boundary[3],
            }
        }
        NodeKind::Intermediate(event) => {
            use flow_domain::IntermediateEvent as Event;
            match event {
                Event::Catch => t.intermediate[0],
                Event::Throw => t.intermediate[1],
                Event::LinkCatch => t.link_event[0],
                Event::LinkThrow => t.link_event[1],
                Event::ConditionalCatch => t.conditional[2],
                Event::TimerCatch => t.timer_catch,
                Event::SignalCatch => t.signal[3],
                Event::SignalThrow => t.signal[4],
                Event::MessageCatch => t.intermediate[2],
                Event::EscalationThrow => t.escalation_throw,
                Event::MessageThrow => t.intermediate[3],
            }
        }
        NodeKind::End => t.end,
        NodeKind::Pool => t.pool,
        NodeKind::CallActivity(_) => t.call_activity,
        NodeKind::SubProcess => t.subprocess,
        NodeKind::Task => t.task,
        NodeKind::UserTask => t.user_task,
        NodeKind::ServiceTask => t.service_task,
        NodeKind::ManualTask => t.manual_task,
        NodeKind::BusinessRuleTask => t.business_rule_task,
        NodeKind::ScriptTask => t.script_task,
        NodeKind::ReceiveTask => t.receive_task,
        NodeKind::SendTask => t.send_task,
        NodeKind::Exclusive => t.exclusive,
        NodeKind::EventBased => t.event_based,
        NodeKind::Inclusive => t.inclusive,
        NodeKind::Parallel => t.parallel,
    }
}

#[test]
fn parallel_tool_hits_only_its_own_row() {
    for (w, h) in [
        (680, 420),
        (680, 435),
        (680, 437),
        (680, 452),
        (960, 571),
        (960, 572),
        (1280, 632),
        (680, 436),
        (839, 461),
        (840, 462),
        (959, 488),
        (960, 489),
        (1280, 800),
    ] {
        let mut bottom = 96;
        for tool in [
            Tool::Select,
            Tool::Place(NodeKind::Start),
            Tool::Place(NodeKind::Task),
            Tool::Place(NodeKind::UserTask),
            Tool::Place(NodeKind::ServiceTask),
            Tool::Place(NodeKind::ManualTask),
            Tool::Place(NodeKind::SendTask),
            Tool::Place(NodeKind::ReceiveTask),
            Tool::Place(NodeKind::Exclusive),
            Tool::Place(NodeKind::Parallel),
            Tool::Place(NodeKind::Inclusive),
            Tool::Place(NodeKind::End),
            Tool::Place(NodeKind::Pool),
            Tool::Place(NodeKind::SubProcess),
            Tool::DataObject,
            Tool::DataStore,
            Tool::Annotation,
            Tool::CALL,
            Tool::Events,
            Tool::Connect,
            Tool::Previous,
            Tool::AddLane,
            Tool::LaneUp,
            Tool::Align,
        ] {
            let [x, y, width, height] = tool.bounds(w, h);
            assert!(y >= bottom);
            bottom = y + height;
            for point in [(x, y), (x + width - 1, bottom - 1)] {
                assert!(Action::find(&Tool::ACTIONS, w, h, point) == Some(Action::Draw(tool)));
            }
        }
        assert!(bottom <= h - 28);
    }
}

#[test]
fn file_buttons_fit_the_longest_localized_commands() {
    for w in [680, 840, 960, 1280] {
        let mut end = 320;
        for (tool, minimum) in [
            (Tool::Open, 40),
            (Tool::Save, 47),
            (Tool::SaveAs, 83),
            (Tool::Review, 68),
        ] {
            let [x, y, width, height] = tool.bounds(w, 420);
            assert!(width >= minimum + 4 && x >= end + 2);
            for p in [(x, y), (x + width - 1, y + height - 1)] {
                assert!(Action::find(&Tool::ACTIONS, w, 420, p) == Some(Action::Draw(tool)));
            }
            end = x + width;
        }
        assert!(end <= w - 92);
    }
}

#[test]
fn lane_controls_stay_above_the_status_bar() {
    for w in [680, 960, 1280] {
        for tool in [
            Tool::AddLane,
            Tool::LaneUp,
            Tool::LaneDown,
            Tool::Align,
            Tool::Straighten,
        ] {
            let [x, y, width, height] = tool.bounds(w, 420);
            assert!(y + height <= 420 - 28);
            assert!(
                Action::find(&Tool::ACTIONS, w, 420, (x + width / 2, y + height / 2))
                    == Some(Action::Draw(tool))
            );
        }
    }
}

#[test]
fn condition_and_route_controls_share_the_available_height() {
    for (w, h) in [(680, 420), (800, 448), (960, 474), (1280, 720)] {
        let mut top = 266;
        let [x, _, width, _] = Tool::Condition.bounds(w, h);
        assert!(
            Action::find(&Tool::ACTIONS, w, h, (x + width - 20, 276))
                == Some(Action::Draw(Tool::Condition))
        );
        for tool in [Tool::Condition, Tool::DefaultFlow, Tool::Straighten] {
            let [x, y, width, height] = tool.bounds(w, h);
            assert!(y >= top && y + height <= h - 28);
            assert!(
                Action::find(&Tool::ACTIONS, w, h, (x + width / 2, y + height - 1))
                    == Some(Action::Draw(tool))
            );
            top = y + height;
        }
    }
}

#[test]
fn grid_toggle_stays_in_the_status_bar() {
    for (w, h) in [
        (680, 420),
        (839, 420),
        (840, 420),
        (950, 540),
        (960, 540),
        (1280, 720),
    ] {
        let [x, y, width, height] = Tool::Grid.bounds(w, h);
        assert_eq!([width, height], [134, 22]);
        assert_eq!(x + width, if w < 840 { w - 8 } else { w - 172 });
        assert!(x >= w - 312 && y >= h - 28 && y + height <= h);
        for point in [(x, y), (x + width - 1, y + height - 1)] {
            assert!(Action::find(&Tool::ACTIONS, w, h, point) == Some(Action::Draw(Tool::Grid)));
        }
    }
}

#[test]
fn grid_spacing_has_its_own_target_beside_the_toggle() {
    for (w, h) in [(680, 420), (959, 540), (960, 540), (1280, 720)] {
        let [x, y, a, b] = Tool::Spacing.bounds(w, h);
        assert!(x >= w - 396 && x + a < Tool::Grid.bounds(w, h)[0]);
        for point in [(x, y), (x + a - 1, y + b - 1)] {
            assert!(Action::find(&Tool::ACTIONS, w, h, point) == Some(Action::Draw(Tool::Spacing)));
        }
    }
}
