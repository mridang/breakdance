//! The Dart rule that a shared public symbol is marked internal.

use super::prelude::*;

/// INTERNAL_MARKED catches a shared public symbol that gains `@internal` or `@visibleForTesting`.
///
/// Example: `class Cache {}` becomes `@internal class Cache {}`. Code outside the package that
/// uses `Cache` gets a lint, and the analyzer may refuse it later.
///
/// It is a review finding, not a break: Dart enforces the marker only as a lint, so the code still
/// compiles.
pub struct InternalMarked;

impl Compare for InternalMarked {
    const SPEC: RuleSpec = RuleSpec {
        id: "INTERNAL_MARKED",
        severity: Severity::Review,
        category: Category::Modifier,
        codes: &[Code::AccessReduced],
        message: "public {symbol} is marked internal",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let before = pair.old.visibility_text().unwrap_or("(none)");
            (!pair.old.is_internal() && pair.new.is_internal())
                .then(|| Hit::about(pair.new, "internal".to_string()).change(before, "internal"))
        })
    }
}
