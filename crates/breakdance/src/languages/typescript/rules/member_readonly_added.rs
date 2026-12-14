//! MEMBER_READONLY_ADDED: an existing property gains `readonly`.

use super::prelude::*;

/// MEMBER_READONLY_ADDED: an existing property gains `readonly`.
///
/// Example: old `name: string;`, new `readonly name: string;`.
/// Why: assignments to the property stop compiling.
/// Exceptions: a property that was already readonly, and members that are not properties.
pub struct MemberReadonlyAdded;

impl Compare for MemberReadonlyAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_READONLY_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ModifierAdded],
        message: "{symbol} became readonly",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            (pair.both_are(Group::Property) && pair.gained(Modifier::Readonly))
                .then(|| pair.new.hit("readonly").modifier("read-only"))
        })
    }
}
