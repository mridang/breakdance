//! The Ruby removal rule: a public or protected member that is gone, unless an ancestor or a mixin
//! still provides it.

use super::prelude::*;

/// Catches a public or protected method or property that disappears from its class and is not still
/// reachable.
///
/// Example: old `class Client; def run; end; end`, new `class Client; end` reports `public Method
/// Client#run was removed`, but when `class Client < Base` and `Base` still defines `run` in the
/// new snapshot, nothing is reported.
///
/// It breaks users because every call to the removed member raises `NoMethodError`. A protected
/// member is reported too: subclasses call it, and a documentation run that hides private members
/// shows a protected member made private as one that is gone. Exceptions: a member that an
/// ancestor, or a module that the class or an ancestor includes (or extends, for a singleton
/// member), still defines in the new snapshot as visibly and with no more required parameters; and
/// a member that only moved to the other scope (`A#m` to `A.m`, see `MEMBER_STATIC_ADDED`).
pub(crate) struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "{kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        RubyChange::of(change).removed()
    }
}
