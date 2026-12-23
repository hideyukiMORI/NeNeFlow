#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
mod activity_loop;
mod loop_kind;
mod loop_marker;
pub use activity_loop::ActivityLoop;
pub use loop_kind::LoopKind;
pub use loop_marker::LoopMarker;
mod attachment;
mod call_kind;
mod call_target;
mod message_target;
pub use call_kind::CallKind;
pub use call_target::CallTarget;
pub use message_target::MessageTarget;
mod boundary_event;
pub use attachment::Attachment;
pub use boundary_event::BoundaryEvent;
mod data_connection;
mod data_item;
mod data_link;
mod data_placement;
mod data_property;
mod data_state;
mod object_field;
pub use data_state::DataState;
mod store_attributes;
mod store_field;
pub use store_attributes::StoreAttributes;
pub use store_field::StoreField;
mod boundary_change;
mod io_parameter;
mod io_set;
mod io_set_change;
mod io_set_target;
mod io_specification;
pub use boundary_change::BoundaryChange;
mod item_change;
pub use item_change::ItemChange;
mod item_slot;
pub use item_slot::ItemSlot;
mod item_kind;
mod parameter_change;
pub use data_property::DataProperty;
pub use io_parameter::IoParameter;
pub use io_set::IoSet;
pub use io_set_change::IoSetChange;
pub use io_set_target::IoSetTarget;
pub use io_specification::IoSpecification;
pub use item_kind::ItemKind;
pub use parameter_change::ParameterChange;
mod data_target;
pub use data_connection::DataConnection;
pub use data_item::DataItem;
pub use data_link::DataLink;
pub use data_placement::DataPlacement;
pub use data_target::DataTarget;
pub use object_field::ObjectField;
mod category;
mod definition_value;
mod root_definition;
pub use category::Category;
pub use definition_value::DefinitionValue;
pub use root_definition::RootDefinition;
mod collaboration_scope;
pub use collaboration_scope::CollaborationScope;
mod annotation_edit;
pub use annotation_edit::AnnotationEdit;
mod artifact;
pub use artifact::Artifact;
mod model_item;
pub use model_item::ModelItem;
mod plane_item;
pub use plane_item::PlaneItem;
mod documentation;
pub use documentation::Documentation;
mod declaration;
mod participant;
pub use declaration::Declaration;
pub use participant::Participant;
mod gateway_direction;
pub use gateway_direction::GatewayDirection;
mod label;
pub use label::Label;
mod diagram_info;
pub use diagram_info::DiagramInfo;
mod label_position;
pub use label_position::LabelPosition;
mod label_style;
pub use label_style::LabelStyle;
mod lane_parent;
pub use lane_parent::LaneParent;
mod lane;
pub use lane::Lane;
mod business;
mod check_record;
mod day;
mod maintenance;
mod maintenance_change;
pub use check_record::CheckRecord;
pub use day::Day;
pub use maintenance::Maintenance;
pub use maintenance_change::MaintenanceChange;
mod guide;
mod guide_change;
pub use guide::{Guide, GuideKey};
pub use guide_change::GuideChange;
mod business_id;
mod edition;
mod revision;
mod revision_id;
pub use business::Business;
pub use business_id::BusinessId;
pub use edition::Edition;
pub use revision::Revision;
pub use revision_id::RevisionId;
mod bounds;
mod branch_role;
mod comparison_limits;
mod condition;
mod definitions;
pub use bounds::Bounds;
pub use comparison_limits::ComparisonLimits;
pub use definitions::Definitions;
mod diagram_rejection;
pub use diagram_rejection::DiagramRejection;
mod duplicate_id;
pub use duplicate_id::DuplicateId;
mod edge_layout;
mod edit;
pub use edit::Edit;
mod element_id;
mod layout_rejection;
mod waypoint;
pub use edge_layout::EdgeLayout;
pub use layout_rejection::LayoutRejection;
pub use waypoint::Waypoint;
mod event_expression;
mod event_expression_kind;
mod event_starts;
mod flow_node;
mod flow_source;
mod intermediate_event;
mod message_direction;
mod node_kind;
mod script;
mod subprocess_trigger;
pub use branch_role::BranchRole;
pub use event_expression::EventExpression;
pub use event_expression_kind::EventExpressionKind;
pub use event_starts::EventStarts;
pub use flow_node::FlowNode;
pub use flow_source::FlowSource;
pub use intermediate_event::IntermediateEvent;
pub use message_direction::MessageDirection;
pub use node_kind::NodeKind;
pub use subprocess_trigger::SubprocessTrigger;
mod execution_flag;
mod expression;
mod invalid_id;
pub use invalid_id::InvalidId;
mod process;
mod sequence_flow;

pub use condition::Condition;
pub use element_id::ElementId;
pub use execution_flag::ExecutionFlag;
pub use expression::Expression;
pub use process::Process;
pub use sequence_flow::SequenceFlow;

/// 対応が確定した一本の順序フローについて、条件と経路図形を別々に比較する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeSet {
    Unchanged,
    ConditionOnly,
    LayoutOnly,
    ConditionAndLayout,
}

impl ChangeSet {
    pub fn compare<L: Eq>(old: Condition<'_>, new: Condition<'_>, before: &L, after: &L) -> Self {
        match (old != new, before != after) {
            (false, false) => Self::Unchanged,
            (true, false) => Self::ConditionOnly,
            (false, true) => Self::LayoutOnly,
            (true, true) => Self::ConditionAndLayout,
        }
    }
}
