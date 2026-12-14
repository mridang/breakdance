//! The PHP rule CONSTANT_FINAL_ADDED: A class constant gains the `final` modifier.

use super::prelude::*;

/// A class constant gains the `final` modifier.
///
/// Example: `const LIMIT = 10;` becomes `final public const LIMIT = 10;`.
///
/// Breaks users whose subclasses override the constant, since the override no longer compiles.
///
/// Exceptions: none.
pub struct ConstantFinalAdded;

impl Compare for ConstantFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "CONSTANT_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "constant {symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).gained(SymbolKind::Constant, Modifier::Final)
    }
}
