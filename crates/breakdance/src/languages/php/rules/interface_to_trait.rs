//! The PHP rule INTERFACE_TO_TRAIT: An interface becomes a trait under the same name.

use super::prelude::*;

/// An interface changes kind and becomes a trait under the same name.
///
/// Example: `interface Repo` is redeclared as `trait Repo`.
///
/// Breaks users because `implements Repo` no longer compiles.
///
/// Exceptions: none; the reported kind is the new one.
pub struct InterfaceToTrait;

impl Compare for InterfaceToTrait {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERFACE_TO_TRAIT",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "interface {symbol} became a {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became(SymbolKind::Interface, SymbolKind::Trait)
    }
}
