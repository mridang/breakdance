//! The TypeScript breaking-change rules over the IR. Members are matched by path, `parent.name`
//! with a root member written `.name`, not by qualified name, so a changed signature is not a
//! removal.

pub(crate) mod coverage;
mod facts;

pub mod class_abstract_added;
pub mod class_implements_removed;
pub mod class_requirement_added;
pub mod constant_value_changed;
pub mod enum_const_added;
pub mod enum_const_removed;
pub mod enum_member_added;
pub mod interface_member_added;
pub mod member_readonly_added;
pub mod member_static_added;
pub mod member_static_removed;
pub mod method_abstract_added;
pub mod object_declaration_removed;
pub mod object_internal_added;
pub mod object_kind_changed;
pub mod object_visibility_narrowed;
pub mod parameter_declaration_removed;
pub mod parameter_default_changed;
pub mod parameter_kind_changed;
pub mod parameter_required_added;
pub mod parameter_required_changed;
pub mod parameter_type_changed;
mod prelude;
pub mod property_required_changed;
pub mod property_type_changed;
pub mod return_type_changed;
pub mod type_alias_changed;
pub mod type_supertype_removed;

pub use class_abstract_added::ClassAbstractAdded;
pub use class_implements_removed::ClassImplementsRemoved;
pub use class_requirement_added::ClassRequirementAdded;
pub use constant_value_changed::ConstantValueChanged;
pub use enum_const_added::EnumConstAdded;
pub use enum_const_removed::EnumConstRemoved;
pub use enum_member_added::EnumMemberAdded;
pub use interface_member_added::InterfaceMemberAdded;
pub use member_readonly_added::MemberReadonlyAdded;
pub use member_static_added::MemberStaticAdded;
pub use member_static_removed::MemberStaticRemoved;
pub use method_abstract_added::MethodAbstractAdded;
pub use object_declaration_removed::ObjectDeclarationRemoved;
pub use object_internal_added::ObjectInternalAdded;
pub use object_kind_changed::ObjectKindChanged;
pub use object_visibility_narrowed::ObjectVisibilityNarrowed;
pub use parameter_declaration_removed::ParameterDeclarationRemoved;
pub use parameter_default_changed::ParameterDefaultChanged;
pub use parameter_kind_changed::ParameterKindChanged;
pub use parameter_required_added::ParameterRequiredAdded;
pub use parameter_required_changed::ParameterRequiredChanged;
pub use parameter_type_changed::ParameterTypeChanged;
pub use property_required_changed::PropertyRequiredChanged;
pub use property_type_changed::PropertyTypeChanged;
pub use return_type_changed::ReturnTypeChanged;
pub use type_alias_changed::TypeAliasChanged;
pub use type_supertype_removed::TypeSupertypeRemoved;

use crate::ir::rule::Rule;

/// The TypeScript rules, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectDeclarationRemoved),
        Box::new(ObjectKindChanged),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(TypeSupertypeRemoved),
        Box::new(ClassImplementsRemoved),
        Box::new(EnumConstAdded),
        Box::new(EnumConstRemoved),
        Box::new(ParameterDeclarationRemoved),
        Box::new(ParameterRequiredAdded),
        Box::new(ParameterRequiredChanged),
        Box::new(ParameterTypeChanged),
        Box::new(ReturnTypeChanged),
        Box::new(MemberReadonlyAdded),
        Box::new(PropertyRequiredChanged),
        Box::new(ClassAbstractAdded),
        Box::new(ClassRequirementAdded),
        Box::new(EnumMemberAdded),
        Box::new(MethodAbstractAdded),
        Box::new(MemberStaticAdded),
        Box::new(MemberStaticRemoved),
        Box::new(InterfaceMemberAdded),
        Box::new(ConstantValueChanged),
        Box::new(ParameterDefaultChanged),
        Box::new(ParameterKindChanged),
        Box::new(PropertyTypeChanged),
        Box::new(ObjectInternalAdded),
        Box::new(TypeAliasChanged),
    ]
}
