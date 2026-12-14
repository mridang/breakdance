//! The PHP rule INTERFACE_TO_CLASS: An interface becomes a class under the same name.

use super::prelude::*;

/// An interface changes kind and becomes a class under the same name.
///
/// Example: `interface Repo` is redeclared as `class Repo`.
///
/// Breaks users because `implements Repo` no longer compiles.
///
/// Exceptions: none; the reported kind is the new one.
pub struct InterfaceToClass;

impl Compare for InterfaceToClass {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_TO_CLASS",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "interface {symbol} became a {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became(SymbolKind::Interface, SymbolKind::Class)
    }
}
