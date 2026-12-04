//! MEMBER_STATIC_REMOVED: a static method or a classmethod becomes an instance method, so it now
//! expects a receiver.

use super::prelude::*;

/// Catches a static method or a classmethod that becomes an instance method, so it now expects a
/// receiver.
/// Old: `@staticmethod def m()`; new: `def m(self)`.
/// Calls such as `Class.m()` that worked before fail because the receiver is missing.
/// Exceptions: a member whose scope does not change, and an instance method that becomes static
/// (see `MemberStaticAdded`).
pub struct MemberStaticRemoved;

impl Compare for MemberStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        message: "member {symbol} changed scope: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).hits(MemberPair::is_function, |pair| {
            Scope::change(pair, |scope| scope == Scope::Instance)
        })
    }
}
