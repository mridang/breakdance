//! MEMBER_STATIC_ADDED: a method that took its receiver becomes a static method or a classmethod.

use super::prelude::*;

/// Catches an instance method that becomes a static method or a classmethod, so it no longer takes
/// the receiver. Old: `def m(self)`; new: `@staticmethod def m()`. Calls through an instance, such
/// as `obj.m()`, no longer bind the receiver as the first argument. Exceptions: a member whose
/// scope does not change, and a move from static to classmethod is reported here too.
pub struct MemberStaticAdded;

impl Compare for MemberStaticAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded, Code::ModifierRemoved],
        message: "member {symbol} changed scope: {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        PyChange::of(change).hits(MemberPair::is_function, |pair| {
            Scope::change(pair, |scope| scope != Scope::Instance)
                .into_iter()
                .collect()
        })
    }
}
