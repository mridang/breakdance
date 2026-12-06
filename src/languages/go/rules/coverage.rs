//! The Go reading of the complete comparison: a change of alias, or of pointer receiver, that
//! leaves every Go caller working is safe here, the way the named Go rules judge it.

use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The Go coverage of the complete comparison. It pairs symbols by qualified name, as the named Go
/// rules do, and counts two changes as safe that the generic rules do not allow.
pub(crate) struct Go;

impl Coverage for Go {
    /// A defined type that becomes an alias of the type it was defined from keeps every caller
    /// working, and so does a pointer receiver that becomes a value receiver: the value methods
    /// are in the method set of the pointer too. Every other change is judged by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ModifierAdded if field.after() == "alias" => true,
            Field::ModifierRemoved if matches!(field.before(), "defined" | "pointer-receiver") => {
                true
            }
            _ => Generic::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
