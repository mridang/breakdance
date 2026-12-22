//! The Swift breaking-change rules, in the order they run. They compare the public API of two
//! snapshots: a symbol is public API when it is public and every ancestor is public too, which is
//! what SwiftPM's diagnose counts. Each rule owns one breaking kind.

mod argument_label_changed;
mod associated_type_constraint_added;
mod availability_raised;
mod callable_async_removed;
mod callable_throws_added;
mod class_final_added;
mod constant_value_changed;
pub(crate) mod coverage;
mod discardable_result_removed;
mod enum_case_added;
mod extension_constraint_added;
mod facts;
mod generic_constraint_added;
mod initializer_made_failable;
mod member_final_added;
mod member_static_added;
mod member_static_removed;
mod member_type_changed;
mod object_declaration_removed;
mod object_kind_changed;
mod object_visibility_narrowed;
mod parameter_declaration_removed;
mod parameter_default_changed;
mod parameter_escaping_added;
mod parameter_kind_changed;
mod parameter_reference_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod parameter_type_widened;
mod prelude;
mod property_readonly_added;
mod protocol_class_constraint_changed;
mod protocol_requirement_added;
mod protocol_setter_added;
mod protocol_supertype_added;
mod return_type_changed;
mod type_supertype_removed;

use crate::ir::rule::Rule;
use argument_label_changed::ArgumentLabelChanged;
use associated_type_constraint_added::AssociatedTypeConstraintAdded;
use availability_raised::AvailabilityRaised;
use callable_async_removed::CallableAsyncRemoved;
use callable_throws_added::CallableThrowsAdded;
use class_final_added::ClassFinalAdded;
use constant_value_changed::ConstantValueChanged;
use discardable_result_removed::DiscardableResultRemoved;
use enum_case_added::EnumCaseAdded;
use extension_constraint_added::ExtensionConstraintAdded;
use generic_constraint_added::GenericConstraintAdded;
use initializer_made_failable::InitializerMadeFailable;
use member_final_added::MemberFinalAdded;
use member_static_added::MemberStaticAdded;
use member_static_removed::MemberStaticRemoved;
use member_type_changed::MemberTypeChanged;
use object_declaration_removed::ObjectDeclarationRemoved;
use object_kind_changed::ObjectKindChanged;
use object_visibility_narrowed::ObjectVisibilityNarrowed;
use parameter_declaration_removed::ParameterDeclarationRemoved;
use parameter_default_changed::ParameterDefaultChanged;
use parameter_escaping_added::ParameterEscapingAdded;
use parameter_kind_changed::ParameterKindChanged;
use parameter_reference_changed::ParameterReferenceChanged;
use parameter_required_added::ParameterRequiredAdded;
use parameter_required_changed::ParameterRequiredChanged;
use parameter_type_changed::ParameterTypeChanged;
use parameter_type_widened::ParameterTypeWidened;
use property_readonly_added::PropertyReadonlyAdded;
use protocol_class_constraint_changed::ProtocolClassConstraintChanged;
use protocol_requirement_added::ProtocolRequirementAdded;
use protocol_setter_added::ProtocolSetterAdded;
use protocol_supertype_added::ProtocolSupertypeAdded;
use return_type_changed::ReturnTypeChanged;
use type_supertype_removed::TypeSupertypeRemoved;

/// The rules of the Swift language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectDeclarationRemoved),
        Box::new(ObjectKindChanged),
        Box::new(MemberTypeChanged),
        Box::new(ReturnTypeChanged),
        Box::new(ParameterTypeChanged),
        Box::new(ParameterTypeWidened),
        Box::new(ParameterEscapingAdded),
        Box::new(CallableAsyncRemoved),
        Box::new(ParameterRequiredChanged),
        Box::new(TypeSupertypeRemoved),
        Box::new(ProtocolSupertypeAdded),
        Box::new(EnumCaseAdded),
        Box::new(ClassFinalAdded),
        Box::new(MemberFinalAdded),
        Box::new(MemberStaticAdded),
        Box::new(MemberStaticRemoved),
        Box::new(PropertyReadonlyAdded),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ProtocolRequirementAdded),
        Box::new(GenericConstraintAdded),
        Box::new(ConstantValueChanged),
        Box::new(ParameterDeclarationRemoved),
        Box::new(ParameterRequiredAdded),
        Box::new(ParameterDefaultChanged),
        Box::new(ParameterKindChanged),
        Box::new(ParameterReferenceChanged),
        Box::new(ArgumentLabelChanged),
        Box::new(DiscardableResultRemoved),
        Box::new(CallableThrowsAdded),
        Box::new(AssociatedTypeConstraintAdded),
        Box::new(InitializerMadeFailable),
        Box::new(ProtocolSetterAdded),
        Box::new(ProtocolClassConstraintChanged),
        Box::new(AvailabilityRaised),
        Box::new(ExtensionConstraintAdded),
    ]
}
