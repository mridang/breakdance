//! The Dart rule that the return type of a shared callable changed in a way callers cannot absorb.

use super::prelude::*;

/// A return type that is no longer accepted by the callers that read the old one. A widening
/// return is accepted, and a record type is always breaking.
///
/// Example: `int size()` becomes `String size()`. Code that uses the result as an `int` stops
/// compiling.
pub struct ReturnTypeChanged;

impl Compare for ReturnTypeChanged {
    const SPEC: RuleSpec = RuleSpec {
        id: "RETURN_TYPE_CHANGED",
        severity: Severity::Breaking,
        category: Category::Type,
        codes: &[Code::ReturnTypeChanged],
        message: "public {symbol} changed its return type {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let dart = DartChange::of(change);
        dart.facts_of(|pair| {
            let (old, new) = (pair.old.returns()?, pair.new.returns()?);
            let breaks = TypeChange::new(old, new, dart.hierarchy()).breaks_readers();
            (old != new && !DartChange::spelled_alike(change, old, new) && breaks)
                .then(|| Hit::about(pair.new, format!("{old} -> {new}")).change(old, new))
        })
    }
}
