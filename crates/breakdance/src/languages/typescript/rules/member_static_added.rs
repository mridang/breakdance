//! MEMBER_STATIC_ADDED: an instance member gains `static`.

use super::prelude::*;

/// MEMBER_STATIC_ADDED: an instance member gains `static`.
///
/// Example: old `  greet(): string`, new `  static greet(): string`.
/// Why: `obj.greet()` stops compiling.
/// Exceptions: members that are static on both sides, and kinds other than callables and
/// properties.
pub struct MemberStaticAdded;

impl Compare for MemberStaticAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "{symbol} became static",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            (pair.both_satisfy(Group::is_member_group) && pair.gained(Modifier::Static))
                .then(|| pair.new.hit("").modifier("static"))
        })
    }
}
