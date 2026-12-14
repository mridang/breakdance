//! The Dart rule that an instance member of a shared type became static.

use super::prelude::*;

/// A shared member that was an instance member and is now static, so `obj.member` stops
/// compiling.
///
/// Example: `int size()` becomes `static int size()`. Callers on an instance stop compiling.
pub struct MemberStaticAdded;

impl Compare for MemberStaticAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became static ({detail})",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).gained(None, "static", "instance -> static")
    }
}
