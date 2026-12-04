//! The first block of the PHP rule table, in the order `breaking.txt` lists the rules.

use crate::ir::vocab::{Modifier, SymbolKind};
use crate::languages::php::rules::check::*;

/// Id, message template and check of the first block of PHP rules, in the order `breaking.txt`
/// lists them.
pub(crate) const RULES_FIRST: &[(&str, &str, Check)] = &[
    (
        "ANCESTOR_REMOVED",
        "{symbol} no longer has the ancestor {detail}",
        Check::AncestorRemoved,
    ),
    (
        "CLASS_BECAME_ABSTRACT",
        "class {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Class,
            modifier: Modifier::Abstract,
        },
    ),
    (
        "CLASS_BECAME_FINAL",
        "class {symbol} became {detail}",
        Check::ModifierAdded {
            kind: SymbolKind::Class,
            modifier: Modifier::Final,
        },
    ),
    (
        "CLASS_BECAME_INTERFACE",
        "class {symbol} became an {detail}",
        Check::KindChanged {
            from: SymbolKind::Class,
            to: SymbolKind::Interface,
        },
    ),
    (
        "CLASS_BECAME_TRAIT",
        "class {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Class,
            to: SymbolKind::Trait,
        },
    ),
    (
        "CLASS_BECAME_INTERNAL",
        "{symbol} became {detail}",
        Check::BecameInternal(Group::ClassLike),
    ),
    (
        "INTERFACE_BECAME_CLASS",
        "interface {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Interface,
            to: SymbolKind::Class,
        },
    ),
    (
        "INTERFACE_BECAME_TRAIT",
        "interface {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Interface,
            to: SymbolKind::Trait,
        },
    ),
    (
        "TRAIT_BECAME_CLASS",
        "trait {symbol} became a {detail}",
        Check::KindChanged {
            from: SymbolKind::Trait,
            to: SymbolKind::Class,
        },
    ),
    (
        "TRAIT_BECAME_INTERFACE",
        "trait {symbol} became an {detail}",
        Check::KindChanged {
            from: SymbolKind::Trait,
            to: SymbolKind::Interface,
        },
    ),
    (
        "CONSTANT_VALUE_CHANGED",
        "constant {symbol} changed value: {detail}",
        Check::ConstantValueChanged,
    ),
];
