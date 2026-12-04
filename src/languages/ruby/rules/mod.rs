//! The Ruby breaking-change rules: the members, parameters and types a Ruby caller depends on.

mod ancestry;
mod constant_value;
mod finding;
mod member_scope;
mod object_removed;
mod param_diff;
mod param_types;
mod parameter_default;
mod parameter_kind;
mod parameter_removed;
mod parameter_required;
mod parameter_type;
mod params;
mod property_readonly;
mod property_type;
mod required_parameter;
mod return_text;
mod return_type;
mod scope;
mod superclass;
mod symbols;
mod type_kind;
mod visibility;

use crate::ir::rule::Rule;
use constant_value::ConstantValueChanged;
use member_scope::{MemberBecameInstance, MemberBecameStatic};
use object_removed::RubyObjectRemoved;
use parameter_default::ParameterChangedDefault;
use parameter_kind::ParameterChangedKind;
use parameter_removed::ParameterRemoved;
use parameter_required::ParameterBecameRequired;
use parameter_type::ParameterTypeChanged;
use property_readonly::PropertyBecameReadonly;
use property_type::PropertyTypeChanged;
use required_parameter::RequiredParameterAdded;
use return_type::ReturnChangedType;
use superclass::SuperclassChanged;
use type_kind::TypeKindChanged;
use visibility::VisibilityNarrowed;

/// The rules Ruby runs, in order.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(RubyObjectRemoved),
        Box::new(VisibilityNarrowed),
        Box::new(TypeKindChanged),
        Box::new(SuperclassChanged),
        Box::new(ParameterRemoved),
        Box::new(RequiredParameterAdded),
        Box::new(ParameterTypeChanged),
        Box::new(PropertyBecameReadonly),
        Box::new(MemberBecameStatic),
        Box::new(MemberBecameInstance),
        Box::new(ConstantValueChanged),
        Box::new(ParameterChangedDefault),
        Box::new(ParameterBecameRequired),
        Box::new(ParameterChangedKind),
        Box::new(ReturnChangedType),
        Box::new(PropertyTypeChanged),
    ]
}
