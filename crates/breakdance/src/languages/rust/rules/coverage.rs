//! The Rust reading of the complete comparison: a result change and an `async` change are judged
//! the way RETURN_TYPE_CHANGED judges them, so the two never disagree about a change.

use super::facts::{
    Transition, added_for_impl_args, loosened, same_under_defaults, same_written, widened_argument,
};
use super::return_type_changed::ReturnTypeChanged;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The Rust coverage of the complete comparison. It pairs symbols by qualified name, as the named
/// Rust rules do, and leaves every other change to the generic safe rules.
pub(crate) struct Rust;

impl Coverage for Rust {
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        match field.field() {
            Field::Type => Self::type_safe(field, pair, change),
            _ => Self::safe(field, pair),
        }
    }

    /// A result change, or an `async` change that moves the result into or out of a future, is
    /// safe whenever RETURN_TYPE_CHANGED has nothing to report for the pair. That includes a bare
    /// `impl Future`, whose output the page does not write, so there is nothing to compare.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::Returns => Self::result_safe(pair),
            Field::ModifierAdded if matches!(field.after(), "const" | "default") => true,
            Field::ModifierRemoved if field.before() == "non_exhaustive" => true,
            Field::ParamType(_) => {
                same_written(pair.old, pair.new, field.before(), field.after())
                    || widened_argument(field.before(), field.after())
            }
            Field::TypeParams => {
                loosened(pair.old, pair.new) || added_for_impl_args(pair.old, pair.new)
            }
            Field::ModifierAdded | Field::ModifierRemoved
                if field.before() == "async" || field.after() == "async" =>
            {
                Self::result_safe(pair)
            }
            _ => Generic::safe(field, pair),
        }
    }
}

impl Rust {
    /// A member type that names a defaulted const parameter of its container is the same type as
    /// the one that spells the default, so it is safe; every other change is judged by `safe`.
    fn type_safe(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let container = pair.new.parent().and_then(|name| change.new().get(name));
        same_under_defaults(container, field.before(), field.after())
    }
    /// Whether RETURN_TYPE_CHANGED would stay silent about the pair: either nothing is compared,
    /// or the compared results are equal.
    fn result_safe(pair: SymbolPair<'_>) -> bool {
        match ReturnTypeChanged::compared(pair.old, pair.new) {
            None => true,
            Some((before, after)) => {
                Transition::between(None, Some(&before), Some(&after)).is_none()
            }
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
