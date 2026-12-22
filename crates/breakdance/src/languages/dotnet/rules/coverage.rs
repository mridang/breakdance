//! The .NET reading of the complete comparison: an overload that gains optional parameters at the
//! end keeps its symbol, so the old overload pairs with its widened counterpart, the way the named
//! member rules read it.

use super::facts::member::Member;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The .NET coverage of the complete comparison. It pairs an old overload with the widened overload
/// that stands in for it, does not count that overload as removed, and counts a return type change
/// as safe, since .NET reports that change only as a review finding (`RETURN_TYPE_CHANGED`).
pub(crate) struct Dotnet;

impl Dotnet {
    /// The widened counterpart of an old symbol the new side does not declare by name, if the new
    /// side has it as a widened overload.
    fn widened<'a>(change: &'a Change, old: &'a Symbol) -> Option<SymbolPair<'a>> {
        if change.head().declares(old.qualified()) {
            return None;
        }
        old.widened_in(change.head())
            .map(|new| SymbolPair { old, new })
    }
}

impl Coverage for Dotnet {
    fn pairs(change: &Change) -> Vec<SymbolPair<'_>> {
        change
            .public_pairs_by_name()
            .into_iter()
            .chain(
                change
                    .base()
                    .symbols_by_name()
                    .into_iter()
                    .filter(|old| change.base().is_public(old.qualified()))
                    .filter_map(|old| Self::widened(change, old)),
            )
            .collect()
    }

    fn removed(change: &Change) -> Vec<&Symbol> {
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|old| Self::widened(change, old).is_none())
            .collect()
    }

    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::Returns => true,
            _ => Generic::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
