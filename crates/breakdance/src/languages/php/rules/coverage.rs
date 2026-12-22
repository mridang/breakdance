//! The PHP reading of the complete comparison: the API differences PHP counts as safe, beyond the
//! generic ones, and the rules that decide each of them.

use super::facts::php_change::PhpChange;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::unexplained::{Coverage, Generic};
use crate::ir::vocab::{Modifier, SymbolKind};

/// The PHP coverage of the complete comparison. It pairs symbols by the same rules as the named
/// rules and counts a difference as safe in the cases the named rules leave alone.
pub(crate) struct Php;

impl Php {
    /// Whether a parameter type change is safe: the rule PARAMETER_TYPE_CHANGED would not report
    /// it. The implementers of an abstract method are bound, so any change there is reported. An
    /// interface's method is bound too, but the rule reports every change on it, so the symbol is
    /// never compared here.
    fn widened(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        let binds = pair.old.has_modifier(Modifier::Abstract.as_str());
        !PhpChange::type_reported(binds, field.after(), field.before())
    }
}

impl Coverage for Php {
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ParamRemoved(at) => {
                let optional = usize::try_from(*at)
                    .ok()
                    .and_then(|at| pair.old.params().get(at))
                    .is_none_or(|param| param.is_optional());
                optional && PhpChange::kept_in_place(pair.old.params(), pair.new.params())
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
