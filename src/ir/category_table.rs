//! The one lookup from a rule id to its generic category. Explicit ids come first, then the
//! id patterns; an id that matches neither falls through to `Modifier`.

use super::rule::Category;

/// The category of the rule with this id.
pub fn category_of(id: &str) -> Category {
    match id {
        "OBJECT_REMOVED"
        | "CONSTRUCTOR_REMOVED"
        | "ENUM_CONSTANT_REMOVED"
        | "NESTED_TYPE_REMOVED"
        | "PARAMETER_REMOVED"
        | "FIELD_REMOVED"
        | "FIELD_REMOVED_IN_SUPERCLASS"
        | "METHOD_REMOVED"
        | "METHOD_REMOVED_IN_SUPERCLASS" => Category::Removed,
        "CONFORMANCE_REMOVED"
        | "CLASS_REMOVED_BASE"
        | "SUPERTYPE_REMOVED"
        | "SUPERCLASS_CHANGED"
        | "SUPERTYPES_CHANGED"
        | "INTERFACE_NO_LONGER_IMPLEMENTS"
        | "ANCESTOR_REMOVED"
        | "SUPERTRAIT_REMOVED" => Category::Supertype,
        "OBJECT_CHANGED_KIND"
        | "TYPE_KIND_CHANGED"
        | "CLASS_TYPE_CHANGED"
        | "KIND_CHANGED"
        | "CLASS_BECAME_INTERFACE"
        | "CLASS_BECAME_TRAIT"
        | "INTERFACE_BECAME_CLASS"
        | "INTERFACE_BECAME_TRAIT"
        | "TRAIT_BECAME_CLASS"
        | "TRAIT_BECAME_INTERFACE" => Category::Kind,
        "TYPE_CHANGED" | "TYPE_PARAMETERS_CHANGED" => Category::Type,
        "CONSTANT_VALUE_CHANGED" | "PARAMETER_CHANGED_DEFAULT" | "PROPERTY_DEFAULT_CHANGED" => {
            Category::Value
        }
        "PARAMETER_CHANGED_KIND"
        | "PARAMETER_KIND_CHANGED"
        | "PARAMETER_REORDERED"
        | "PARAMETER_MOVED" => Category::Signature,
        "PARAMETER_CHANGED_REQUIRED"
        | "PARAMETER_CHANGED_BY_REFERENCE"
        | "PARAMETER_BY_REFERENCE_CHANGED"
        | "RETURN_BY_REFERENCE_CHANGED"
        | "PROPERTY_OPTIONAL_TO_REQUIRED"
        | "PROPERTY_SCOPE_CHANGED"
        | "METHOD_SCOPE_CHANGED"
        | "TRAIT_NEWLY_SEALED"
        | "ENUM_MARKED_NON_EXHAUSTIVE"
        | "STATIC_CHANGED" => Category::Modifier,
        _ if id.ends_with("_REMOVED") => Category::Removed,
        _ if id.contains("_ADDED") => Category::Added,
        _ if id.contains("VISIBILITY_NARROWED")
            || id.contains("VISIBILITY_REDUCED")
            || id.contains("LESS_ACCESSIBLE") =>
        {
            Category::Narrowed
        }
        _ if id.contains("MARKED_DEPRECATED") => Category::Deprecated,
        _ if id.ends_with("_TYPE_CHANGED") || id.ends_with("_CHANGED_TYPE") => Category::Type,
        _ if id.contains("_BECAME_")
            || id.contains("_NOW_")
            || id.contains("_NO_LONGER_")
            || id.contains("_CHANGED_ABI") =>
        {
            Category::Modifier
        }
        _ => Category::Modifier,
    }
}
