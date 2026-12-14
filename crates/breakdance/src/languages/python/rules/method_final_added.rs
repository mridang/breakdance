//! METHOD_FINAL_ADDED: a method of a class gains `@final`.

use super::prelude::*;

/// Catches a method that gains `@typing.final`.
/// Old: `def m(self)` in a class; new: `@final def m(self)`.
/// Type checkers reject every subclass that overrides the method.
/// Exceptions: a method already final, and a method outside a class.
pub struct MethodFinalAdded;

impl Compare for MethodFinalAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "METHOD_FINAL_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "method {symbol} became final",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let py = PyChange::of(change);
        py.pairs()
            .into_iter()
            .filter(|pair| pair.is_function() && py.in_class(pair))
            .filter(|pair| !pair.old.has_modifier("final") && pair.new.has_modifier("final"))
            .map(|pair| Hit::named(pair.new).modifier("final"))
            .collect()
    }
}
