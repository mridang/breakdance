//! The static rules: a method or property gains or loses `static`, so the way it is called changes.

use super::prelude::*;

/// MEMBER_STATIC_REMOVED catches a static method or property that loses `static`.
///
/// Old: `public static func make()`. New: `public func make()`. A call such as `Type.make()` stops
/// compiling.
///
/// It breaks users because the member is no longer reachable on the type. Exceptions: a member that
/// was never static, and one that stays static, is not reported.
pub struct MemberStaticRemoved;

impl Compare for MemberStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public {symbol} became an instance member",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed(|pair| {
            (pair.new.is_method_or_property() && pair.old.is_static() && !pair.new.is_static())
                .then(|| Hit::at(pair.new).modifier("static"))
        })
    }
}
