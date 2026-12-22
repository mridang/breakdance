//! The Rust reading of the complete comparison: a result change and an `async` change are judged
//! the way RETURN_TYPE_CHANGED judges them, so the two never disagree about a change.

use super::facts::{
    DiscriminantValue, Transition, added_for_impl_args, implementable, lifetimes_dropped, loosened,
    names_dropped_parameter, relaxed_argument, same_member_type, same_value, same_with_owner,
    same_written, widened_argument,
};
use super::object_declaration_removed::ObjectDeclarationRemoved;
use super::parameter_type_widened::ParameterTypeWidened;
use super::return_type_changed::ReturnTypeChanged;
use crate::ir::rules::core::Compare;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// The Rust coverage of the complete comparison. It pairs symbols by qualified name, as the named
/// Rust rules do, and leaves every other change to the generic safe rules.
pub(crate) struct Rust;

impl Coverage for Rust {
    /// The review of a parameter that became `impl Trait` says nothing about the rest of the
    /// function, such as a `const` it lost in the same edit.
    fn explains_symbol(rule: &str) -> bool {
        rule != ParameterTypeWidened::SPEC.id
    }

    /// The symbols that have no public counterpart in the new snapshot, except those a re-export
    /// keeps reachable under their old path, such as a function renamed with its old name kept as
    /// `pub use self::new_name as old_name;`.
    fn removed(change: &Change) -> Vec<&Symbol> {
        let aliases = ObjectDeclarationRemoved::aliases(change);
        change
            .unpublished_by_name()
            .into_iter()
            .filter(|symbol| !ObjectDeclarationRemoved::kept(change, &aliases, symbol))
            .collect()
    }

    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        match field.field() {
            Field::Type => Self::type_safe(field, pair, change),
            Field::Value if Self::same_discriminant(pair, change) => true,
            Field::TypeParams
                if !implementable(change, pair.new) && lifetimes_dropped(pair.old, pair.new) =>
            {
                true
            }
            _ if implementable(change, pair.new) => {
                Self::trait_item_safe(field, pair).unwrap_or_else(|| Self::safe(field, pair))
            }
            _ => Self::safe(field, pair),
        }
    }

    /// A value or `static` change of an item that also changed kind is part of the kind change,
    /// which is reported once, as when a `const` becomes a `static` and rustdoc shows no value for
    /// the static. A result change, or an `async` change that moves the result into or out of a future, is
    /// safe whenever RETURN_TYPE_CHANGED has nothing to report for the pair. That includes a bare
    /// `impl Future`, whose output the page does not write, so there is nothing to compare.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::Returns => Self::result_safe(pair),
            Field::ModifierAdded if matches!(field.after(), "const" | "default") => true,
            Field::Value if pair.old.source_kind() != pair.new.source_kind() => true,
            Field::Value => same_value(field.before(), field.after()),
            Field::ModifierAdded | Field::ModifierRemoved
                if pair.old.source_kind() != pair.new.source_kind()
                    && (field.after() == "static" || field.before() == "static") =>
            {
                true
            }
            Field::ModifierRemoved if field.before() == "non_exhaustive" => true,
            Field::ParamType(_) => {
                same_written(pair.old, pair.new, field.before(), field.after())
                    || same_with_owner(pair.old, pair.new, field.before(), field.after())
                    || widened_argument(field.before(), field.after())
                    || relaxed_argument(field.before(), field.after())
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
    /// Whether a change to a parameter or result of a trait item is safe, or none when the field is
    /// not one of those. An implementation of the trait must keep the written parameters and
    /// result, so only a spelling that means the same is safe there.
    fn trait_item_safe(field: &FieldChange, pair: SymbolPair<'_>) -> Option<bool> {
        match field.field() {
            Field::ParamType(_) => Some(
                same_written(pair.old, pair.new, field.before(), field.after())
                    || widened_argument(field.before(), field.after()),
            ),
            Field::Returns => Some(Self::result_safe_for(pair, true)),
            Field::ModifierAdded | Field::ModifierRemoved
                if field.before() == "async" || field.after() == "async" =>
            {
                Some(Self::result_safe_for(pair, true))
            }
            _ => None,
        }
    }

    /// Whether the two variants have the same discriminant once the implied ones are counted, as
    /// `A, B` and `A = 0, B = 1` do.
    fn same_discriminant(pair: SymbolPair<'_>, change: &Change) -> bool {
        pair.new.source_kind() == "enum_case"
            && DiscriminantValue::resolved(change.base(), pair.old)
                .zip(DiscriminantValue::resolved(change.head(), pair.new))
                .is_some_and(|(before, after)| before == after)
    }

    /// A member type that names a defaulted const parameter of its container is the same type as
    /// the one that spells the default, and so is one that only follows a type parameter its
    /// container renamed in place. A type alias that dropped a parameter is reported for its
    /// parameters, so a target that only lost the parameter is part of that finding. Every other
    /// change is judged by `safe`.
    fn type_safe(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let container = pair.new.parent().and_then(|name| change.head().get(name));
        let was = pair.old.parent().and_then(|name| change.base().get(name));
        if same_member_type(was, container, field.before(), field.after()) {
            return true;
        }
        pair.new.source_kind() == "type_alias"
            && (same_written(pair.old, pair.new, field.before(), field.after())
                || names_dropped_parameter(pair.old, pair.new, field.before()))
    }
    /// Whether RETURN_TYPE_CHANGED would stay silent about the pair: either nothing is compared,
    /// or the compared results are equal.
    fn result_safe(pair: SymbolPair<'_>) -> bool {
        Self::result_safe_for(pair, false)
    }

    /// As `result_safe`, for a pair that is an item of a trait when `implementable` is true.
    fn result_safe_for(pair: SymbolPair<'_>, implementable: bool) -> bool {
        match ReturnTypeChanged::compared_for(pair.old, pair.new, implementable) {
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
