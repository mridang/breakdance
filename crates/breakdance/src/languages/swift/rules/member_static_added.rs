//! The static rules: a method or property gains or loses `static`, so the way it is called changes.

use super::prelude::*;

/// MEMBER_STATIC_ADDED catches an instance method or property that gains `static`.
///
/// Old: `public func make()`. New: `public static func make()`. A call such as `obj.make()` stops
/// compiling.
///
/// It breaks users because the member is called on the type, not on an instance. Exceptions:
/// `class` on a type member counts as static, and a member that was already static is not
/// reported.
pub struct MemberStaticAdded;

impl Compare for MemberStaticAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {symbol} became static",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change.changed(|pair| {
            (pair.new.is_method_or_property() && !pair.old.is_static() && pair.new.is_static())
                .then(|| Hit::at(pair.new).modifier("static"))
        })
    }
}
