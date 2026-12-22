//! The Go breaking-change rule set, listed in the order the apidiff rules are reported.

mod constant_value_changed;
pub(crate) mod coverage;
pub(crate) mod function_value_type_changed;
mod interface_method_added;
mod interface_type_set_narrowed;
pub(crate) mod member_type_changed;
pub(crate) mod object_declaration_removed;
mod object_kind_changed;
mod parameter_declaration_removed;
mod parameter_required_added;
mod parameter_type_changed;
mod parameter_variadic_added;
mod promoted_field_ambiguous;
mod return_type_changed;
mod struct_field_added;
mod struct_not_comparable;
mod struct_tag_name_changed;
pub use crate::ir::rules::core::query;
mod type_definition_became_alias;
mod type_interface_removed;
pub(crate) mod type_params;

use crate::ir::rule::Rule;
use constant_value_changed::ConstantValueChanged;
use function_value_type_changed::FunctionValueTypeChanged;
use interface_method_added::InterfaceMethodAdded;
use interface_type_set_narrowed::InterfaceTypeSetNarrowed;
use member_type_changed::MemberTypeChanged;
use object_declaration_removed::ObjectDeclarationRemoved;
use object_kind_changed::ObjectKindChanged;
use parameter_declaration_removed::ParameterDeclarationRemoved;
use parameter_required_added::ParameterRequiredAdded;
use parameter_type_changed::ParameterTypeChanged;
use parameter_variadic_added::ParameterVariadicAdded;
use promoted_field_ambiguous::PromotedFieldAmbiguous;
use return_type_changed::ReturnTypeChanged;
use struct_field_added::StructFieldAdded;
use struct_not_comparable::StructNotComparable;
use struct_tag_name_changed::StructTagNameChanged;
use type_definition_became_alias::TypeDefinitionBecameAlias;
use type_interface_removed::TypeInterfaceRemoved;

/// Returns the Go breaking-change rules, in the order they are checked.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectDeclarationRemoved),
        Box::new(ObjectKindChanged),
        Box::new(MemberTypeChanged),
        Box::new(ConstantValueChanged),
        Box::new(ParameterTypeChanged),
        Box::new(ParameterDeclarationRemoved),
        Box::new(ParameterRequiredAdded),
        Box::new(ParameterVariadicAdded),
        Box::new(ReturnTypeChanged),
        Box::new(FunctionValueTypeChanged),
        Box::new(TypeInterfaceRemoved),
        Box::new(InterfaceMethodAdded),
        Box::new(InterfaceTypeSetNarrowed),
        Box::new(TypeDefinitionBecameAlias),
        Box::new(StructFieldAdded),
        Box::new(StructNotComparable),
        Box::new(StructTagNameChanged),
        Box::new(PromotedFieldAmbiguous),
    ]
}
