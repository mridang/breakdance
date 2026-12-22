//! The Swift reading of the complete comparison: the field changes that the named Swift rules
//! allow are safe here too, so the two never disagree about a change.

use super::facts::api::SwiftChange;
use super::facts::member::Member;
use super::facts::param::ParamPair;
use super::facts::types;
use super::type_supertype_removed::is_given_to_plain_enums;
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
            Field::ModifierRemoved if field.before() == "static" => pair.new.has_modifier("class"),
            Field::ModifierAdded if field.after() == "class" => pair.old.has_modifier("static"),
            Field::ModifierAdded if field.after() == "static" => pair.old.has_modifier("class"),
            Field::ModifierAdded if field.after() == "indirect" => true,
            Field::ModifierAdded if field.after() == "weak" => true,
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
            .and_then(|parent| change.base().get(parent));
        let renames = || types::Renames::of(change, pair);
        match field.field() {
            Field::SupertypeRemoved => is_given_to_plain_enums(change, pair, field.before()),
            Field::ModifierAdded if field.after() == "lazy" => {
                !container.is_some_and(|c| c.is_kind(SymbolKind::Struct))
            }
            Field::ModifierRemoved if field.before() == "mutating" => {
                !container.is_some_and(|c| c.is_kind(SymbolKind::Protocol))
            }
            Field::ParamType(at) => {
                match (pair.old.parameter_at(*at), pair.new.parameter_at(*at)) {
                    (Some(old), Some(new)) => {
                        let matched = ParamPair {
                            symbol: pair,
                            old,
                            new,
                        };
                        types::shift_of(&renames(), matched).is_some()
                    }
                    _ => false,
                }
            }
            Field::ParamDefault(_) => {
                types::same_default(field.before(), field.after()) || Self::safe(field, pair)
            }
            Field::Returns => types::narrowed(change, pair, field.before(), field.after()),
            Field::Kind => change.is_kept_as_alias(pair),
            Field::Type => {
                change.is_kept_as_alias(pair) || renames().same(field.before(), field.after())
            }
            _ => Self::safe(field, pair),
        }
    }
}

/// Whether the type parameters of the pair keep their order and defaults, and every bound the new
/// side writes was already written on the old side. A renamed parameter is the same parameter: a
/// caller cannot name it, apart from specialising a type by position. A bound that is dropped lets callers
/// pass more types, so existing calls still compile.
fn only_loosened(pair: SymbolPair<'_>) -> bool {
    let (old, new) = (
        pair.old.shape().type_params(),
        pair.new.shape().type_params(),
    );
    old.len() == new.len()
        && old.iter().zip(new).all(|(was, now)| {
            was.default() == now.default()
                && now.bounds().iter().all(|bound| {
                    was.bounds().contains(bound)
                        || was.bounds().iter().any(|held| types::refines(held, bound))
                })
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
