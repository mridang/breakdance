//! The MEMBER_VISIBILITY_NARROWED breakage rule, one of the Java rules over the IR.

use super::prelude::*;
use crate::ir::vocab::Visibility;

/// Catches a public or protected method, constructor, field, constant or enum constant of a public
/// class that narrows to a lower access level.
/// Example: `public void run()` becomes `private void run()`.
/// It breaks users because callers outside the class can no longer reach the member.
/// Exceptions: members of a non-public container, members whose kind changed on the same id, and
/// protected members of a final class, which no subclass can reach.
pub struct MemberVisibilityNarrowed;

impl Compare for MemberVisibilityNarrowed {
    const SPEC: RuleSpec = RuleSpec {
        id: "MEMBER_VISIBILITY_NARROWED",
        severity: Severity::Breaking,
        category: Category::Narrowed,
        codes: &[Code::AccessReduced],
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
        let containers = change.base().public_symbols();
        let members = containers.flat_map(|container| {
            let subclassable = !container.has_modifier("final");
            change
                .base()
                .children(container.qualified())
                .into_iter()
                .map(move |member| (member, subclassable))
        });
        let found = members.filter(|&(old, subclassable)| {
            let new = change.head().get(old.qualified());
            let reachable = subclassable || old.visibility() == Some(Visibility::Public);
            old.is_any(&kinds)
                && reachable
                && new.is_some_and(|new| old.shares_kind(new, &kinds) && old.narrows_to(new))
        });
        let pairs = found.filter_map(|(old, _)| {
            let new = change.head().get(old.qualified())?;
            Some(SymbolPair { old, new })
        });
        fill_pairs(pairs.collect(), |hit, pair| {
            hit.change(
                pair.old.visibility_text().unwrap_or("(none)"),
                pair.new.visibility_text().unwrap_or("(none)"),
            )
        })
    }
}
