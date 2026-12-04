//! The first half of the Dart rule table: the object, parameter, return and field rules, in the
//! order `ir check` runs them.

use super::breakage::{DartRule, rule};
use super::fields::{field_became_final, field_changed_type};
use super::objects::{object_removed, supertype_removed};
use super::parameter_changes::{parameter_changed_kind, parameter_changed_type};
use super::parameters::{
    parameter_added_required, parameter_changed_required, parameter_removed, parameter_reordered,
};
use super::returns::return_changed_type;

/// The first eleven rules of the table, in the order `ir check` runs them.
pub(super) const RULES_FIRST: [DartRule; 11] = [
    rule(
        "OBJECT_REMOVED",
        "public {kind} {symbol} was removed",
        object_removed,
    ),
    rule(
        "SUPERTYPE_REMOVED",
        "public {symbol} no longer has the supertype {detail}",
        supertype_removed,
    ),
    rule(
        "PARAMETER_REMOVED",
        "public {symbol} no longer has the parameter {detail}",
        parameter_removed,
    ),
    rule(
        "PARAMETER_ADDED_REQUIRED",
        "public {symbol} gained the required parameter {detail}",
        parameter_added_required,
    ),
    rule(
        "PARAMETER_CHANGED_REQUIRED",
        "public {symbol} made the parameter {detail} required",
        parameter_changed_required,
    ),
    rule(
        "PARAMETER_CHANGED_KIND",
        "public {symbol} changed the kind of parameter {detail}",
        parameter_changed_kind,
    ),
    rule(
        "PARAMETER_REORDERED",
        "public {symbol} reordered the positional parameter {detail}",
        parameter_reordered,
    ),
    rule(
        "PARAMETER_CHANGED_TYPE",
        "public {symbol} changed the type of parameter {detail}",
        parameter_changed_type,
    ),
    rule(
        "RETURN_CHANGED_TYPE",
        "public {symbol} changed its return type {detail}",
        return_changed_type,
    ),
    rule(
        "FIELD_CHANGED_TYPE",
        "public {symbol} changed its type {detail}",
        field_changed_type,
    ),
    rule(
        "FIELD_BECAME_FINAL",
        "public {symbol} became final",
        field_became_final,
    ),
];
