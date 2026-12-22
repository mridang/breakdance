//! The Dart breaking-change rules: one struct per rule, one file per struct. Each rule is a
//! `Compare` of the shared rules core, which loads both snapshots and pairs their symbols by
//! qualified name. The facts only the Dart rules read live in `facts`.

mod abstract_class_member_added;
mod class_abstract_added;
mod class_final_added;
mod class_sealed_added;
mod constant_value_changed;
mod enum_constant_arguments_changed;
mod facts;
mod field_final_added;
mod field_kind_changed;
mod field_type_changed;
mod interface_member_added;
mod internal_marked;
mod member_became_abstract;
mod member_static_added;
mod member_static_removed;
mod mixin_constraint_added;
mod named_parameter_renamed;
mod object_declaration_removed;
mod object_kind_changed;
mod object_visibility_narrowed;
mod parameter_declaration_removed;
mod parameter_default_changed;
mod parameter_kind_changed;
mod parameter_order_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod prelude;
mod return_type_changed;
mod type_supertype_removed;
mod use_result_added;

/// The complete comparison's reading of Dart: which removed members every Dart class still has.
pub(crate) mod coverage;

use crate::ir::rule::Rule;

pub use facts::TypeText;

/// The Dart rules, in the order `ir check` runs them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(object_declaration_removed::ObjectDeclarationRemoved),
        Box::new(type_supertype_removed::TypeSupertypeRemoved),
        Box::new(mixin_constraint_added::MixinConstraintAdded),
        Box::new(parameter_declaration_removed::ParameterDeclarationRemoved),
        Box::new(parameter_required_added::ParameterRequiredAdded),
        Box::new(parameter_required_changed::ParameterRequiredChanged),
        Box::new(parameter_kind_changed::ParameterKindChanged),
        Box::new(parameter_order_changed::ParameterOrderChanged),
        Box::new(parameter_type_changed::ParameterTypeChanged),
        Box::new(return_type_changed::ReturnTypeChanged),
        Box::new(field_type_changed::FieldTypeChanged),
        Box::new(field_final_added::FieldFinalAdded),
        Box::new(member_static_added::MemberStaticAdded),
        Box::new(member_static_removed::MemberStaticRemoved),
        Box::new(class_abstract_added::ClassAbstractAdded),
        Box::new(field_kind_changed::FieldKindChanged),
        Box::new(interface_member_added::InterfaceMemberAdded),
        Box::new(abstract_class_member_added::AbstractClassMemberAdded),
        Box::new(class_final_added::ClassFinalAdded),
        Box::new(class_sealed_added::ClassSealedAdded),
        Box::new(object_kind_changed::ObjectKindChanged),
        Box::new(object_visibility_narrowed::ObjectVisibilityNarrowed),
        Box::new(constant_value_changed::ConstantValueChanged),
        Box::new(parameter_default_changed::ParameterDefaultChanged),
        Box::new(named_parameter_renamed::NamedParameterRenamed),
        Box::new(member_became_abstract::MemberBecameAbstract),
        Box::new(internal_marked::InternalMarked),
        Box::new(use_result_added::UseResultAdded),
        Box::new(enum_constant_arguments_changed::EnumConstantArgumentsChanged),
    ]
}
