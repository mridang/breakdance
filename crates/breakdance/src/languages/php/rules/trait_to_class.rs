//! The PHP rule TRAIT_TO_CLASS: A trait changes kind and becomes a class under the same name.

use super::prelude::*;

/// A trait changes kind and becomes a class under the same name.
///
/// Example: `trait Logs` is redeclared as `class Logs`.
///
/// Breaks users because `use Logs;` inside a class no longer compiles.
///
/// Exceptions: none; the reported kind is the new one.
pub struct TraitToClass;

impl Compare for TraitToClass {
    const SPEC: RuleSpec = RuleSpec {
        id: "TRAIT_TO_CLASS",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "trait {symbol} became a {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became(SymbolKind::Trait, SymbolKind::Class)
    }
}
