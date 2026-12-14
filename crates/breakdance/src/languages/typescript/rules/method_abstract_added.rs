//! METHOD_ABSTRACT_ADDED: a method gains `abstract`.

use super::prelude::*;

/// METHOD_ABSTRACT_ADDED: a method gains `abstract`.
///
/// Example: old `run(): void { }`, new `abstract run(): void;`.
/// Why: subclasses that do not implement the method stop compiling.
/// Exceptions: a method that was already abstract, and functions that are not methods.
pub struct MethodAbstractAdded;

impl Compare for MethodAbstractAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_ABSTRACT_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{symbol} became abstract",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            (pair.new.is_kind(SymbolKind::Method) && pair.gained(Modifier::Abstract))
                .then(|| pair.new.hit("").modifier("abstract"))
        })
    }
}
