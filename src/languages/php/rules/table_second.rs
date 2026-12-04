//! The second block of the PHP rule table, in the order `breaking.txt` lists the rules.

use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::check::*;

/// Id, message template and check of the second block of PHP rules, in the order `breaking.txt`
/// lists them.
pub(crate) const RULES_SECOND: &[(&str, &str, Check)] = &[
    (
        "CONSTANT_BECAME_FINAL",
        "constant {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Constant,
            modifier: Modifier::Final,
        },
    ),
    (
        "CONSTANT_VISIBILITY_REDUCED",
        "constant {symbol} visibility reduced: {detail}",
        Check::VisibilityReduced(SymbolKind::Constant),
    ),
    (
        "PROPERTY_BECAME_INTERNAL",
        "{symbol} became {detail}",
        Check::BecameInternal(Group::Property),
    ),
    (
        "PROPERTY_BECAME_READONLY",
        "property {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Property,
            modifier: Modifier::Readonly,
        },
    ),
    (
        "PROPERTY_DEFAULT_CHANGED",
        "property {symbol} default changed: {detail}",
        Check::PropertyDefaultChanged,
    ),
    (
        "PROPERTY_SCOPE_CHANGED",
        "property {symbol} changed scope: {detail}",
        Check::ScopeChanged(SymbolKind::Property),
    ),
    (
        "PROPERTY_TYPE_CHANGED",
        "property {symbol} type changed: {detail}",
        Check::PropertyTypeChanged,
    ),
    (
        "PROPERTY_VISIBILITY_REDUCED",
        "property {symbol} visibility reduced: {detail}",
        Check::VisibilityReduced(SymbolKind::Property),
    ),
    (
        "METHOD_BECAME_FINAL",
        "method {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Method,
            modifier: Modifier::Final,
        },
    ),
    (
        "METHOD_BECAME_ABSTRACT",
        "method {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Method,
            modifier: Modifier::Abstract,
        },
    ),
    (
        "METHOD_SCOPE_CHANGED",
        "method {symbol} changed scope: {detail}",
        Check::ScopeChanged(SymbolKind::Method),
    ),
];
