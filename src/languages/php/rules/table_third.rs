//! The third block of the PHP rule table, in the order `breaking.txt` lists the rules.

use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::check::*;

/// Id, message template and check of the third block of PHP rules, in the order `breaking.txt`
/// lists them.
pub(crate) const RULES_THIRD: &[(&str, &str, Check)] = &[
    (
        "METHOD_VISIBILITY_REDUCED",
        "method {symbol} visibility reduced: {detail}",
        Check::VisibilityReduced(SymbolKind::Method),
    ),
    (
        "PARAMETER_REMOVED",
        "parameter of {symbol} removed: {detail}",
        Check::ParameterRemoved,
    ),
    (
        "PARAMETER_ADDED_REQUIRED",
        "required parameter added to {symbol}: {detail}",
        Check::ParameterAddedRequired,
    ),
    (
        "PARAMETER_BECAME_REQUIRED",
        "parameter of {symbol} became required: {detail}",
        Check::ParameterBecameRequired,
    ),
    (
        "PARAMETER_CHANGED_KIND",
        "parameter of {symbol} changed kind: {detail}",
        Check::ParameterKindChanged,
    ),
    (
        "INTERFACE_METHOD_ADDED",
        "method {symbol} was added to an interface",
        Check::InterfaceMethodAdded,
    ),
    (
        "FUNCTION_BECAME_INTERNAL",
        "{symbol} became {detail}",
        Check::BecameInternal(Group::Function),
    ),
    (
        "PARAMETER_CHANGED_BY_REFERENCE",
        "parameter of {symbol} changed by-reference: {detail}",
        Check::ParameterByReferenceChanged,
    ),
    (
        "PARAMETER_CHANGED_TYPE",
        "parameter of {symbol} changed type: {detail}",
        Check::ParameterTypeChanged,
    ),
    (
        "RETURN_BY_REFERENCE_CHANGED",
        "return of {symbol} changed by-reference: {detail}",
        Check::ReturnByReferenceChanged,
    ),
    (
        "RETURN_CHANGED_TYPE",
        "return type of {symbol} changed: {detail}",
        Check::ReturnTypeChanged,
    ),
];
