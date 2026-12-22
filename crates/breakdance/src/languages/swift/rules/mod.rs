//! The Swift breaking-change rules, in the order they run. They compare the public API of two
//! snapshots: a symbol is public API when it is public and every ancestor is public too, which is
//! what SwiftPM's diagnose counts. Each rule owns one breaking kind.

mod argument_label_changed;
mod associated_type_constraint_added;
mod callable_throws_added;
mod class_final_added;
mod constant_value_changed;
pub(crate) mod coverage;
mod discardable_result_removed;
mod enum_case_added;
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
mod parameter_kind_changed;
mod parameter_reference_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod prelude;
mod property_readonly_added;
mod protocol_requirement_added;
mod return_type_changed;
mod type_supertype_removed;

use crate::ir::rule::Rule;
use argument_label_changed::ArgumentLabelChanged;
use associated_type_constraint_added::AssociatedTypeConstraintAdded;
use callable_throws_added::CallableThrowsAdded;
use class_final_added::ClassFinalAdded;
use constant_value_changed::ConstantValueChanged;
use discardable_result_removed::DiscardableResultRemoved;
use enum_case_added::EnumCaseAdded;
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
use parameter_kind_changed::ParameterKindChanged;
use parameter_reference_changed::ParameterReferenceChanged;
use parameter_required_added::ParameterRequiredAdded;
use parameter_required_changed::ParameterRequiredChanged;
use parameter_type_changed::ParameterTypeChanged;
use property_readonly_added::PropertyReadonlyAdded;
use protocol_requirement_added::ProtocolRequirementAdded;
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
        Box::new(ParameterRequiredChanged),
        Box::new(TypeSupertypeRemoved),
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
    ]
}
