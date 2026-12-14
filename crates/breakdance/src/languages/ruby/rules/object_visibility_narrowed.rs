//! The Ruby visibility rule: a public member that is narrowed to protected or private.

use super::prelude::*;

/// Catches a public member that becomes protected or private.
///
/// Example: old `def secret` (public), new `private def secret` reports `public Method
/// Client#secret was narrowed from public to private`.
///
/// It breaks users because callers that use the member with an explicit receiver now raise
/// `NoMethodError`. Exceptions: widening (private to public) is not reported, and a member whose
/// visibility is unknown on either side is not compared.
pub(crate) struct ObjectVisibilityNarrowed;

impl Compare for ObjectVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
        message: "public {kind} {symbol} was narrowed from {from} to {to}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).hits(|pair| {
            let (from, to) = (pair.old.visibility()?, pair.new.visibility()?);
            let narrowed = pair.new.rank()? < pair.old.rank()?;
            narrowed.then(|| RubyChange::transition(pair, from.as_str(), to.as_str()))
        })
    }
}
