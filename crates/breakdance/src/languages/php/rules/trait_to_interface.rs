//! The PHP rule TRAIT_TO_INTERFACE: A trait becomes an interface under the same name.

use super::prelude::*;

/// A trait changes kind and becomes an interface under the same name.
///
/// Example: `trait Logs` is redeclared as `interface Logs`.
///
/// Breaks users because `use Logs;` inside a class no longer compiles.
///
/// Exceptions: none; the reported kind is the new one.
pub struct TraitToInterface;

impl Compare for TraitToInterface {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_TO_INTERFACE",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "trait {symbol} became an {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became(SymbolKind::Trait, SymbolKind::Interface)
    }
}
