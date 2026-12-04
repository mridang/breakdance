//! OBJECT_DECLARATION_REMOVED: a public member at a path the old snapshot had is gone from the new
//! one.

use super::prelude::*;

/// OBJECT_DECLARATION_REMOVED: a public member at a path the old snapshot had is gone from the new
/// one.
///
/// Example: old `export function greet(name: string): string`, new has nothing at `greet`.
/// Why: every import and call of the removed name stops compiling.
/// Exceptions: members under a non-public ancestor, and members whose container is not a
/// container on both sides; a changed signature at the same path is not a removal.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let (old, new) = (change.old(), change.new());
        let removed = old.public_members(new).into_iter();
        Hit::first_per_detail(
            removed
                .filter(|m| !new.has_path(&m.path()))
                .map(|m| m.hit(""))
                .collect(),
        )
    }
}
