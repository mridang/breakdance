//! The Java reading of the complete comparison: how a removed member is told apart from one the
//! class still inherits, the way the named member rules tell them apart.

use super::facts::inheritance::Inheritance;
use super::facts::member::Member;
use super::type_supertype_removed::TypeSupertypeRemoved;
use crate::ir::rules::core::Change;
use crate::ir::rules::core::change::SymbolPair;
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The Java coverage of the complete comparison. It pairs symbols by qualified name, as every
/// language does, and counts a public symbol as removed only when its class no longer has it, so a
/// member the class still inherits is not a removal (JLS 13.4, as the named member rules read it).
pub(crate) struct Java;

impl Java {
    /// Whether the new side still gives the class of the removed symbol an exposed member with the
    /// same signature, declared or inherited. A subclass that drops its override still inherits
    /// the superclass method, and an interface that gets a method pulled up still has it.
    fn still_inherited(change: &Change, symbol: &Symbol) -> bool {
        symbol.parent().is_some_and(|parent| {
            change
                .new()
                .members(parent)
                .into_iter()
                .any(|member| member.signature() == symbol.signature() && member.is_exposed())
        })
    }
}

impl Coverage for Java {
    fn removed(change: &Change) -> Vec<&Symbol> {
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|symbol| !Self::still_inherited(change, symbol))
            .collect()
    }

    /// `transient` only changes how instances are serialized, never how callers compile or link,
    /// so adding or removing it is safe. A type parameter list that goes from none to some is safe
    /// too: the erasure is unchanged and existing raw uses still compile, with a warning. Every
    /// other difference is judged by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ModifierAdded | Field::ModifierRemoved
                if field.before() == "transient" || field.after() == "transient" =>
            {
                true
            }
            Field::TypeParams if field.before().is_empty() => true,
            _ => Generic::safe(field, pair),
        }
    }

    /// A removed supertype is safe when the new side still reaches it, through one of its new
    /// supertypes, as TYPE_SUPERTYPE_REMOVED judges it.
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        match field.field() {
            Field::SupertypeRemoved => !TypeSupertypeRemoved::drops_a_supertype(change, pair.old),
            _ => Self::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
