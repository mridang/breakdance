//! The Ruby removal rule: a public member that is gone, unless a superclass still provides it.

use super::prelude::*;

/// Catches a public method or property that disappears from its class and is not still reachable.
///
/// Example: old `class Client; def run; end; end`, new `class Client; end` reports `public Method
/// Client#run was removed`, but when `class Client < Base` and `Base` still defines `run` in the
/// new snapshot, nothing is reported.
///
/// It breaks users because every call to the removed member raises `NoMethodError`. Exceptions: a
/// member that an ancestor still defines in the new snapshot, and a member that only moved to the
/// other scope (`A#m` to `A.m`, see `MEMBER_STATIC_ADDED`).
pub(crate) struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).removed()
    }
}
