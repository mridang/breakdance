//! The Swift reading of the complete comparison: the field changes that the named Swift rules
//! allow are safe here too, so the two never disagree about a change.

use super::facts::member::Member;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The Swift coverage of the complete comparison. It pairs symbols by qualified name, the way the
/// named Swift rules pair them, and counts a `final` that is added to a symbol which was not
/// `open` as safe, as CLASS_FINAL_ADDED and MEMBER_FINAL_ADDED judge it.
pub(crate) struct Swift;

impl Coverage for Swift {
    /// Only an `open` symbol can be subclassed or overridden outside its module, so gaining
    /// `final` breaks nothing when the old symbol was not `open`. Every other difference is judged
    /// by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ModifierAdded if field.after() == "final" => !pair.old.is_open(),
            _ => Generic::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
