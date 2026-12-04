//! The Java breakage rules: japicmp's compatibility checks (JLS 13.4) over the IR, one typed rule
//! per kind in `src/ir/rules/breaking/java.txt`. Each rule compares a public symbol of the old
//! snapshot with the new one; `facts` holds the derived relations they read. The shared
//! `OBJECT_REMOVED` rule is not registered for Java: it compares qualified names only, so it
//! reports a method that a subclass still inherits from its superclass as removed, which japicmp
//! does not. Java's member removals are the rules below, which do follow inheritance.

mod abstract_added;
mod breakage;
mod common;
mod facts;
mod removal;

/// The ABSTRACT_METHOD_ADDED_TO_CLASS breakage rule.
pub mod abstract_method_added_to_class;
/// The CLASS_LESS_ACCESSIBLE breakage rule.
pub mod class_less_accessible;
/// The CLASS_NOW_ABSTRACT breakage rule.
pub mod class_now_abstract;
/// The CLASS_NOW_FINAL breakage rule.
pub mod class_now_final;
/// The CLASS_TYPE_CHANGED breakage rule.
pub mod class_type_changed;
/// The CONSTANT_VALUE_CHANGED breakage rule.
pub mod constant_value_changed;
/// The CONSTRUCTOR_REMOVED breakage rule.
pub mod constructor_removed;
/// The ENUM_CONSTANT_REMOVED breakage rule.
pub mod enum_constant_removed;
/// The FIELD_NOW_FINAL breakage rule.
pub mod field_now_final;
/// The FIELD_NOW_INSTANCE breakage rule.
pub mod field_now_instance;
/// The FIELD_NOW_STATIC breakage rule.
pub mod field_now_static;
/// The FIELD_REMOVED breakage rule.
pub mod field_removed;
/// The FIELD_REMOVED_IN_SUPERCLASS breakage rule.
pub mod field_removed_in_superclass;
/// The FIELD_TYPE_CHANGED breakage rule.
pub mod field_type_changed;
/// The MEMBER_LESS_ACCESSIBLE breakage rule.
pub mod member_less_accessible;
/// The METHOD_ADDED_TO_INTERFACE breakage rule.
pub mod method_added_to_interface;
/// The METHOD_NOW_FINAL breakage rule.
pub mod method_now_final;
/// The METHOD_NOW_INSTANCE breakage rule.
pub mod method_now_instance;
/// The METHOD_NOW_STATIC breakage rule.
pub mod method_now_static;
/// The METHOD_REMOVED breakage rule.
pub mod method_removed;
/// The METHOD_REMOVED_IN_SUPERCLASS breakage rule.
pub mod method_removed_in_superclass;
/// The NESTED_TYPE_REMOVED breakage rule.
pub mod nested_type_removed;
/// The RETURN_TYPE_CHANGED breakage rule.
pub mod return_type_changed;
/// The SUPERTYPE_REMOVED breakage rule.
pub mod supertype_removed;

use crate::ir::rule::Rule;

/// Every rule of the language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(class_type_changed::ClassTypeChanged),
        Box::new(class_now_abstract::ClassNowAbstract),
        Box::new(class_now_final::ClassNowFinal),
        Box::new(class_less_accessible::ClassLessAccessible),
        Box::new(member_less_accessible::MemberLessAccessible),
        Box::new(method_now_final::MethodNowFinal),
        Box::new(method_removed::MethodRemoved),
        Box::new(method_removed_in_superclass::MethodRemovedInSuperclass),
        Box::new(field_removed::FieldRemoved),
        Box::new(field_removed_in_superclass::FieldRemovedInSuperclass),
        Box::new(constructor_removed::ConstructorRemoved),
        Box::new(enum_constant_removed::EnumConstantRemoved),
        Box::new(nested_type_removed::NestedTypeRemoved),
        Box::new(supertype_removed::SupertypeRemoved),
        Box::new(method_now_static::MethodNowStatic),
        Box::new(method_now_instance::MethodNowInstance),
        Box::new(field_now_static::FieldNowStatic),
        Box::new(field_now_instance::FieldNowInstance),
        Box::new(field_now_final::FieldNowFinal),
        Box::new(constant_value_changed::ConstantValueChanged),
        Box::new(field_type_changed::FieldTypeChanged),
        Box::new(return_type_changed::ReturnTypeChanged),
        Box::new(method_added_to_interface::MethodAddedToInterface),
        Box::new(abstract_method_added_to_class::AbstractMethodAddedToClass),
    ]
}
