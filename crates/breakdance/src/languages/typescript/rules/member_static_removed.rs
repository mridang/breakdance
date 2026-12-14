//! MEMBER_STATIC_REMOVED: a static member loses `static`.

use super::prelude::*;

/// MEMBER_STATIC_REMOVED: a static member loses `static`.
///
/// Example: old `  static greet(): string`, new `  greet(): string`.
/// Why: `Client.greet()` stops compiling.
/// Exceptions: members that are instance members on both sides, and kinds other than callables
/// and properties.
pub struct MemberStaticRemoved;

impl Compare for MemberStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "{symbol} became an instance member",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.grouped_hits(|pair| {
            (pair.both_satisfy(Group::is_member_group) && pair.lost(Modifier::Static))
                .then(|| pair.new.hit("").modifier("static"))
        })
    }
}
