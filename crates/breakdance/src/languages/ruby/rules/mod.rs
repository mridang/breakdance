//! The Ruby breaking-change rules: the members, parameters and types a Ruby caller depends on.

mod class_superclass_changed;
mod constant_value_changed;
pub(crate) mod coverage;
mod facts;
mod internal_marked;
mod member_static_added;
mod member_static_removed;
mod method_now_abstract;
mod mixin_removed;
mod named_parameter_renamed;
mod object_declaration_removed;
mod object_kind_changed;
mod object_visibility_narrowed;
mod parameter_declaration_removed;
mod parameter_default_changed;
mod parameter_kind_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod prelude;
mod property_readonly_added;
mod property_type_changed;
mod return_type_changed;

use crate::ir::rule::Rule;

/// The rules Ruby runs, in order.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(object_declaration_removed::ObjectDeclarationRemoved),
        Box::new(object_visibility_narrowed::ObjectVisibilityNarrowed),
        Box::new(object_kind_changed::ObjectKindChanged),
        Box::new(class_superclass_changed::ClassSuperclassChanged),
        Box::new(mixin_removed::MixinRemoved),
        Box::new(internal_marked::InternalMarked),
        Box::new(parameter_declaration_removed::ParameterDeclarationRemoved),
        Box::new(parameter_required_added::ParameterRequiredAdded),
        Box::new(named_parameter_renamed::NamedParameterRenamed),
        Box::new(parameter_type_changed::ParameterTypeChanged),
        Box::new(property_readonly_added::PropertyReadonlyAdded),
        Box::new(member_static_added::MemberStaticAdded),
        Box::new(member_static_removed::MemberStaticRemoved),
        Box::new(constant_value_changed::ConstantValueChanged),
        Box::new(parameter_default_changed::ParameterDefaultChanged),
        Box::new(parameter_required_changed::ParameterRequiredChanged),
        Box::new(parameter_kind_changed::ParameterKindChanged),
        Box::new(return_type_changed::ReturnTypeChanged),
        Box::new(property_type_changed::PropertyTypeChanged),
        Box::new(method_now_abstract::MethodNowAbstract),
    ]
}
