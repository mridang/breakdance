//! The Swift reading of the complete comparison: the field changes that the named Swift rules
//! allow are safe here too, so the two never disagree about a change.

use super::facts::api::SwiftChange;
use super::facts::member::Member;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};
use crate::ir::vocab::SymbolKind;

/// The Swift coverage of the complete comparison. It pairs symbols by qualified name, the way the
/// named Swift rules pair them, and counts a `final` that is added to a member which was not
/// `open` as safe, as MEMBER_FINAL_ADDED judges it, but not one added to a class, as CLASS_FINAL_ADDED judges it, and judges the attributes a
/// declaration gains or loses.
pub(crate) struct Swift;

impl Coverage for Swift {
    /// The same pairs the named rules compare, so a defaulted addition is compared, not removed.
    fn pairs(change: &Change) -> Vec<SymbolPair<'_>> {
        change.pairs_with_successors()
    }

    /// The removals OBJECT_DECLARATION_REMOVED reports, so a symbol it leaves out is left out here.
    fn removed(change: &Change) -> Vec<&Symbol> {
        change.unpublished_without_successors()
    }

    /// Only an `open` member can be overridden outside its module, so gaining `final` breaks
    /// nothing when the old member was not `open`. A class is different: DocC does not print
    /// `open`, so a class that becomes final cannot be told from an open one. Every other
    /// difference is judged by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ModifierAdded if field.after() == "final" => {
                !pair.old.is_open() && !pair.new.is_kind(SymbolKind::Class)
            }
            Field::ModifierAdded if field.after().starts_with('@') => {
                !is_global_actor(field.after())
            }
            Field::ModifierRemoved if is_global_actor(field.before()) => true,
            _ => Generic::safe(field, pair),
        }
    }
}

/// Whether an attribute names a global actor such as `@MainActor`, which a caller must hop to.
/// Gaining one breaks callers outside the actor, and losing one frees them; any other attribute
/// that a declaration gains, such as a property wrapper, leaves existing callers working.
fn is_global_actor(attribute: &str) -> bool {
    attribute.starts_with('@') && attribute.ends_with("Actor")
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
