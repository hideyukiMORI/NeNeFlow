use crate::{ElementId, Expression, NodeKind, Waypoint};

/// 一回の確定に対応する編集意図。座標はすべて文書単位。
#[derive(Debug)]
pub enum Edit<'a> {
    StartCommunication,
    Item(crate::ItemChange<'a>),
    SetMessage {
        node: &'a ElementId,
        target: crate::MessageTarget<'a>,
    },
    Boundary(crate::BoundaryChange<'a>),
    RemoveMessage(&'a ElementId),
    OnPage(&'a ElementId, alloc::boxed::Box<Self>),
    PlaceCall {
        target: crate::CallTarget<'a>,
        x: f64,
        y: f64,
    },
    AssignCall {
        id: &'a ElementId,
        target: crate::CallTarget<'a>,
    },
    Annotation(crate::AnnotationEdit<'a>),
    LinkFlow {
        flow: &'a ElementId,
        name: &'a str,
    },
    RenameLink {
        id: &'a ElementId,
        name: &'a str,
    },
    JoinLink(&'a ElementId),
    ConnectData(crate::DataConnection<'a>),
    ReconnectData {
        id: &'a ElementId,
        target: &'a ElementId,
    },
    RemoveDataLink(&'a ElementId),
    ChangeIoSet(crate::IoSetTarget<'a>, crate::IoSetChange<'a>),
    ChangeParameter {
        task: &'a ElementId,
        id: &'a ElementId,
        change: crate::ParameterChange<'a>,
    },
    AddProperty {
        task: &'a ElementId,
        name: Option<&'a str>,
    },
    AddParameter {
        task: &'a ElementId,
        input: bool,
        name: Option<&'a str>,
    },
    PlaceReference {
        object: &'a ElementId,
        name: Option<&'a str>,
        x: f64,
        y: f64,
    },
    ChangeObject {
        id: &'a ElementId,
        field: crate::ObjectField<'a>,
    },
    PlaceData(crate::DataPlacement<'a>),
    RenameStore {
        id: &'a ElementId,
        name: Option<&'a str>,
    },
    RemoveStore(&'a ElementId),
    SetStoreAttribute {
        id: &'a ElementId,
        field: crate::StoreField<'a>,
    },
    CreateStore {
        id: &'a ElementId,
        name: &'a str,
    },
    AssignStore {
        id: &'a ElementId,
        store: Option<&'a ElementId>,
    },
    PlaceStore {
        name: Option<&'a str>,
        x: f64,
        y: f64,
    },
    SetDataState {
        id: &'a ElementId,
        name: Option<&'a str>,
    },
    SetCollection {
        id: &'a ElementId,
        collection: bool,
    },
    AddLane(&'a str),
    ShiftLane {
        id: &'a ElementId,
        up: bool,
    },
    AlignLane(&'a ElementId),
    Place {
        kind: NodeKind,
        name: Option<&'a str>,
        x: f64,
        y: f64,
    },
    Move {
        id: &'a ElementId,
        x: f64,
        y: f64,
    },
    Rename {
        id: &'a ElementId,
        name: Option<&'a str>,
    },
    ToggleSubProcess(&'a ElementId),
    Remove(&'a ElementId),
    Connect {
        from: &'a ElementId,
        to: &'a ElementId,
    },
    Reconnect {
        id: &'a ElementId,
        from: &'a ElementId,
        to: &'a ElementId,
    },
    SetBends {
        id: &'a ElementId,
        bends: &'a [Waypoint],
    },
    SetCondition {
        id: &'a ElementId,
        expression: Option<Expression>,
    },
    SetDefault {
        gateway: &'a ElementId,
        flow: Option<&'a ElementId>,
    },
    OrderOutgoing {
        gateway: &'a ElementId,
        order: &'a [ElementId],
    },
    Cancel,
}
