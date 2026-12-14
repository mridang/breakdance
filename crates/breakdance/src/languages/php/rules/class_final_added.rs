//! The PHP rule CLASS_FINAL_ADDED: A class gains the `final` modifier.

use super::prelude::*;

/// A class gains the `final` modifier.
///
/// Example: `class Repo {}` becomes `final class Repo {}`.
///
/// Breaks users because any subclass of `Repo` no longer compiles.
///
/// Exceptions: only classes present in both snapshots are compared.
pub struct ClassFinalAdded;

impl Compare for ClassFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CLASS_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "class {symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).gained(SymbolKind::Class, Modifier::Final)
    }
}
