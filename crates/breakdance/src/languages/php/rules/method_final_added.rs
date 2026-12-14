//! The PHP rule METHOD_FINAL_ADDED: A method gains the `final` modifier.

use super::prelude::*;

/// A method gains the `final` modifier.
///
/// Example: `public function run()` becomes `final public function run()`.
///
/// Breaks users whose subclasses override the method, since the override no longer compiles.
///
/// Exceptions: none.
pub struct MethodFinalAdded;

impl Compare for MethodFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "method {symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).gained(SymbolKind::Method, Modifier::Final)
    }
}
