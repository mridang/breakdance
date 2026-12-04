//! The Dart breaking-change rules: one struct per rule, one file per struct. Each rule is a
//! `Compare` of the shared rules core, which loads both snapshots and pairs their symbols by
//! qualified name. The facts only the Dart rules read live in `facts`.

mod class_abstract_added;
mod class_final_added;
mod constant_value_changed;
mod facts;
mod field_final_added;
mod field_kind_changed;
mod field_type_changed;
mod interface_member_added;
mod member_static_added;
mod member_static_removed;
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

use crate::ir::rule::Rule;

pub use facts::TypeText;

/// The Dart rules, in the order `ir check` runs them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(object_declaration_removed::ObjectDeclarationRemoved),
        Box::new(type_supertype_removed::TypeSupertypeRemoved),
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
        Box::new(class_final_added::ClassFinalAdded),
        Box::new(object_kind_changed::ObjectKindChanged),
        Box::new(object_visibility_narrowed::ObjectVisibilityNarrowed),
        Box::new(constant_value_changed::ConstantValueChanged),
        Box::new(parameter_default_changed::ParameterDefaultChanged),
    ]
}
