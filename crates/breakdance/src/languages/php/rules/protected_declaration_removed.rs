//! The PHP rule PROTECTED_DECLARATION_REMOVED: A protected member of a class that can be extended
//! is gone from the new snapshot.

use super::prelude::*;
use crate::ir::vocab::Visibility;

/// A protected constant, property or method of a class that is not final, which the new snapshot
/// no longer declares while its class still exists. A subclass may use the member, so removing it
/// breaks that subclass.
///
/// Example: `protected $p` is deleted from `class A`, where `class B extends A` reads `$this->p`.
///
/// Breaks every subclass that uses the member, which now fails when it reads or calls it.
///
/// Exceptions: a member of a final class is not reachable from outside, so it is not reported. A
/// class that is itself removed is reported by OBJECT_DECLARATION_REMOVED, not for each member.
pub struct ProtectedDeclarationRemoved;

impl Compare for ProtectedDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "PROTECTED_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "protected {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let php = PhpChange::of(change);
        change
            .base()
            .symbols()
            .iter()
            .filter(|symbol| symbol.visibility() == Some(Visibility::Protected))
            .filter(|symbol| php.is_api(symbol))
            .filter(|symbol| {
                symbol
                    .parent()
                    .is_some_and(|owner| change.head().declares(owner))
            })
            .filter(|symbol| !change.head().declares(symbol.qualified()))
            .map(Hit::at)
            .collect()
    }
}
