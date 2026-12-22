//! The return-type rule: the written return type of a public callable.

use super::prelude::*;

/// RETURN_TYPE_CHANGED catches a public callable whose return type changes or disappears.
///
/// Old: `public func count() -> Int`. New: `public func count() -> Int64`, or no return type at
/// all. Code that uses the result as an `Int` stops compiling.
///
/// It breaks users because callers depend on the type they receive. Exceptions: a callable that had
/// no return type on the old side is not reported when the new side adds one.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "public {symbol} changed its return type from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.pair_hits(|pair| {
            let (from, to) = pair.return_transition()?;
            if types::narrowed(change, pair, from, to) {
                return None;
            }
            Some(
                Hit::at(pair.new)
                    .change(from, to)
                    .with("from", from)
                    .with("to", to),
            )
        })
    }
}
