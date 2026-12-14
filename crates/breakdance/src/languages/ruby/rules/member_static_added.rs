//! The Ruby member scope rule: a public instance method or property that becomes a singleton
//! member.

use super::prelude::*;

/// Catches a public instance method or property that becomes a singleton member.
///
/// Example: old `def build`, new `def self.build` reports `public Method Client#build became
/// static`.
///
/// It breaks users because `client.build` raises `NoMethodError` once the member is a singleton
/// one. Exceptions: a member with no twin in the other scope is not a scope change and is left to
/// `OBJECT_DECLARATION_REMOVED`.
pub(crate) struct MemberStaticAdded;

impl Compare for MemberStaticAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_STATIC_ADDED",
        severity: Severity::Breaking,
        category: Category::Modifier,
        codes: &[Code::ModifierAdded],
        message: "public {kind} {symbol} became static",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change)
            .scope_changes("#")
            .into_iter()
            .map(|hit| hit.modifier("static"))
            .collect()
    }
}
