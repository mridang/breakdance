//! The Ruby return rule: a method whose declared return type text changes.

use super::prelude::*;

/// Catches a method whose declared return type text changes.
///
/// Example: RBS `() -> String` becoming `() -> Integer` reports `public Method Client#name changed
/// return type from String to Integer`.
///
/// It breaks users because callers that rely on the old return type no longer type-check or behave
/// the same. Exceptions: a method with no declared return type on either side is not compared.
pub(crate) struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "public {kind} {symbol} changed return type from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).callable_hits(|pair| {
            let (from, to) = (pair.old.returns()?, pair.new.returns()?);
            (from != to).then(|| RubyChange::transition(pair, from, to))
        })
    }
}
