//! The removal rule: a public symbol of the old snapshot that is no longer public API.

use super::prelude::*;

/// OBJECT_DECLARATION_REMOVED catches a public symbol that is gone, or no longer public API, in the
/// new snapshot.
///
/// Old: `public func load()` in a public struct. New: the function is deleted, or its struct is
/// `internal`. Callers that use `load()` from outside the module stop compiling.
///
/// It breaks users because every reference from outside the module fails to resolve. Narrowing
/// access to `internal` or lower counts as a removal, since the public API loses the symbol.
/// Exceptions: a symbol inside a type that is not public API was never public API, so it is never
/// reported.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .unpublished_by_name()
            .into_iter()
            .map(Hit::at)
            .collect()
    }
}
