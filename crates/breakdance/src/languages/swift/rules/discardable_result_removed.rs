//! The annotation rule: a public callable loses `@discardableResult`.

use super::prelude::*;
use crate::ir::rules::core::symbol::Symbol;

/// DISCARDABLE_RESULT_REMOVED catches a public callable that drops `@discardableResult`.
///
/// Old: `@discardableResult public func save() -> Bool`. New: `public func save() -> Bool`. Calls
/// that ignore the result now produce an unused-result warning.
///
/// It is a review finding, not a break: the code still compiles, but a build that treats warnings
/// as errors fails. Exceptions: a callable that never had the attribute is not reported, and neither
/// is one that now returns nothing, since there is no result left to use.
pub struct DiscardableResultRemoved;

impl Compare for DiscardableResultRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "DISCARDABLE_RESULT_REMOVED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {kind} {symbol} lost @discardableResult",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.callable_hits(|pair| {
            (pair.old.is_discardable() && !pair.new.is_discardable() && returns_value(pair.new))
                .then(|| Hit::at(pair.new).modifier("must-use"))
        })
    }
}

/// Whether the callable returns a value, so a caller has a result to use. A callable with no return
/// type, `Void` or `()` returns nothing.
fn returns_value(callable: &Symbol) -> bool {
    callable
        .returns()
        .is_some_and(|text| !matches!(text.trim(), "Void" | "()"))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "discardable_result_removed.test.rs"]
mod tests;
