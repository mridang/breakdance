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
/// still bind the same value.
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
                    old.is_none()
                        && !new.is_optional()
                        && !(same_arity && renamed_in_place(pair, new))
                })
                .map(|(_, new)| Hit::about(pair.new, new.name().to_string()).parameter(new.name()))
                .collect::<Vec<_>>()
        })
    }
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
