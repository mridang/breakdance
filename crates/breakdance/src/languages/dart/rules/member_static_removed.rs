//! The Dart rule that a static member of a shared type became an instance member.

use super::prelude::*;

/// A shared static member that is an instance member in the new snapshot, so `Type.member` stops
/// compiling.
///
/// Example: `static int size()` becomes `int size()`. Callers that use `Type.size()` stop
/// compiling.
pub struct MemberStaticRemoved;

impl Compare for MemberStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public {symbol} became an instance member ({detail})",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let dropped = pair.old.has_modifier("static") && !pair.new.has_modifier("static");
            dropped
                .then(|| Hit::about(pair.new, "static -> instance".to_string()).modifier("static"))
        })
    }
}
