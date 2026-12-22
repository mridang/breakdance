//! The PHP rule FUNCTION_REMOVED: A free function of the old snapshot is gone from the new one.

use super::prelude::*;

/// A free function that the new snapshot no longer declares. phpDocumentor's HTML leaves out a
/// function marked `@internal`, so a function that vanishes may have been made internal instead;
/// both break the callers that still use it.
///
/// Example: `function b() {}` is deleted, or it gains `@internal` and its page disappears.
///
/// Breaks every caller, which now fails with an undefined function error.
///
/// Exceptions: none. A function that was already `@internal` is not in the old snapshot.
pub struct FunctionRemoved;

impl Compare for FunctionRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "FUNCTION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "function {symbol} was removed or marked @internal",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .base()
            .symbols()
            .iter()
            .filter(|symbol| symbol.is_kind(SymbolKind::Function))
            .filter(|symbol| symbol.parent().is_none())
            .filter(|symbol| !change.head().declares(symbol.qualified()))
            .map(Hit::at)
            .collect()
    }
}
