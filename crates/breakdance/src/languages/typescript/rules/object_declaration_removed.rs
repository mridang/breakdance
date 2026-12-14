//! OBJECT_DECLARATION_REMOVED: a public or protected member at a path the old snapshot had is gone
//! from the new one.

use super::prelude::*;

/// OBJECT_DECLARATION_REMOVED: a public or protected member at a path the old snapshot had is gone
/// from the new one.
///
/// Example: old `export function greet(name: string): string`, new has nothing at `greet`. Or old
/// `protected load(): void` in an exported class, with nothing at `Store.load` in the new one.
/// Why: every import and call of the removed name stops compiling, and so does every subclass that
/// calls or overrides a removed protected member.
/// Exceptions: members under a non-public ancestor, and members whose container is not a
/// container on both sides; a changed signature at the same path is not a removal.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "{visibility} {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let (old, new) = (change.old(), change.new());
        let new_paths = Paths::of(new);
        let removed = old.public_members(new).into_iter();
        Hit::first_per_detail(
            removed
                .filter(|m| !new_paths.has(m.container(), m.name()))
                .map(|m| m.hit("").with("visibility", m.visibility_word()))
                .collect(),
        )
    }
}
