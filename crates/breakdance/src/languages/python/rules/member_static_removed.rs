//! MEMBER_STATIC_REMOVED: a static method, a classmethod or a class attribute becomes an instance
//! member, so the class no longer reaches it.
use super::prelude::*;

/// Catches a static method, a classmethod or a class attribute that becomes an instance member.
/// Old: `@staticmethod def m()`, or `class C: a = 1`; new: `def m(self)`, or `self.a = 1` only.
/// Calls such as `Class.m()` or a read of `Class.a` that worked before fail.
/// Exceptions: a member whose scope does not change, and an instance member that becomes static
/// (see `MemberStaticAdded`).
pub struct MemberStaticRemoved;

impl Compare for MemberStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "member {symbol} changed scope: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let py = PyChange::of(change);
        let methods = py.hits(MemberPair::is_function, |pair| {
            Scope::change(pair, |scope| scope == Scope::Instance)
                .into_iter()
                .collect()
        });
        let attributes = py.hits(MemberPair::is_attribute, |pair| {
            Scope::change(pair, |scope| scope == Scope::Instance)
                .into_iter()
                .collect()
        });
        methods.into_iter().chain(attributes).collect()
    }
}
