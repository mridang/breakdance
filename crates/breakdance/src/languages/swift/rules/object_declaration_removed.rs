//! The removal rule: a public symbol of the old snapshot that is no longer public API.

use super::facts::member::Member;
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
/// reported. A method whose argument list only grew by defaulted parameters is not a removal, since
/// `stop(down:)` becomes `stop(down:removeOrphans:)` and every call still compiles.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .unpublished_without_successors()
            .into_iter()
            .map(|old| match change.head().get(old.qualified()) {
                // The new snapshot declares the inherited member under the removed overload's
                // name, so placing by name would give that member's location.
                Some(new) if new.is_synthesized() => Hit::at(old).located_at_base(old),
                _ => Hit::at(old),
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "object_declaration_removed.test.rs"]
mod tests;
