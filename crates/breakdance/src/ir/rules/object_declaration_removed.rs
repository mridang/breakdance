//! OBJECT_DECLARATION_REMOVED: a public symbol in the old snapshot has no symbol with the same
//! qualified name in the new snapshot.

use crate::ir::rule::{Category, Severity};
use crate::ir::rules::core::{Change, Compare, Hit, RuleSpec};
use crate::ir::taxonomy::Code;
use crate::ir::vocab::Visibility;

/// Reports every public symbol of the old snapshot that the new snapshot no longer declares, except a member whose owner is gone too, as the owner's finding covers it. The
/// finding is placed at the nearest location that still exists, as the `Compare` core places it.
pub struct ObjectDeclarationRemoved;

impl Compare for ObjectDeclarationRemoved {
    const SPEC: RuleSpec = RuleSpec {
        id: "OBJECT_DECLARATION_REMOVED",
        severity: Severity::Breaking,
        category: Category::Removed,
        codes: &[Code::DeclarationRemoved],
        message: "public {kind} {symbol} was removed",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        change
            .base()
            .symbols()
            .iter()
            .filter(|symbol| symbol.visibility() == Some(Visibility::Public))
            .filter(|symbol| !change.head().declares(symbol.qualified()))
            .filter(|symbol| {
                symbol
                    .parent()
                    .is_none_or(|owner| change.head().declares(owner))
            })
            .map(Hit::at)
            .collect()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "object_declaration_removed.test.rs"]
mod unit;
