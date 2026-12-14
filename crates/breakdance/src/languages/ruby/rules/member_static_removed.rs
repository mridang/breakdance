//! The Ruby member scope rule: a public singleton method or property that becomes an instance
//! member.

use super::prelude::*;

/// Catches a public singleton method or property that becomes an instance member.
///
/// Example: old `def self.build`, new `def build` reports `public Method Client.build became an
/// instance member`.
///
/// It breaks users because `Client.build` raises `NoMethodError` once the member is an instance
/// one. Exceptions: a member with no twin in the other scope is not a scope change and is left to
/// `OBJECT_DECLARATION_REMOVED`.
pub(crate) struct MemberStaticRemoved;

impl Compare for MemberStaticRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_REMOVED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierRemoved],
        message: "public {kind} {symbol} became an instance member",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change)
            .scope_changes(".")
            .into_iter()
            .map(|hit| hit.modifier("static"))
            .collect()
    }
}
