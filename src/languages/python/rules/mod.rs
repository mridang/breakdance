//! The Python breakage rules: Griffe's breakage kinds (`griffe/_internal/diff.py`) read from the
//! IR. Each rule is one struct in one file, named after its id, and keeps the id, severity and
//! breaking set of `src/ir/rules/breaking/python.txt`. The two attribute kinds of the Cozo rules
//! (ATTRIBUTE_CHANGED_TYPE, ATTRIBUTE_CHANGED_VALUE) are not here: Griffe never yields them and
//! `Severity` has no non-breaking level to report them at.

mod facts;

/// INTERFACE_MEMBER_ADDED.
pub mod interface_member_added;
/// MEMBER_STATIC_ADDED.
pub mod member_static_added;
/// MEMBER_STATIC_REMOVED.
pub mod member_static_removed;
/// OBJECT_DECLARATION_REMOVED.
pub mod object_declaration_removed;
/// OBJECT_KIND_CHANGED.
pub mod object_kind_changed;
/// PARAMETER_DECLARATION_REMOVED.
pub mod parameter_declaration_removed;
/// PARAMETER_DEFAULT_CHANGED.
pub mod parameter_default_changed;
/// PARAMETER_KIND_CHANGED.
pub mod parameter_kind_changed;
/// PARAMETER_ORDER_CHANGED.
pub mod parameter_order_changed;
/// PARAMETER_REQUIRED_ADDED.
pub mod parameter_required_added;
/// PARAMETER_REQUIRED_CHANGED.
pub mod parameter_required_changed;
/// PARAMETER_TYPE_CHANGED.
pub mod parameter_type_changed;
/// RETURN_TYPE_CHANGED.
pub mod return_type_changed;
/// TYPE_SUPERTYPE_REMOVED.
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
    ]
}
