//! The PHP rule CLASS_ABSTRACT_ADDED: A class gains the `abstract` modifier.

use super::prelude::*;

/// A class gains the `abstract` modifier.
///
/// Example: `class Repo {}` becomes `abstract class Repo {}`.
///
/// Breaks users because `new Repo()` no longer compiles.
///
/// Exceptions: only classes present in both snapshots are compared.
pub struct ClassAbstractAdded;

impl Compare for ClassAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "class {symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).gained(SymbolKind::Class, Modifier::Abstract)
    }
}
