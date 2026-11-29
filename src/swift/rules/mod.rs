//! The Swift breaking-change rules, in the order they run. They compare the public API of two
//! snapshots: a symbol is public API when it is public and every ancestor is public too, which is
//! what SwiftPM's diagnose counts. Each rule owns one breaking kind from `breaking/swift.txt`.

mod conformance;
mod enum_case;
mod facts;
mod finality;
mod helpers;
mod kind;
mod load;
mod params_default;
mod params_passing;
mod params_shape;
mod params_type;
mod protocol;
mod public;
mod public_set;
mod raw_value;
mod readonly;
mod removal;
mod return_type;
mod static_member;
mod type_param;
mod types;
mod visibility;

use crate::ir::rule::Rule;
use conformance::ConformanceRemoved;
use enum_case::EnumCaseAdded;
use finality::{ClassBecameFinal, MemberBecameFinal};
use kind::ObjectChangedKind;
use params_default::ParameterChangedDefault;
use params_passing::{ParameterChangedByReference, ParameterChangedKind};
use params_shape::{ParameterAddedRequired, ParameterRemoved};
use params_type::{ParameterChangedRequired, ParameterChangedType};
use protocol::ProtocolRequirementAdded;
use raw_value::ConstantValueChanged;
use readonly::PropertyBecameReadonly;
use removal::PublicObjectRemoved;
use return_type::ReturnChangedType;
use static_member::{MemberBecameInstance, MemberBecameStatic};
use type_param::TypeParameterConstraintAdded;
use types::TypeChanged;
use visibility::ObjectVisibilityNarrowed;

/// The rules of the Swift language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(PublicObjectRemoved),
        Box::new(ObjectChangedKind),
        Box::new(TypeChanged),
        Box::new(ReturnChangedType),
        Box::new(ParameterChangedType),
        Box::new(ParameterChangedRequired),
        Box::new(ConformanceRemoved),
        Box::new(EnumCaseAdded),
        Box::new(ClassBecameFinal),
        Box::new(MemberBecameFinal),
        Box::new(MemberBecameStatic),
        Box::new(MemberBecameInstance),
        Box::new(PropertyBecameReadonly),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ProtocolRequirementAdded),
        Box::new(TypeParameterConstraintAdded),
        Box::new(ConstantValueChanged),
        Box::new(ParameterRemoved),
        Box::new(ParameterAddedRequired),
        Box::new(ParameterChangedDefault),
        Box::new(ParameterChangedKind),
        Box::new(ParameterChangedByReference),
    ]
}
