//! The Ruby breaking-change rules: the members, parameters and types a Ruby caller depends on.

mod ancestry;
mod class_superclass_changed;
mod constant_value_changed;
mod finding;
mod member_static_added;
mod member_static_removed;
mod object_declaration_removed;
mod object_kind_changed;
mod object_visibility_narrowed;
mod param_diff;
mod param_types;
mod parameter_declaration_removed;
mod parameter_default_changed;
mod parameter_kind_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod params;
mod property_readonly_added;
mod property_type_changed;
mod return_text;
mod return_type_changed;
mod scope;
mod symbols;

use crate::ir::rule::Rule;
use class_superclass_changed::ClassSuperclassChanged;
use constant_value_changed::ConstantValueChanged;
use member_static_added::MemberStaticAdded;
use member_static_removed::MemberStaticRemoved;
use object_declaration_removed::ObjectDeclarationRemoved;
use object_kind_changed::ObjectKindChanged;
use object_visibility_narrowed::ObjectVisibilityNarrowed;
use parameter_declaration_removed::ParameterDeclarationRemoved;
use parameter_default_changed::ParameterDefaultChanged;
use parameter_kind_changed::ParameterKindChanged;
use parameter_required_added::ParameterRequiredAdded;
use parameter_required_changed::ParameterRequiredChanged;
use parameter_type_changed::ParameterTypeChanged;
use property_readonly_added::PropertyReadonlyAdded;
use property_type_changed::PropertyTypeChanged;
use return_type_changed::ReturnTypeChanged;

/// The rules Ruby runs, in order.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectDeclarationRemoved),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ObjectKindChanged),
        Box::new(ClassSuperclassChanged),
        Box::new(ParameterDeclarationRemoved),
        Box::new(ParameterRequiredAdded),
        Box::new(ParameterTypeChanged),
        Box::new(PropertyReadonlyAdded),
        Box::new(MemberStaticAdded),
        Box::new(MemberStaticRemoved),
        Box::new(ConstantValueChanged),
        Box::new(ParameterDefaultChanged),
        Box::new(ParameterRequiredChanged),
        Box::new(ParameterKindChanged),
        Box::new(ReturnTypeChanged),
        Box::new(PropertyTypeChanged),
    ]
}
