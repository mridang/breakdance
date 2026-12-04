//! The Dart breaking-change rules: one struct per rule, one file per struct, and the fact classes
//! they read from the two snapshots under `facts`.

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
mod return_type_changed;
mod type_supertype_removed;

use crate::ir::rule::Rule;

pub use facts::TypeText;

use class_abstract_added::ClassAbstractAdded;
use class_final_added::ClassFinalAdded;
use constant_value_changed::ConstantValueChanged;
use field_final_added::FieldFinalAdded;
use field_kind_changed::FieldKindChanged;
use field_type_changed::FieldTypeChanged;
use interface_member_added::InterfaceMemberAdded;
use member_static_added::MemberStaticAdded;
use member_static_removed::MemberStaticRemoved;
use object_declaration_removed::ObjectDeclarationRemoved;
use object_kind_changed::ObjectKindChanged;
use object_visibility_narrowed::ObjectVisibilityNarrowed;
use parameter_declaration_removed::ParameterDeclarationRemoved;
use parameter_default_changed::ParameterDefaultChanged;
use parameter_kind_changed::ParameterKindChanged;
use parameter_order_changed::ParameterOrderChanged;
use parameter_required_added::ParameterRequiredAdded;
use parameter_required_changed::ParameterRequiredChanged;
use parameter_type_changed::ParameterTypeChanged;
use return_type_changed::ReturnTypeChanged;
use type_supertype_removed::TypeSupertypeRemoved;

/// The Dart rules, in the order `ir check` runs them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectDeclarationRemoved),
        Box::new(TypeSupertypeRemoved),
        Box::new(ParameterDeclarationRemoved),
        Box::new(ParameterRequiredAdded),
        Box::new(ParameterRequiredChanged),
        Box::new(ParameterKindChanged),
        Box::new(ParameterOrderChanged),
        Box::new(ParameterTypeChanged),
        Box::new(ReturnTypeChanged),
        Box::new(FieldTypeChanged),
        Box::new(FieldFinalAdded),
        Box::new(MemberStaticAdded),
        Box::new(MemberStaticRemoved),
        Box::new(ClassAbstractAdded),
        Box::new(FieldKindChanged),
        Box::new(InterfaceMemberAdded),
        Box::new(ClassFinalAdded),
        Box::new(ObjectKindChanged),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ConstantValueChanged),
        Box::new(ParameterDefaultChanged),
    ]
}
