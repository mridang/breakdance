//! .NET breakage rules over the IR. A C# public API change breaks callers when it removes or
//! narrows a member, adds a parameter callers must pass, seals, abstracts or un-virtualises a
//! member, changes static-ness or kind, removes a property setter, adds an abstract member to an
//! interface that others implement, or adds a constraint to a type parameter. Changing a return type
//! or a parameter or member type is breaking too, except for a widening that every old value
//! still converts to, which a write-only property allows. Changing a base list is only a review
//! finding.
//!
//! Only API symbols take part: public or protected and not hidden by `EditorBrowsable(Never)`
//! (the adapter's `internal` flag). A hidden or internal symbol never breaks a consumer.
//! Each rule is a `Compare` of the shared rules core, which loads both snapshots and pairs their
//! symbols by qualified name. The comparisons are the same ones the former native diff made,
//! except where a .NET rule is stricter or looser; see the research notes.
//!
//! One rule is one file and one struct: the file is the rule id in snake case, and the struct is
//! the id in UpperCamelCase. The facts only the .NET rules read live in `facts`.

mod constant_value_changed;
pub(crate) mod coverage;
mod facts;
mod generic_constraint_added;
mod generic_parameters_changed;
mod interface_member_added;
mod member_readonly_added;
mod member_static_changed;
mod member_type_changed;
mod member_virtual_removed;
mod object_abstract_added;
mod object_declaration_removed;
mod object_kind_changed;
mod object_protected_removed;
mod object_sealed_added;
mod object_visibility_narrowed;
mod parameter_declaration_removed;
mod parameter_default_changed;
mod parameter_kind_changed;
mod parameter_reference_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod property_setter_removed;
mod return_reference_changed;
mod return_type_changed;
mod type_supertype_changed;

use crate::ir::rule::Rule;
use constant_value_changed::ConstantValueChanged;
use generic_constraint_added::GenericConstraintAdded;
use generic_parameters_changed::GenericParametersChanged;
use interface_member_added::InterfaceMemberAdded;
use member_readonly_added::MemberReadonlyAdded;
use member_static_changed::MemberStaticChanged;
use member_type_changed::MemberTypeChanged;
use member_virtual_removed::MemberVirtualRemoved;
use object_abstract_added::ObjectAbstractAdded;
use object_declaration_removed::ObjectDeclarationRemoved;
use object_kind_changed::ObjectKindChanged;
use object_protected_removed::ObjectProtectedRemoved;
use object_sealed_added::ObjectSealedAdded;
use object_visibility_narrowed::ObjectVisibilityNarrowed;
use parameter_declaration_removed::ParameterDeclarationRemoved;
use parameter_default_changed::ParameterDefaultChanged;
use parameter_kind_changed::ParameterKindChanged;
use parameter_reference_changed::ParameterReferenceChanged;
use parameter_required_added::ParameterRequiredAdded;
use parameter_required_changed::ParameterRequiredChanged;
use parameter_type_changed::ParameterTypeChanged;
use property_setter_removed::PropertySetterRemoved;
use return_reference_changed::ReturnReferenceChanged;
use return_type_changed::ReturnTypeChanged;
use type_supertype_changed::TypeSupertypeChanged;

/// The rules of the .NET language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectDeclarationRemoved),
        Box::new(ObjectProtectedRemoved),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ObjectKindChanged),
        Box::new(ParameterRequiredAdded),
        Box::new(ObjectSealedAdded),
        Box::new(ObjectAbstractAdded),
        Box::new(MemberVirtualRemoved),
        Box::new(MemberStaticChanged),
        Box::new(InterfaceMemberAdded),
        Box::new(PropertySetterRemoved),
        Box::new(GenericConstraintAdded),
        Box::new(MemberTypeChanged),
        Box::new(ReturnTypeChanged),
        Box::new(ParameterTypeChanged),
        Box::new(ParameterDeclarationRemoved),
        Box::new(TypeSupertypeChanged),
        Box::new(GenericParametersChanged),
        Box::new(MemberReadonlyAdded),
        Box::new(ConstantValueChanged),
        Box::new(ParameterDefaultChanged),
        Box::new(ParameterRequiredChanged),
        Box::new(ParameterKindChanged),
        Box::new(ParameterReferenceChanged),
        Box::new(ReturnReferenceChanged),
    ]
}
