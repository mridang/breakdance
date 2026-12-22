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
use crate::ir::taxonomy::Code;
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeSet;

/// What every finding of the comparison shares.
pub(crate) const SPEC: RuleSpec = RuleSpec {
    id: "API_CHANGED",
    severity: Severity::Breaking,
    category: Category::Signature,
    codes: &[
        Code::DeclarationRemoved,
        Code::DeclarationKindChanged,
        Code::AccessReduced,
        Code::TypeChanged,
        Code::ReturnTypeChanged,
        Code::ValueChanged,
        Code::ParameterAdded,
        Code::ParameterRemoved,
        Code::ParameterTypeChanged,
        Code::ParameterPassingChanged,
        Code::ModifierAdded,
        Code::ModifierRemoved,
        Code::ParentAdded,
        Code::ParentRemoved,
        Code::TypeGenericsChanged,
        Code::DefaultChanged,
        Code::ParameterMadeRequired,
    ],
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

    /// Whether a finding of the named rule on a symbol also accounts for changes to the members
    /// inside it. Defaults to true. A rule whose finding says only something about the type as a
    /// whole, such as the interfaces it no longer implements, should say false, so that a changed
    /// member is still reported on its own.
    fn explains_members(_rule: &str) -> bool {
        true
    }

    /// Whether a finding of the named rule accounts for the whole symbol, which is the default. A
    /// rule that says something mild about one parameter should say false, so that it replaces only
    /// the row of the same change code and parameter, and any other change to the symbol still
    /// fails the check.
    fn explains_symbol(_rule: &str) -> bool {
        true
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

    /// Whether the parameter at `at` was optional and is now required, passed the same way.
    fn lost_optional(pair: SymbolPair<'_>, at: i64) -> bool {
        match (pair.old.parameter_at(at), pair.new.parameter_at(at)) {
            (Some(old), Some(new)) => {
                old.is_optional() && !new.is_optional() && old.kind() == new.kind()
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
    let named = Named {
        symbols: reported
            .iter()
            .filter(|f| C::explains_symbol(f.rule))
            .map(|f| f.symbol.as_str())
            .collect(),
        enclosing: reported
            .iter()
            .filter(|f| C::explains_symbol(f.rule))
            .filter(|f| C::explains_members(f.rule))
            .map(|f| f.symbol.as_str())
            .collect(),
    };
    let hits = changed::<C>(&change, &named)
        .into_iter()
        .chain(removed::<C>(&change, &named))
        .collect();
    Ok(Hit::distinct(hits)
        .into_iter()
        .map(|hit| hit.placed(&change).into_finding(&SPEC))
        .filter(|found| {
            !reported.iter().any(|named| {
                !C::explains_symbol(named.rule)
                    && named.symbol == found.symbol
                    && named.facts.code == found.facts.code
                    && named.facts.parameter == found.facts.parameter
            })
        })
        .collect())
}

/// The symbols the named rules reported: all of them, and those whose finding also accounts for
/// the members inside.
struct Named<'a> {
    symbols: BTreeSet<&'a str>,
    enclosing: BTreeSet<&'a str>,
}

/// One hit per field change of a paired symbol that no rule reported and that is not safe.
fn changed<C: Coverage>(change: &Change, named: &Named<'_>) -> Vec<Hit> {
    C::pairs(change)
        .into_iter()
        .filter(|pair| {
            !covered::<C>(change, pair.old, named) && !covered::<C>(change, pair.new, named)
        })
        .flat_map(|pair| {
            FieldChange::between(pair.old, pair.new)
                .into_iter()
                .filter(move |field| !C::safe_in(field, pair, change))
                .map(move |field| described(&field, pair))
        })
        .collect()
}

/// The hit of one field change, with the code and values the taxonomy reads it as.
fn described(field: &FieldChange, pair: SymbolPair<'_>) -> Hit {
    let hit = Hit::about(pair.new, field.describe());
    let text = |value: &str| (if value.is_empty() { "none" } else { value }).to_string();
    let (before, after) = (text(field.before()), text(field.after()));
    let param = |at: &i64| {
        pair.new
            .parameter_at(*at)
            .or_else(|| pair.old.parameter_at(*at))
            .map(|param| param.name().to_string())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| (at + 1).to_string())
    };
    match field.field() {
        Field::Kind => hit.code(Code::DeclarationKindChanged).change(before, after),
        Field::Visibility => hit.code(Code::AccessReduced).change(before, after),
        Field::Type => hit.code(Code::TypeChanged).change(before, after),
        Field::Returns => hit.code(Code::ReturnTypeChanged).change(before, after),
        Field::Value => hit.code(Code::ValueChanged).change(before, after),
        Field::ParamAdded(at) => hit
            .code(Code::ParameterAdded)
            .parameter(param(at))
            .after(after),
        Field::ParamRemoved(at) => hit
            .code(Code::ParameterRemoved)
            .parameter(param(at))
            .before(before),
        Field::ParamType(at) => hit
            .code(Code::ParameterTypeChanged)
            .parameter(param(at))
            .change(before, after),
        Field::ParamDefault(at) => hit
            .code(Code::DefaultChanged)
            .parameter(param(at))
            .change(before, after),
        Field::ParamPassing(at) if Generic::lost_optional(pair, *at) => {
            hit.code(Code::ParameterMadeRequired).parameter(param(at))
        }
        Field::ParamPassing(at) => hit
            .code(Code::ParameterPassingChanged)
            .parameter(param(at))
            .change(before, after),
        Field::ModifierAdded => hit
            .code(Code::ModifierAdded)
            .modifier(spelled(field.after())),
        Field::ModifierRemoved => hit
            .code(Code::ModifierRemoved)
            .modifier(spelled(field.before())),
        Field::SupertypeAdded => hit.code(Code::ParentAdded).after(parent(&after)),
        Field::SupertypeRemoved => hit.code(Code::ParentRemoved).before(parent(&before)),
        Field::TypeParams => hit.code(Code::TypeGenericsChanged).change(before, after),
    }
}

/// The name of a parent from its `relation name` text, since the sentence says the relation.
fn parent(text: &str) -> String {
    text.split_once(' ')
        .map_or(text, |(_, name)| name)
        .to_string()
}

/// The modifier word as the taxonomy spells it.
fn spelled(word: &str) -> &str {
    if word == "readonly" {
        "read-only"
    } else {
        word
    }
}

/// One hit per removed public symbol that no rule reported, leaving out symbols whose enclosing
/// symbol was removed too.
fn removed<C: Coverage>(change: &Change, named: &Named<'_>) -> Vec<Hit> {
    let gone = C::removed(change);
    let names: BTreeSet<&str> = gone.iter().map(|symbol| symbol.qualified()).collect();
    gone.iter()
        .filter(|symbol| !covered::<C>(change, symbol, named))
        .filter(|symbol| !enclosers(change, symbol).iter().any(|p| names.contains(p)))
        .map(|symbol| Hit::about(symbol, "was removed".into()).code(Code::DeclarationRemoved))
        .collect()
}

/// Whether a named rule reported the symbol or one of its enclosing symbols, under any of the
/// names the language reports them by.
fn covered<C: Coverage>(change: &Change, symbol: &Symbol, named: &Named<'_>) -> bool {
    let reported = |symbol: &Symbol, among: &BTreeSet<&str>| {
        C::names(symbol)
            .iter()
            .any(|name| among.contains(name.as_str()))
    };
    reported(symbol, &named.symbols)
        || enclosers(change, symbol).iter().any(|parent| {
            named.enclosing.contains(parent)
                || change
                    .base()
                    .get(parent)
                    .is_some_and(|p| reported(p, &named.enclosing))
        })
}

/// The names of the symbols that enclose the symbol in the old version, innermost first. A cycle
/// of parents ends the walk.
fn enclosers<'a>(change: &'a Change, symbol: &'a Symbol) -> Vec<&'a str> {
    std::iter::successors(symbol.parent(), |name| {
        change.base().get(name).and_then(Symbol::parent)
    })
    .take(change.base().symbols().len())
    .collect()
}

#[cfg(test)]
#[path = "unexplained.test.rs"]
mod tests;
