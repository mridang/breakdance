//! The PHP reading of the complete comparison: the API differences PHP counts as safe, beyond the
//! generic ones, and the rules that decide each of them.

use super::facts::php_change::PhpChange;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::unexplained::{Coverage, Generic};
use crate::ir::vocab::SymbolKind;

/// The PHP coverage of the complete comparison. It pairs symbols by the same rules as the named
/// rules and counts a difference as safe in the cases the named rules leave alone.
pub(crate) struct Php;

impl Php {
    /// Whether a parameter type change is safe: the type is wider, so every caller still passes a
    /// value it accepts. Only functions and constructors qualify, since an override of a method
    /// must still accept what the method accepts, and a constructor is not checked against its
    /// parent.
    fn widened(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        (pair.old.is_kind(SymbolKind::Function) || pair.old.is_kind(SymbolKind::Constructor))
            && PhpChange::accepts(field.after(), field.before())
    }
}

impl Coverage for Php {
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ParamRemoved(_) => {
                PhpChange::kept_in_place(pair.old.params(), pair.new.params())
            }
            Field::ParamType(_) => Self::widened(field, pair),
            Field::Value => {
                pair.new.is_kind(SymbolKind::Property)
                    && PhpChange::same_default(field.before(), field.after())
            }
            _ => Generic::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
