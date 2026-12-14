//! The PHP rule CLASS_TO_TRAIT: A class changes kind and becomes a trait under the same name.

use super::prelude::*;

/// A class changes kind and becomes a trait under the same name.
///
/// Example: `class Repo` is redeclared as `trait Repo`.
///
/// Breaks users because `new Repo()` and `extends Repo` no longer compile.
///
/// Exceptions: none; the reported kind is the new one.
pub struct ClassToTrait;

impl Compare for ClassToTrait {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_TO_TRAIT",
        severity: Severity::Breaking,
        category: Category::Kind,
        codes: &[Code::DeclarationKindChanged],
        message: "class {symbol} became a {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).became(SymbolKind::Class, SymbolKind::Trait)
    }
}
