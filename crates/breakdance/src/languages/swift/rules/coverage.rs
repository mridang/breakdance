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
            Field::ModifierRemoved if field.before() == "let" => true,
            Field::ModifierAdded if field.after() == "indirect" => true,
            Field::TypeParams => only_loosened(pair),
            _ => Generic::safe(field, pair),
        }
    }

    /// A method that stops being `mutating` still works for every caller, but a protocol
    /// requirement that stops being `mutating` no longer accepts a `mutating` witness, so that one
    /// is judged by the generic rules.
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let container = pair
            .old
            .parent()
            .and_then(|parent| change.old().get(parent));
        match field.field() {
            Field::ModifierRemoved if field.before() == "mutating" => {
                !container.is_some_and(|c| c.is_kind(SymbolKind::Protocol))
            }
            _ => Self::safe(field, pair),
        }
    }
}

/// Whether the type parameters of the pair keep their names, order and defaults, and every bound
/// the new side writes was already written on the old side. A bound that is dropped lets callers
/// pass more types, so existing calls still compile.
fn only_loosened(pair: SymbolPair<'_>) -> bool {
    let (old, new) = (
        pair.old.shape().type_params(),
        pair.new.shape().type_params(),
    );
    old.len() == new.len()
        && old.iter().zip(new).all(|(was, now)| {
            was.name() == now.name()
                && was.default() == now.default()
                && now
                    .bounds()
                    .iter()
                    .all(|bound| was.bounds().contains(bound))
        })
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
