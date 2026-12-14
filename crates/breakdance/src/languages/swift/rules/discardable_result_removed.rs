//! The annotation rule: a public callable loses `@discardableResult`.

use super::prelude::*;

/// DISCARDABLE_RESULT_REMOVED catches a public callable that drops `@discardableResult`.
///
/// Old: `@discardableResult public func save() -> Bool`. New: `public func save() -> Bool`. Calls
/// that ignore the result now produce an unused-result warning.
///
/// It is a review finding, not a break: the code still compiles, but a build that treats warnings
/// as errors fails. Exceptions: a callable that never had the attribute is not reported.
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
            (pair.old.is_discardable() && !pair.new.is_discardable())
                .then(|| Hit::at(pair.new).modifier("must-use"))
        })
    }
}
