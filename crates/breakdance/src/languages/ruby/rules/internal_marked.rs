//! The Ruby rule that a public symbol is marked internal in its documentation.

use super::prelude::*;

/// INTERNAL_MARKED catches a public symbol that gains an internal marker in its documentation.
///
/// Example: a class whose YARD comment gains `@api private` or `:nodoc:` becomes internal, so
/// callers that use it are using a symbol the author no longer offers.
///
/// It is a review finding, not a break: Ruby does not enforce the marker, so the code still runs.
pub(crate) struct InternalMarked;

impl Compare for InternalMarked {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERNAL_MARKED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::AccessReduced],
        message: "public {kind} {symbol} is marked internal",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).hits(|pair| {
            (pair.old.is_public() && !pair.old.is_internal() && pair.new.is_internal())
                .then(|| RubyChange::hit(pair).change("public", "internal"))
        })
    }
}
