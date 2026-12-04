//! The TypeScript breaking-change rules over the IR. Members are matched by path, `parent.name`
//! with a root member written `.name`, not by qualified name, so a changed signature is not a
//! removal.

pub mod abstracts;
pub mod bases;
mod facts;
mod group;
mod hit;
pub mod interfaces;
mod macros;
mod member;
mod member_load;
mod pairs;
pub mod parameter_defaults;
pub mod parameter_types;
pub mod parameters;
pub mod properties;
pub mod removal;
pub mod returns;
mod side;
mod side_query;
pub mod statics;
mod typing;
pub mod values;
pub mod visibility;

use crate::ir::rule::Rule;
use abstracts::{ClassBecameAbstract, MethodBecameAbstract};
use bases::ClassRemovedBase;
use interfaces::InterfaceMemberAdded;
use parameter_defaults::{ParameterChangedDefault, ParameterChangedKind};
use parameter_types::ParameterChangedType;
use parameters::{ParameterAddedRequired, ParameterChangedRequired, ParameterRemoved};
use properties::{PropertyOptionalToRequired, PropertyTypeChanged, ReadonlyAdded};
use removal::{ObjectChangedKind, ObjectRemoved};
use returns::ReturnChangedType;
use statics::{MemberBecameInstance, MemberBecameStatic};
use values::ConstantValueChanged;
use visibility::ObjectVisibilityNarrowed;

/// The TypeScript rules, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectRemoved),
        Box::new(ObjectChangedKind),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ClassRemovedBase),
        Box::new(ParameterRemoved),
        Box::new(ParameterAddedRequired),
        Box::new(ParameterChangedRequired),
        Box::new(ParameterChangedType),
        Box::new(ReturnChangedType),
        Box::new(ReadonlyAdded),
        Box::new(PropertyOptionalToRequired),
        Box::new(ClassBecameAbstract),
        Box::new(MethodBecameAbstract),
        Box::new(MemberBecameStatic),
        Box::new(MemberBecameInstance),
        Box::new(InterfaceMemberAdded),
        Box::new(ConstantValueChanged),
        Box::new(ParameterChangedDefault),
        Box::new(ParameterChangedKind),
        Box::new(PropertyTypeChanged),
    ]
}
