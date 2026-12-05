//! The Python breakage rules: Griffe's breakage kinds (`griffe/_internal/diff.py`) read from the
//! IR. Each rule is one struct in one file, named after its id, and keeps the id, severity and
//! breaking set of `src/ir/rules/breaking/python.txt`. The two attribute kinds of the Cozo rules
//! (ATTRIBUTE_CHANGED_TYPE, ATTRIBUTE_CHANGED_VALUE) are not here: Griffe never yields them and
//! `Severity` has no non-breaking level to report them at. Each rule is a `Compare` of the shared
//! rules core; the facts only the Python rules read live in `facts`.

mod facts;
mod prelude;

pub mod attribute_final_added;
pub mod attribute_type_changed;
pub mod class_final_added;
pub mod enum_member_value_changed;
pub mod interface_member_added;
pub mod member_static_added;
pub mod member_static_removed;
pub mod method_abstract_added;
pub mod method_final_added;
pub mod object_declaration_removed;
pub mod object_kind_changed;
pub mod parameter_declaration_removed;
pub mod parameter_default_changed;
pub mod parameter_kind_changed;
pub mod parameter_order_changed;
pub mod parameter_required_added;
pub mod parameter_required_changed;
pub mod parameter_type_changed;
pub mod property_readonly_added;
pub mod return_type_changed;
pub mod type_supertype_removed;

use crate::ir::rule::Rule;

/// The Python rules, in the order `breaking.txt` lists them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(object_declaration_removed::ObjectDeclarationRemoved),
        Box::new(object_kind_changed::ObjectKindChanged),
        Box::new(type_supertype_removed::TypeSupertypeRemoved),
        Box::new(parameter_declaration_removed::ParameterDeclarationRemoved),
        Box::new(parameter_order_changed::ParameterOrderChanged),
        Box::new(parameter_kind_changed::ParameterKindChanged),
        Box::new(parameter_required_changed::ParameterRequiredChanged),
        Box::new(parameter_default_changed::ParameterDefaultChanged),
        Box::new(parameter_required_added::ParameterRequiredAdded),
        Box::new(parameter_type_changed::ParameterTypeChanged),
        Box::new(return_type_changed::ReturnTypeChanged),
        Box::new(member_static_added::MemberStaticAdded),
        Box::new(member_static_removed::MemberStaticRemoved),
        Box::new(interface_member_added::InterfaceMemberAdded),
        Box::new(attribute_type_changed::AttributeTypeChanged),
        Box::new(method_abstract_added::MethodAbstractAdded),
        Box::new(attribute_final_added::AttributeFinalAdded),
        Box::new(property_readonly_added::PropertyReadonlyAdded),
        Box::new(enum_member_value_changed::EnumMemberValueChanged),
        Box::new(class_final_added::ClassFinalAdded),
        Box::new(method_final_added::MethodFinalAdded),
    ]
}
