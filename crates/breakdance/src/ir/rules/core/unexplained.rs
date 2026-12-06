//! API_CHANGED: the comparison that makes the rules complete.
//!
//! The named rules each look for one kind of change. This one walks every public symbol of the old
//! version, finds it in the new one and compares every API field ([`FieldChange`]). A difference
//! that no named rule reported on that symbol, and that the language does not count as safe, is
//! reported here. A change nobody wrote a rule for is therefore reported as breaking instead of
//! passing silently. The same goes for a public symbol that is gone and that no rule reported.

use super::change::{Change, SymbolPair};
use super::field::{Field, FieldChange};
use super::hit::Hit;
use super::spec::RuleSpec;
use super::symbol::Symbol;
use crate::ir::rule::{Category, Finding, Severity, SnapshotPair};
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeSet;

/// What every finding of the comparison shares.
pub(crate) const SPEC: RuleSpec = RuleSpec {
    id: "API_CHANGED",
    severity: Severity::Breaking,
    category: Category::Signature,
    message: "{kind} {symbol} {detail}",
};

/// How one language pairs its symbols and which field changes it counts as safe. The defaults pair
/// public symbols by name and count only the changes that are safe in every language as safe.
pub(crate) trait Coverage {
    /// Every public symbol of the old version with its counterpart in the new version.
    fn pairs(change: &Change) -> Vec<SymbolPair<'_>> {
        change.public_pairs_by_name()
    }

    /// The names the language's named rules report the symbol under, so the comparison can tell
    /// that a rule already reported it. Defaults to the qualified name.
    fn names(symbol: &Symbol) -> Vec<String> {
        vec![symbol.qualified().to_string()]
    }

    /// Every public symbol of the old version that has no public counterpart in the new version.
    fn removed(change: &Change) -> Vec<&Symbol> {
        change.unpublished_by_name()
    }

    /// Whether the field change leaves every caller and implementer working.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        Generic::safe(field, pair)
    }

    /// Whether the field change is safe, for a language that needs more of the change than the
    /// pair to decide, such as the supertypes the new version inherits. Defaults to [`Self::safe`].
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, _change: &Change) -> bool {
        Self::safe(field, pair)
    }
}

/// The pairing and safe changes every language shares.
pub(crate) struct Generic;

impl Coverage for Generic {
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::ParamAdded(at) => pair
                .new
                .parameter_at(*at)
                .is_some_and(|param| param.is_optional() || param.kind() == "variadic"),
            Field::ParamPassing(at) => Self::became_optional(pair, *at),
            Field::ParamDefault(_) => true,
            Field::ModifierRemoved => {
                matches!(field.before(), "final" | "sealed" | "abstract" | "readonly")
            }
            Field::SupertypeAdded => true,
            Field::Visibility => Self::rank(field.after()) > Self::rank(field.before()),
            _ => false,
        }
    }
}

impl Generic {
    /// Whether the parameter at `at` was required and is now optional, passed the same way.
    fn became_optional(pair: SymbolPair<'_>, at: i64) -> bool {
        match (pair.old.parameter_at(at), pair.new.parameter_at(at)) {
            (Some(old), Some(new)) => {
                !old.is_optional() && new.is_optional() && old.kind() == new.kind()
            }
            _ => false,
        }
    }

    /// How widely a visibility reaches: private lowest, public highest, unknown text lowest.
    fn rank(visibility: &str) -> u8 {
        match visibility.parse::<Visibility>() {
            Ok(Visibility::Public) => 3,
            Ok(Visibility::Protected) => 2,
            Ok(Visibility::Internal) => 1,
            _ => 0,
        }
    }
}

/// The findings of the comparison for the snapshot pair, given what the named rules reported.
pub(crate) fn findings<C: Coverage>(
    conn: &Connection,
    pair: SnapshotPair,
    reported: &[Finding],
) -> Result<Vec<Finding>> {
    let change = Change::load(conn, pair)?;
    let named: BTreeSet<&str> = reported.iter().map(|f| f.symbol.as_str()).collect();
    let hits = changed::<C>(&change, &named)
        .into_iter()
        .chain(removed::<C>(&change, &named))
        .collect();
    Ok(Hit::distinct(hits)
        .into_iter()
        .map(|hit| hit.placed(&change).into_finding(&SPEC))
        .collect())
}

/// One hit per field change of a paired symbol that no rule reported and that is not safe.
fn changed<C: Coverage>(change: &Change, named: &BTreeSet<&str>) -> Vec<Hit> {
    C::pairs(change)
        .into_iter()
        .filter(|pair| {
            !covered::<C>(change, pair.old, named) && !covered::<C>(change, pair.new, named)
        })
        .flat_map(|pair| {
            FieldChange::between(pair.old, pair.new)
                .into_iter()
                .filter(move |field| !C::safe_in(field, pair, change))
                .map(move |field| Hit::about(pair.new, field.describe()))
        })
        .collect()
}

/// One hit per removed public symbol that no rule reported, leaving out symbols whose enclosing
/// symbol was removed too.
fn removed<C: Coverage>(change: &Change, named: &BTreeSet<&str>) -> Vec<Hit> {
    let gone = C::removed(change);
    let names: BTreeSet<&str> = gone.iter().map(|symbol| symbol.qualified()).collect();
    gone.iter()
        .filter(|symbol| !covered::<C>(change, symbol, named))
        .filter(|symbol| !enclosers(change, symbol).iter().any(|p| names.contains(p)))
        .map(|symbol| Hit::about(symbol, "was removed".into()))
        .collect()
}

/// Whether a named rule reported the symbol or one of its enclosing symbols, under any of the
/// names the language reports them by.
fn covered<C: Coverage>(change: &Change, symbol: &Symbol, named: &BTreeSet<&str>) -> bool {
    let reported = |symbol: &Symbol| {
        C::names(symbol)
            .iter()
            .any(|name| named.contains(name.as_str()))
    };
    reported(symbol)
        || enclosers(change, symbol)
            .iter()
            .any(|parent| named.contains(parent) || change.old().get(parent).is_some_and(reported))
}

/// The names of the symbols that enclose the symbol in the old version, innermost first. A cycle
/// of parents ends the walk.
fn enclosers<'a>(change: &'a Change, symbol: &'a Symbol) -> Vec<&'a str> {
    std::iter::successors(symbol.parent(), |name| {
        change.old().get(name).and_then(Symbol::parent)
    })
    .take(change.old().symbols().len())
    .collect()
}

#[cfg(test)]
#[path = "unexplained.test.rs"]
mod tests;
