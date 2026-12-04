//! The second half of the Dart rule table: the member, class, object kind, visibility and constant
//! rules, in the order `ir check` runs them.

use super::breakage::{DartRule, rule};
use super::classes::{class_became_abstract, class_became_final};
use super::constants::constant_value_changed;
use super::fields::field_became_property;
use super::members::{member_added_to_implementable, member_became_instance, member_became_static};
use super::objects::object_changed_kind;
use super::parameter_changes::parameter_changed_default;
use super::visibility::visibility_narrowed;

/// The last ten rules of the table, in the order `ir check` runs them.
pub(super) const RULES_REST: [DartRule; 10] = [
    rule(
        "MEMBER_BECAME_STATIC",
        "public {symbol} became static ({detail})",
        member_became_static,
    ),
    rule(
        "MEMBER_BECAME_INSTANCE",
        "public {symbol} became an instance member ({detail})",
        member_became_instance,
    ),
    rule(
        "CLASS_BECAME_ABSTRACT",
        "public {symbol} became abstract",
        class_became_abstract,
    ),
    rule(
        "FIELD_BECAME_PROPERTY",
        "public field {symbol} became a read-only property",
        field_became_property,
    ),
    rule(
        "MEMBER_ADDED_TO_IMPLEMENTABLE",
        "public {symbol} was added to a type that others can implement",
        member_added_to_implementable,
    ),
    rule(
        "CLASS_BECAME_FINAL",
        "public {symbol} became final",
        class_became_final,
    ),
    rule(
        "OBJECT_CHANGED_KIND",
        "public {symbol} changed kind to {detail}",
        object_changed_kind,
    ),
    rule(
        "VISIBILITY_NARROWED",
        "public {symbol} was narrowed to {detail}",
        visibility_narrowed,
    ),
    rule(
        "CONSTANT_VALUE_CHANGED",
        "public {symbol} changed its constant value",
        constant_value_changed,
    ),
    rule(
        "PARAMETER_CHANGED_DEFAULT",
        "public {symbol} changed the default of parameter {detail}",
        parameter_changed_default,
    ),
];
