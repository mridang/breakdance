//! The PHP breaking-change rules: one file and one struct per rule, named after its id, and the
//! facts those rules read in `facts/`.

mod facts;
mod prelude;

mod class_abstract_added;
mod class_final_added;
mod class_internal_added;
mod class_to_interface;
mod class_to_trait;
mod constant_final_added;
mod constant_value_changed;
mod constant_visibility_narrowed;
pub(crate) mod coverage;
mod enum_backing_type_changed;
mod function_internal_added;
mod function_removed;
mod interface_method_added;
mod interface_to_class;
mod interface_to_trait;
mod method_abstract_added;
mod method_final_added;
mod method_parameter_added;
mod method_parameter_type_widened;
mod method_scope_changed;
mod method_visibility_narrowed;
mod no_named_arguments_changed;
mod parameter_declaration_removed;
mod parameter_default_changed;
mod parameter_kind_changed;
mod parameter_name_changed;
mod parameter_reference_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod property_default_changed;
mod property_internal_added;
mod property_readonly_added;
mod property_scope_changed;
mod property_type_changed;
mod property_visibility_narrowed;
mod protected_declaration_removed;
mod return_reference_changed;
mod return_type_changed;
mod trait_to_class;
mod trait_to_interface;
mod type_supertype_removed;

use crate::ir::rule::Rule;

/// The PHP rules, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(type_supertype_removed::TypeSupertypeRemoved),
        Box::new(class_abstract_added::ClassAbstractAdded),
        Box::new(class_final_added::ClassFinalAdded),
        Box::new(class_to_interface::ClassToInterface),
        Box::new(class_to_trait::ClassToTrait),
        Box::new(class_internal_added::ClassInternalAdded),
        Box::new(interface_to_class::InterfaceToClass),
        Box::new(interface_to_trait::InterfaceToTrait),
        Box::new(trait_to_class::TraitToClass),
        Box::new(trait_to_interface::TraitToInterface),
        Box::new(constant_value_changed::ConstantValueChanged),
        Box::new(constant_final_added::ConstantFinalAdded),
        Box::new(constant_visibility_narrowed::ConstantVisibilityNarrowed),
        Box::new(property_internal_added::PropertyInternalAdded),
        Box::new(property_readonly_added::PropertyReadonlyAdded),
        Box::new(property_default_changed::PropertyDefaultChanged),
        Box::new(property_scope_changed::PropertyScopeChanged),
        Box::new(property_type_changed::PropertyTypeChanged),
        Box::new(enum_backing_type_changed::EnumBackingTypeChanged),
        Box::new(property_visibility_narrowed::PropertyVisibilityNarrowed),
        Box::new(method_final_added::MethodFinalAdded),
        Box::new(method_parameter_added::MethodParameterAdded),
        Box::new(method_parameter_type_widened::MethodParameterTypeWidened),
        Box::new(method_abstract_added::MethodAbstractAdded),
        Box::new(method_scope_changed::MethodScopeChanged),
        Box::new(method_visibility_narrowed::MethodVisibilityNarrowed),
        Box::new(parameter_declaration_removed::ParameterDeclarationRemoved),
        Box::new(parameter_required_added::ParameterRequiredAdded),
        Box::new(parameter_required_changed::ParameterRequiredChanged),
        Box::new(parameter_default_changed::ParameterDefaultChanged),
        Box::new(parameter_name_changed::ParameterNameChanged),
        Box::new(no_named_arguments_changed::NoNamedArgumentsChanged),
        Box::new(parameter_kind_changed::ParameterKindChanged),
        Box::new(interface_method_added::InterfaceMethodAdded),
        Box::new(function_internal_added::FunctionInternalAdded),
        Box::new(parameter_reference_changed::ParameterReferenceChanged),
        Box::new(parameter_type_changed::ParameterTypeChanged),
        Box::new(return_reference_changed::ReturnReferenceChanged),
        Box::new(return_type_changed::ReturnTypeChanged),
        Box::new(function_removed::FunctionRemoved),
        Box::new(protected_declaration_removed::ProtectedDeclarationRemoved),
    ]
}
