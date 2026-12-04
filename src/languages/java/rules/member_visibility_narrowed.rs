//! The MEMBER_VISIBILITY_NARROWED breakage rule, one of the Java rules over the IR.

use super::prelude::*;

/// Catches a public or protected method, constructor, field, constant or enum constant of a public
/// class that narrows to a lower access level.
/// Example: `public void run()` becomes `private void run()`.
/// It breaks users because callers outside the class can no longer reach the member.
/// Exceptions: members of a non-public container, and members whose kind changed on the same id.
pub struct MemberVisibilityNarrowed;

impl Compare for MemberVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        message: "{kind} {symbol} became less accessible",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let kinds = [
            SymbolKind::Method,
            SymbolKind::Field,
            SymbolKind::Constant,
            SymbolKind::Constructor,
            SymbolKind::EnumMember,
        ];
        let containers = change.old().public_symbols();
        let members = containers.flat_map(|container| change.old().children(container.qualified()));
        let found = members.filter(|old| {
            let new = change.new().get(old.qualified());
            old.is_any(&kinds)
                && new.is_some_and(|new| old.shares_kind(new, &kinds) && old.narrows_to(new))
        });
        change.report(found.collect())
    }
}
