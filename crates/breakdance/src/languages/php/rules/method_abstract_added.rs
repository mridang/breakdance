//! The PHP rule METHOD_ABSTRACT_ADDED: A method gains the `abstract` modifier.

use super::prelude::*;

/// A method gains the `abstract` modifier.
///
/// Example: `public function run() {}` becomes `abstract public function run();`.
///
/// Breaks users who instantiate the class, since subclasses must now implement the method.
///
/// Exceptions: none.
pub struct MethodAbstractAdded;

impl Compare for MethodAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "method {symbol} became {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PhpChange::of(change).gained(SymbolKind::Method, Modifier::Abstract)
    }
}
