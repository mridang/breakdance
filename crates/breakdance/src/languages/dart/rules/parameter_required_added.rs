//! The Dart rule that a shared callable gained a new required parameter.

use super::prelude::*;
use crate::ir::rules::core::{change::SymbolPair, param::Param};

/// A required parameter in the new callable that no old parameter has by name. Callers written
/// against the old signature do not pass it.
///
/// Example: `void send(String text)` becomes `void send(String text, {required int priority})`.
/// Callers stop compiling until they pass `priority`. An optional new parameter is not reported.
///
/// A positional parameter renamed in place is not an addition: the callable keeps its number of
/// parameters and the renamed one sits at the position of the old one, so positional callers
/// still bind the same value. A named parameter that takes the place of a named parameter that is
/// gone is not an addition either: NAMED_PARAMETER_RENAMED reports it once.
pub struct ParameterRequiredAdded;

impl Compare for ParameterRequiredAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "PARAMETER_REQUIRED_ADDED",
        severity: Severity::Breaking,
        category: Category::Added,
        codes: &[Code::ParameterAdded],
        message: "public {symbol} gained the required parameter {detail}",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        DartChange::of(change).facts_of(|pair| {
            let same_arity = pair.old.params().len() == pair.new.params().len();
            pair.params_from_new()
                .into_iter()
                .filter(|(old, new)| {
                    old.is_none() && !new.is_optional() && !is_rename(pair, new, same_arity)
                })
                .map(|(_, new)| Hit::about(pair.new, new.name().to_string()).parameter(new.name()))
                .collect::<Vec<_>>()
        })
    }
}

/// Whether the new parameter is a rename that another rule reports: a positional parameter renamed
/// in place of a callable with the same number of parameters, or a named parameter renamed.
fn is_rename(pair: SymbolPair<'_>, new: &Param, same_arity: bool) -> bool {
    (same_arity && renamed_in_place(pair, new)) || renames_named(pair, new)
}

/// Whether the new positional parameter takes the place of an old positional parameter it renames:
/// the old parameter at the same position is positional and its name is gone from the new callable.
fn renamed_in_place(pair: SymbolPair<'_>, new: &Param) -> bool {
    new.is_positional()
        && pair
            .old
            .parameter_at(new.position())
            .is_some_and(|old| old.is_positional() && pair.new.param_named(old.name()).is_none())
}

/// Whether the new named parameter sits at the position of an old named parameter whose name is
/// gone, which NAMED_PARAMETER_RENAMED reports as one rename.
fn renames_named(pair: SymbolPair<'_>, new: &Param) -> bool {
    new.is_named()
        && pair
            .old
            .parameter_at(new.position())
            .is_some_and(|old| old.is_named() && pair.new.param_named(old.name()).is_none())
}
