//! The Java breakage rules: japicmp's compatibility checks (JLS 13.4) over the IR, one typed rule
//! per breaking kind. Each rule compares a public symbol of the old snapshot with the new one;
//! `facts` holds the derived relations they read. The shared `OBJECT_DECLARATION_REMOVED` rule is
//! not registered for Java: it compares qualified names only,
//! so it reports a method that a subclass still inherits from its superclass as removed, which
//! japicmp does not. Java's member removals are the rules below, which do follow inheritance.

mod facts;
mod prelude;

/// The complete comparison's reading of Java: which removed members the class still inherits.
pub(crate) mod coverage;

/// The ANNOTATION_ELEMENT_ADDED breakage rule.
pub mod annotation_element_added;
/// The ANNOTATION_ELEMENT_DEFAULT_REMOVED breakage rule.
pub mod annotation_element_default_removed;
/// The CLASS_ABSTRACT_ADDED breakage rule.
pub mod class_abstract_added;
/// The CLASS_FINAL_ADDED breakage rule.
pub mod class_final_added;
/// The CLASS_KIND_CHANGED breakage rule.
pub mod class_kind_changed;
/// The CLASS_REQUIREMENT_ADDED breakage rule.
pub mod class_requirement_added;
/// The CLASS_STATIC_CHANGED breakage rule.
pub mod class_static_changed;
/// The CLASS_VISIBILITY_NARROWED breakage rule.
pub mod class_visibility_narrowed;
/// The CONSTANT_VALUE_CHANGED breakage rule.
pub mod constant_value_changed;
/// The CONSTANT_VALUE_REMOVED breakage rule.
pub mod constant_value_removed;
/// The CONSTRUCTOR_DECLARATION_REMOVED breakage rule.
pub mod constructor_declaration_removed;
/// The ENUM_CONSTANT_REMOVED breakage rule.
pub mod enum_constant_removed;
/// The FIELD_DECLARATION_REMOVED breakage rule.
pub mod field_declaration_removed;
/// The FIELD_FINAL_ADDED breakage rule.
pub mod field_final_added;
/// The FIELD_STATIC_ADDED breakage rule.
pub mod field_static_added;
/// The FIELD_STATIC_AND_OVERRIDES_STATIC breakage rule.
pub mod field_static_overrides_static;
/// The FIELD_STATIC_REMOVED breakage rule.
pub mod field_static_removed;
/// The FIELD_TYPE_CHANGED breakage rule.
pub mod field_type_changed;
/// The INTERFACE_METHOD_ADDED breakage rule.
pub mod interface_method_added;
/// The MEMBER_VISIBILITY_NARROWED breakage rule.
pub mod member_visibility_narrowed;
/// The METHOD_DECLARATION_REMOVED breakage rule.
pub mod method_declaration_removed;
/// The METHOD_FINAL_ADDED breakage rule.
pub mod method_final_added;
/// The METHOD_NOW_ABSTRACT breakage rule.
pub mod method_now_abstract;
/// The METHOD_STATIC_ADDED breakage rule.
pub mod method_static_added;
/// The METHOD_STATIC_REMOVED breakage rule.
pub mod method_static_removed;
/// The METHOD_THROWS_ADDED breakage rule.
pub mod method_throws_added;
/// The METHOD_THROWS_REMOVED breakage rule.
pub mod method_throws_removed;
/// The RETURN_TYPE_CHANGED breakage rule.
pub mod return_type_changed;
/// The RETURN_TYPE_NARROWED review rule.
pub mod return_type_narrowed;
/// The SUPERCLASS_FIELD_REMOVED breakage rule.
pub mod superclass_field_removed;
/// The SUPERCLASS_METHOD_REMOVED breakage rule.
pub mod superclass_method_removed;
/// The TOP_LEVEL_TYPE_REMOVED breakage rule.
pub mod top_level_type_removed;
/// The TYPE_NESTED_REMOVED breakage rule.
pub mod type_nested_removed;
/// The TYPE_SUPERTYPE_REMOVED breakage rule.
pub mod type_supertype_removed;

use crate::ir::rule::Rule;

/// Every rule of the language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(class_kind_changed::ClassKindChanged),
        Box::new(class_abstract_added::ClassAbstractAdded),
        Box::new(class_final_added::ClassFinalAdded),
        Box::new(class_static_changed::ClassStaticChanged),
        Box::new(class_visibility_narrowed::ClassVisibilityNarrowed),
        Box::new(member_visibility_narrowed::MemberVisibilityNarrowed),
        Box::new(method_final_added::MethodFinalAdded),
        Box::new(method_declaration_removed::MethodDeclarationRemoved),
        Box::new(superclass_method_removed::SuperclassMethodRemoved),
        Box::new(field_declaration_removed::FieldDeclarationRemoved),
        Box::new(superclass_field_removed::SuperclassFieldRemoved),
        Box::new(constructor_declaration_removed::ConstructorDeclarationRemoved),
        Box::new(enum_constant_removed::EnumConstantRemoved),
        Box::new(type_nested_removed::TypeNestedRemoved),
        Box::new(top_level_type_removed::TopLevelTypeRemoved),
        Box::new(type_supertype_removed::TypeSupertypeRemoved),
        Box::new(method_static_added::MethodStaticAdded),
        Box::new(method_static_removed::MethodStaticRemoved),
        Box::new(field_static_added::FieldStaticAdded),
        Box::new(field_static_removed::FieldStaticRemoved),
        Box::new(field_final_added::FieldFinalAdded),
        Box::new(constant_value_changed::ConstantValueChanged),
        Box::new(constant_value_removed::ConstantValueRemoved),
        Box::new(field_type_changed::FieldTypeChanged),
        Box::new(return_type_changed::ReturnTypeChanged),
        Box::new(return_type_narrowed::ReturnTypeNarrowed),
        Box::new(interface_method_added::InterfaceMethodAdded),
        Box::new(annotation_element_added::AnnotationElementAdded),
        Box::new(annotation_element_default_removed::AnnotationElementDefaultRemoved),
        Box::new(class_requirement_added::ClassRequirementAdded),
        Box::new(method_now_abstract::MethodNowAbstract),
        Box::new(method_throws_added::MethodThrowsAdded),
        Box::new(method_throws_removed::MethodThrowsRemoved),
        Box::new(field_static_overrides_static::FieldStaticOverridesStatic),
    ]
}
